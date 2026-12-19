use std::path::{Path, PathBuf};

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Attribute, FnArg, Item, ItemFn, ReturnType, Type, UseTree, Visibility};

const UNTIMED_MODULES: &[&str] = &["access"];
const CLASS_NAMES: &[(&str, &str)] = &[
    ("oauth", "OAuthRepository"),
    ("move_history", "MoveRepository"),
];

fn class_name(module: &str) -> String {
    if let Some((_, name)) = CLASS_NAMES.iter().find(|(key, _)| *key == module) {
        return (*name).to_owned();
    }
    let mut out = String::new();
    for part in module.split('_') {
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
        }
    }
    out.push_str("Repository");
    out
}

fn module_file(dir: &Path, name: &str) -> Option<PathBuf> {
    let file = dir.join(format!("{name}.rs"));
    if file.exists() {
        return Some(file);
    }
    let nested = dir.join(name).join("mod.rs");
    nested.exists().then_some(nested)
}

fn is_cfg(attribute: &Attribute) -> bool {
    attribute.path().is_ident("cfg")
}

fn is_test_only(attributes: &[Attribute]) -> bool {
    attributes
        .iter()
        .any(|attribute| is_cfg(attribute) && quote!(#attribute).to_string().contains("test"))
}

fn cfg_attributes(attributes: &[Attribute]) -> Vec<&Attribute> {
    attributes
        .iter()
        .filter(|attribute| is_cfg(attribute))
        .collect()
}

fn returns_result(output: &ReturnType) -> bool {
    match output {
        ReturnType::Type(_, ty) => matches!(
            ty.as_ref(),
            Type::Path(path) if path.path.segments.last().is_some_and(|segment| segment.ident == "Result")
        ),
        ReturnType::Default => false,
    }
}

fn uses_child_module(tree: &UseTree, children: &[String]) -> bool {
    match tree {
        UseTree::Path(path) if path.ident == "self" => uses_child_module(&path.tree, children),
        UseTree::Path(path) => children.iter().any(|child| path.ident == child),
        UseTree::Name(name) => children.iter().any(|child| name.ident == child),
        UseTree::Rename(rename) => children.iter().any(|child| rename.ident == child),
        UseTree::Glob(_) | UseTree::Group(_) => false,
    }
}

fn wrapper(module: &syn::Ident, class: &str, function: &ItemFn) -> Option<TokenStream> {
    let signature = &function.sig;
    if signature.asyncness.is_none()
        || !matches!(function.vis, Visibility::Public(_))
        || is_test_only(&function.attrs)
    {
        return None;
    }
    let mut inputs = Vec::new();
    let mut arguments = Vec::new();
    for (index, input) in signature.inputs.iter().enumerate() {
        let FnArg::Typed(typed) = input else {
            return None;
        };
        let ident = format_ident!("argument_{index}");
        let ty = &typed.ty;
        inputs.push(quote!(#ident: #ty));
        arguments.push(ident);
    }
    let name = &signature.ident;
    let generics = &signature.generics;
    let where_clause = &generics.where_clause;
    let output = &signature.output;
    let method = name.to_string();
    let timer = if returns_result(output) {
        quote!(timed_result)
    } else {
        quote!(timed)
    };
    let attributes = cfg_attributes(&function.attrs);
    Some(quote! {
        #(#attributes)*
        pub async fn #name #generics (#(#inputs),*) #output #where_clause {
            crate::telemetry::#timer(
                #class,
                #method,
                crate::repos_untimed::#module::#name(#(#arguments),*),
            )
            .await
        }
    })
}

fn timed_module(name: &str, path: &Path) -> Option<TokenStream> {
    let source = std::fs::read_to_string(path).ok()?;
    let file = syn::parse_file(&source).ok()?;
    let module = format_ident!("{name}");
    let class = class_name(name);
    let children: Vec<String> = file
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Mod(child) => Some(child.ident.to_string()),
            _ => None,
        })
        .collect();
    let mut uses = Vec::new();
    let mut wrappers = Vec::new();
    for item in &file.items {
        match item {
            Item::Use(item)
                if !is_test_only(&item.attrs) && !uses_child_module(&item.tree, &children) =>
            {
                uses.push(quote!(#item))
            }
            Item::Fn(function) => wrappers.extend(wrapper(&module, &class, function)),
            _ => {}
        }
    }
    if wrappers.is_empty() {
        return None;
    }
    Some(quote! {
        #[allow(unused_imports, clippy::all, clippy::pedantic)]
        pub mod #module {
            pub use crate::repos_untimed::#module::*;
            #(#uses)*
            #(#wrappers)*
        }
    })
}

pub fn generate(manifest_dir: &Path, out_dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let repos_dir = manifest_dir.join("src").join("repos");
    println!("cargo:rerun-if-changed={}", repos_dir.display());
    let index = std::fs::read_to_string(repos_dir.join("mod.rs"))?;
    let mut modules = Vec::new();
    if let Ok(file) = syn::parse_file(&index) {
        for item in &file.items {
            if let Item::Mod(item) = item
                && item.content.is_none()
                && !is_test_only(&item.attrs)
            {
                let name = item.ident.to_string();
                if UNTIMED_MODULES.contains(&name.as_str()) {
                    continue;
                }
                if let Some(path) = module_file(&repos_dir, &name) {
                    modules.extend(timed_module(&name, &path));
                }
            }
        }
    }
    let tokens = quote! {
        pub use crate::repos_untimed::*;
        #(#modules)*
    };
    std::fs::write(out_dir.join("timed_repos.rs"), tokens.to_string())?;
    Ok(())
}
