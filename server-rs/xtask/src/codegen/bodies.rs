use std::collections::BTreeSet;

use anyhow::{Context, Result, bail};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use serde_json::Value;

use super::names;
use super::nodes::{Mode, NodeGen, ParamFlags, component_static, hook_wrapper_name};
use super::schema::{Shape, ref_name};
use super::types::component_type_name;
use super::{Ctx, Spec};

pub const BODY_CONTENT_TYPES: &[&str] = &["application/json", "application/x-www-form-urlencoded"];

pub fn operations(spec: &Spec) -> Vec<(&str, &str, &serde_json::Map<String, Value>)> {
    let mut out = Vec::new();
    let Some(paths) = spec.raw.get("paths").and_then(Value::as_object) else {
        return out;
    };
    for (path, item) in paths {
        let Some(item) = item.as_object() else {
            continue;
        };
        for (method, operation) in item {
            if let Some(operation) = operation.as_object()
                && operation.contains_key("operationId")
            {
                out.push((path.as_str(), method.as_str(), operation));
            }
        }
    }
    out
}

pub fn body_schema(operation: &serde_json::Map<String, Value>) -> Result<Option<(String, String)>> {
    let Some(content) = operation
        .get("requestBody")
        .and_then(|body| body.get("content"))
        .and_then(Value::as_object)
    else {
        return Ok(None);
    };
    for (content_type, media) in content {
        if let Some(reference) = media
            .get("schema")
            .and_then(|schema| schema.get("$ref"))
            .and_then(Value::as_str)
        {
            return Ok(Some((content_type.clone(), ref_name(reference)?)));
        }
    }
    Ok(None)
}

pub fn validated_body_schemas(spec: &Spec) -> Result<BTreeSet<String>> {
    let mut out = BTreeSet::new();
    for (_, _, operation) in operations(spec) {
        if let Some((content_type, schema)) = body_schema(operation)?
            && BODY_CONTENT_TYPES.contains(&content_type.as_str())
        {
            out.insert(schema);
        }
    }
    Ok(out)
}

pub const MULTIPART_VALIDATED: &[&str] = &["AssetMediaCreateDto"];

pub fn reachable_components(spec: &Spec) -> Result<BTreeSet<String>> {
    let mut roots = BTreeSet::new();
    for name in validated_body_schemas(spec)? {
        roots.insert(name);
    }
    for name in MULTIPART_VALIDATED {
        spec.component(name)?;
        roots.insert((*name).to_owned());
    }
    for (_, _, operation) in operations(spec) {
        for parameter in operation
            .get("parameters")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if let Some(schema) = parameter.get("schema") {
                let parsed = super::schema::parse(schema)?;
                spec.refs(&parsed, &mut roots);
            }
        }
    }
    let mut out = BTreeSet::new();
    for root in roots {
        out.insert(root.clone());
        spec.refs(spec.component(&root)?, &mut out);
    }
    Ok(out)
}

pub fn validate_fn_name(schema: &str) -> proc_macro2::Ident {
    format_ident!("validate_{}", names::fn_name(schema))
}

pub fn parse_fn_name(schema: &str) -> proc_macro2::Ident {
    format_ident!("parse_{}", names::fn_name(schema))
}

pub fn generate(ctx: &Ctx, report: &mut Vec<String>) -> Result<TokenStream> {
    let spec = &ctx.spec;
    let mut nodes = NodeGen::new(ctx, quote!());
    let mut statics = Vec::new();
    let reachable = reachable_components(spec)?;
    for name in &reachable {
        let schema = spec.component(name)?;
        let ident = component_static(name);
        let node = match &schema.shape {
            Shape::Object(object) if !schema.nullable => {
                let fields: Vec<_> = object
                    .properties
                    .iter()
                    .map(|property| {
                        (
                            property.name.clone(),
                            property.schema.clone(),
                            property.required,
                        )
                    })
                    .collect();
                let object_node = nodes.object_node(name, &fields, &object.extra)?;
                quote!(crate::zod::Node::Object(&#object_node))
            }
            _ => nodes.node(schema, Mode::Body, &ParamFlags::default())?,
        };
        statics.push(quote!(pub static #ident: crate::zod::Node = #node;));
    }

    let mut functions = Vec::new();
    let body_schemas = validated_body_schemas(spec)?;
    for name in &body_schemas {
        let ty_ident = format_ident!("{}", component_type_name(name));
        let ty = quote!(crate::generated::types::#ty_ident);
        let node = component_static(name);
        let validate = validate_fn_name(name);
        let parse = parse_fn_name(name);
        let parse_body = match &spec.component(name)?.default {
            Some(default) => {
                let literal = serde_json::to_string(default)?;
                quote! {
                    match value {
                        Some(value) => crate::zod::parse_opt(#node, Some(value)),
                        None => {
                            let fallback: ::serde_json::Value = ::serde_json::from_str(#literal).unwrap_or_default();
                            crate::zod::parse_opt(#node, Some(&fallback))
                        }
                    }
                }
            }
            None => quote!(crate::zod::parse_opt(#node, value)),
        };
        functions.push(quote! {
            pub fn #parse(value: Option<&::serde_json::Value>) -> Result<#ty, Vec<crate::ValidationIssue>> {
                #parse_body
            }

            pub fn #validate(value: &::serde_json::Value) -> Result<#ty, Vec<crate::ValidationIssue>> {
                #parse(Some(value))
            }
        });
    }
    for name in MULTIPART_VALIDATED {
        let ty_ident = format_ident!("{}", component_type_name(name));
        let node = component_static(name);
        let parse = format_ident!("parse_multipart_{}", names::fn_name(name));
        functions.push(quote! {
            pub fn #parse(fields: &[(String, String)]) -> Result<crate::generated::types::#ty_ident, Vec<crate::ValidationIssue>> {
                crate::form::parse_multipart(#node, fields)
            }
        });
    }
    for (key, function) in &ctx.refinements.fields {
        let (schema_name, field) = key
            .split_once('.')
            .with_context(|| format!("refinements.toml field key {key} is not Schema.field"))?;
        let known = matches!(
            &spec.component(schema_name)?.shape,
            Shape::Object(object) if object.properties.iter().any(|property| property.name == field)
        );
        if !known {
            bail!("refinements.toml names unknown field {key} ({function})");
        }
    }
    for hook in &ctx.refinements.schemas {
        if !nodes.hooks.contains(hook) {
            bail!("refinements.toml hook {hook} is not reachable from any request schema");
        }
    }
    let wrappers = nodes.hooks.iter().map(|name| {
        let wrapper = hook_wrapper_name(name);
        let hook = format_ident!("{}", names::fn_name(name));
        quote! {
            pub fn #wrapper(value: &mut ::serde_json::Value, path: &[String], issues: &mut Vec<crate::ValidationIssue>) {
                crate::refine::apply(value, path, issues, crate::refine::#hook);
            }
        }
    });
    let patterns = nodes.pattern_statics();
    let pattern_list = nodes.pattern_list("BODY_PATTERNS");
    report.push(format!(
        "bodies: {} body validators, {} schema nodes, {} patterns",
        body_schemas.len(),
        reachable.len(),
        patterns.len()
    ));
    let lookup_arms = body_schemas.iter().map(|name| {
        let node = component_static(name);
        quote!(#name => Some(#node),)
    });
    let all_nodes = reachable.iter().map(|name| {
        let node = component_static(name);
        quote!((#name, crate::zod::Node::Ref(&#node)))
    });
    Ok(quote! {
        #![allow(clippy::unreadable_literal, clippy::excessive_precision)]

        #( #patterns )*

        #pattern_list

        #( #statics )*

        pub static SCHEMA_NODES: &[(&str, crate::zod::Node)] = &[#(#all_nodes),*];

        pub fn body_node(schema: &str) -> Option<crate::zod::Node> {
            match schema {
                #( #lookup_arms )*
                _ => None,
            }
        }

        #( #wrappers )*

        #( #functions )*
    })
}
