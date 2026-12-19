use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use serde_json::{Map, Value};

use super::bodies::{BODY_CONTENT_TYPES, body_schema, operations};
use super::names;
use super::ops::{op_type_name, parameters};
use super::render;
use super::schema::ref_name;
use super::types::component_type_name;

const HIDDEN_ALIASES: &[(&str, &str, &str, &str)] = &[
    ("/api-keys/{id}", "put", "patch", "updateApiKeyPut"),
    ("/assets", "put", "patch", "updateAssetsPut"),
    ("/assets/{id}", "put", "patch", "updateAssetPut"),
    ("/libraries/{id}", "put", "patch", "updateLibraryPut"),
    ("/memories/{id}", "put", "patch", "updateMemoryPut"),
    ("/people/{id}", "put", "patch", "updatePersonPut"),
    ("/sessions/{id}", "put", "patch", "updateSessionPut"),
    ("/stacks/{id}", "put", "patch", "updateStackPut"),
    ("/tags/{id}", "put", "patch", "updateTagPut"),
    ("/admin/users/{id}", "put", "patch", "updateUserAdminPut"),
    (
        "/admin/users/{id}/preferences",
        "put",
        "patch",
        "updateUserPreferencesAdminPut",
    ),
    ("/users/me", "put", "patch", "updateMyUserPut"),
    (
        "/users/me/preferences",
        "put",
        "patch",
        "updateMyPreferencesPut",
    ),
    ("/workflows/{id}", "put", "patch", "updateWorkflowPut"),
    ("/admin/config", "patch", "put", "updateAdminConfigPatch"),
];

const RAW_RESPONSE_OPS: &[&str] = &[
    "startUpload",
    "resumeUpload",
    "uploadSidecar",
    "cancelUpload",
    "getUploadStatus",
    "getUploadOptions",
    "getSyncStream",
];

const REDIRECT_OPS: &[&str] = &["redirectOAuthToMobile"];

enum Output {
    Empty,
    Json(TokenStream),
    Raw,
    Redirect,
}

enum Input {
    None,
    Params(String),
    Request(String),
    ParamsWithHeaders(String),
}

struct Op {
    operation_id: String,
    method: String,
    path: String,
    module: String,
    function: String,
    public: bool,
    input: Input,
    raw_request: bool,
    output: Output,
}

fn primitive(name: &str) -> TokenStream {
    match name {
        "string" => quote!(String),
        "integer" => quote!(i64),
        "number" => quote!(f64),
        "boolean" => quote!(bool),
        _ => quote!(::serde_json::Value),
    }
}

fn output(operation_id: &str, operation: &Map<String, Value>) -> Result<Output> {
    if RAW_RESPONSE_OPS.contains(&operation_id) {
        return Ok(Output::Raw);
    }
    if REDIRECT_OPS.contains(&operation_id) {
        return Ok(Output::Redirect);
    }
    let responses = operation
        .get("responses")
        .and_then(Value::as_object)
        .context("operation without responses")?;
    let success = responses
        .iter()
        .find(|(code, _)| code.starts_with('2'))
        .map(|(_, value)| value)
        .context("operation without 2xx response")?;
    let Some((content_type, media)) = success
        .get("content")
        .and_then(Value::as_object)
        .and_then(|content| content.iter().next())
    else {
        return Ok(Output::Empty);
    };
    if content_type != "application/json" {
        return Ok(Output::Raw);
    }
    let schema = media.get("schema").cloned().unwrap_or(Value::Null);
    let (array, target) = match schema.get("items") {
        Some(items) => (true, items.clone()),
        None => (false, schema.clone()),
    };
    let base = match target.get("$ref").and_then(Value::as_str) {
        Some(reference) => {
            let ident = format_ident!("{}", component_type_name(&ref_name(reference)?));
            quote!(immich_openapi::#ident)
        }
        None => primitive(
            target
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or("object"),
        ),
    };
    Ok(Output::Json(if array { quote!(Vec<#base>) } else { base }))
}

fn collect(spec: &super::Spec, zod_meta: &crate::zod_meta::ZodMeta) -> Result<Vec<Op>> {
    let mut ops = Vec::new();
    for (path, method, operation) in operations(spec) {
        let operation_id = operation
            .get("operationId")
            .and_then(Value::as_str)
            .context("operationId")?
            .to_owned();
        let tag = operation
            .get("tags")
            .and_then(Value::as_array)
            .and_then(|tags| tags.first())
            .and_then(Value::as_str)
            .unwrap_or("default");
        let has_params = parameters(operation)
            .iter()
            .any(|parameter| parameter.get("in").and_then(Value::as_str) != Some("header"));
        let body = body_schema(operation)?;
        let has_request = body
            .as_ref()
            .is_some_and(|(content_type, _)| BODY_CONTENT_TYPES.contains(&content_type.as_str()));
        let raw_request = operation
            .get("requestBody")
            .and_then(|body| body.get("content"))
            .and_then(Value::as_object)
            .is_some_and(|content| {
                content
                    .keys()
                    .any(|content_type| !BODY_CONTENT_TYPES.contains(&content_type.as_str()))
            });
        let op_name = op_type_name(&operation_id);
        let input = if has_request {
            Input::Request(format!("{op_name}Request"))
        } else if has_params
            && super::params::header_schema(zod_meta, &operation_id, operation).is_some()
        {
            Input::ParamsWithHeaders(format!("{op_name}Params"))
        } else if has_params {
            Input::Params(format!("{op_name}Params"))
        } else {
            Input::None
        };
        ops.push(Op {
            output: output(&operation_id, operation)?,
            function: names::fn_name(&operation_id),
            module: names::field_name(tag),
            public: operation.get("security").is_none(),
            operation_id,
            method: method.to_owned(),
            path: path.to_owned(),
            input,
            raw_request,
        });
    }
    Ok(ops)
}

fn method_fn(method: &str) -> Result<proc_macro2::Ident> {
    Ok(match method {
        "get" | "post" | "put" | "patch" | "delete" | "options" => format_ident!("{method}"),
        other => bail!("unsupported method {other}"),
    })
}

const CROSS_ORIGIN_RESOURCE_OPS: &[&str] = &["downloadAsset", "viewAsset", "playAssetVideo"];

const FORM_BODY_OPS: &[&str] = &[
    "downloadArchive",
    "logoutOAuth",
    "previewNotificationTemplateAdmin",
];

fn route_fn(op: &Op) -> TokenStream {
    let outer = format_ident!("{}", op.function);
    let inner = format_ident!("{}_inner", op.function);
    let function = names::ident(&op.function);
    let module = names::ident(&op.module);
    let variant = format_ident!("{}", op_type_name(&op.operation_id));
    let auth_step = if op.public {
        quote!(call.public(ctx).await?;)
    } else {
        quote!(let auth = call.authenticate(ctx).await?;)
    };
    let input_step = match &op.input {
        Input::None => quote!(),
        Input::Params(name) => {
            let ident = format_ident!("{name}");
            quote!(let input = call.params(immich_openapi::#ident::parse)?;)
        }
        Input::Request(name) => {
            let ident = format_ident!("{name}");
            quote!(let input = call.parse(immich_openapi::#ident::parse)?;)
        }
        Input::ParamsWithHeaders(name) => {
            let ident = format_ident!("{name}");
            quote!(let input = call.params_with_headers(immich_openapi::#ident::parse_with_headers)?;)
        }
    };
    let cross_origin_step = if CROSS_ORIGIN_RESOURCE_OPS.contains(&op.operation_id.as_str()) {
        quote!(call.cross_origin_resource(&auth);)
    } else {
        quote!()
    };
    let form_step = if FORM_BODY_OPS.contains(&op.operation_id.as_str()) {
        quote!(call.form_body().await?;)
    } else {
        quote!()
    };
    let body_step = if op.raw_request {
        quote!(let body = call.take_body();)
    } else {
        quote!()
    };
    let mut args = vec![quote!(ctx)];
    if !op.public {
        args.push(quote!(auth));
    }
    args.push(quote!(&mut call.req));
    if !matches!(op.input, Input::None) {
        args.push(quote!(input));
    }
    if op.raw_request {
        args.push(quote!(body));
    }
    let invoke = quote!(handlers::#module::#function(#(#args),*).await?);
    let finish = match op.output {
        Output::Empty => quote! {
            #invoke;
            call.empty()
        },
        Output::Json(_) => quote! {
            let output = #invoke;
            call.json(ctx, &output)
        },
        Output::Raw => quote! {
            let output = #invoke;
            call.raw(output)
        },
        Output::Redirect => quote! {
            let output = #invoke;
            call.redirect(output)
        },
    };
    quote! {
        async fn #outer(State(ctx): State<Ctx>, request: Request) -> Response {
            let mut call = Call::new(OperationId::#variant, request).await;
            let correlation_id = call.correlation_id();
            let result = immich_services::resource::with_correlation_id(correlation_id, #inner(&ctx, &mut call)).await;
            call.finish(result).await
        }

        async fn #inner(ctx: &Ctx, call: &mut Call) -> ApiResult<Response> {
            #auth_step
            #cross_origin_step
            #form_step
            #input_step
            #body_step
            #finish
        }
    }
}

fn routes(ops: &[Op]) -> Result<TokenStream> {
    let mut by_path: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for op in ops {
        by_path
            .entry(op.path.clone())
            .or_default()
            .push((op.method.clone(), op.function.clone()));
    }
    let mut aliases = Vec::new();
    for (path, alias_method, base_method, handler) in HIDDEN_ALIASES {
        let methods = by_path
            .get_mut(*path)
            .with_context(|| format!("hidden alias path {path} is not in the spec"))?;
        if methods.iter().any(|(method, _)| method == alias_method) {
            bail!("hidden alias {alias_method} {path} already exists in the spec");
        }
        let base = methods
            .iter()
            .find(|(method, _)| method == base_method)
            .map(|(_, function)| function.clone())
            .with_context(|| format!("hidden alias path {path} has no {base_method} operation"))?;
        let alias_fn = names::fn_name(handler);
        methods.push(((*alias_method).to_owned(), alias_fn.clone()));
        let base_op = ops
            .iter()
            .find(|op| op.function == base)
            .with_context(|| format!("no operation for {base}"))?;
        aliases.push((alias_fn, base_op, (*handler).to_owned()));
    }
    let mut chains = Vec::new();
    let mut templates = BTreeSet::new();
    let mut leading = BTreeSet::new();
    for (path, methods) in &by_path {
        let full = format!("/api{path}");
        templates.insert(full.clone());
        let mut chain = TokenStream::new();
        for (index, (method, function)) in methods.iter().enumerate() {
            let method = method_fn(method)?;
            let function = format_ident!("{function}");
            if index == 0 {
                leading.insert(method.to_string());
                chain = quote!(#method(#function));
            } else {
                chain = quote!(#chain.#method(#function));
            }
        }
        chains.push(quote!(.route(#full, #chain)));
    }
    let mut functions: Vec<TokenStream> = ops.iter().map(route_fn).collect();
    for (alias_fn, base_op, handler) in &aliases {
        let outer = format_ident!("{alias_fn}");
        let inner = format_ident!("{}_inner", base_op.function);
        let variant = format_ident!("{}", op_type_name(&base_op.operation_id));
        functions.push(quote! {
            async fn #outer(State(ctx): State<Ctx>, request: Request) -> Response {
                let mut call = Call::new(OperationId::#variant, request).await.with_handler_name(#handler);
                let correlation_id = call.correlation_id();
                let result = immich_services::resource::with_correlation_id(correlation_id, #inner(&ctx, &mut call)).await;
                call.finish(result).await
            }
        });
    }
    let templates: Vec<&String> = templates.iter().collect();
    let leading: Vec<proc_macro2::Ident> =
        leading.iter().map(|name| format_ident!("{name}")).collect();
    Ok(quote! {
        #![allow(clippy::too_many_lines)]

        use axum::Router;
        use axum::extract::{Request, State};
        use axum::response::Response;
        use axum::routing::{#(#leading),*};
        use immich_core::error::ApiResult;
        use immich_openapi::OperationId;
        use immich_services::Ctx;

        use crate::adapter::Call;
        use crate::handlers;

        pub const ROUTE_TEMPLATES: &[&str] = &[#(#templates),*];

        pub fn router() -> Router<Ctx> {
            Router::new()
                #(#chains)*
        }

        #(#functions)*
    })
}

fn handler_signature(op: &Op, qualified: bool) -> TokenStream {
    let function = names::ident(&op.function);
    let ctx_ty = if qualified {
        quote!(&immich_services::Ctx)
    } else {
        quote!(&Ctx)
    };
    let mut args = vec![quote!(_ctx: #ctx_ty)];
    if !op.public {
        args.push(if qualified {
            quote!(_auth: immich_services::Auth)
        } else {
            quote!(_auth: Auth)
        });
    }
    args.push(if qualified {
        quote!(_req: &mut crate::adapter::Req)
    } else {
        quote!(_req: &mut Req)
    });
    match &op.input {
        Input::None => {}
        Input::Params(name) | Input::Request(name) | Input::ParamsWithHeaders(name) => {
            let ident = format_ident!("{name}");
            args.push(if qualified {
                quote!(_input: immich_openapi::#ident)
            } else {
                quote!(_input: #ident)
            });
        }
    }
    if op.raw_request {
        args.push(if qualified {
            quote!(_body: axum::body::Body)
        } else {
            quote!(_body: Body)
        });
    }
    let output = match &op.output {
        Output::Empty => quote!(()),
        Output::Json(ty) => {
            if qualified {
                ty.clone()
            } else {
                let text = ty.to_string().replace("immich_openapi :: ", "");
                text.parse().unwrap_or_else(|_| ty.clone())
            }
        }
        Output::Raw => {
            if qualified {
                quote!(axum::response::Response)
            } else {
                quote!(Response)
            }
        }
        Output::Redirect => quote!(immich_services::file_response::Redirect),
    };
    let result = if qualified {
        quote!(immich_core::error::ApiResult<#output>)
    } else {
        quote!(ApiResult<#output>)
    };
    let operation_id = &op.operation_id;
    let error = if qualified {
        quote!(immich_core::error::ApiError::NotImplemented(#operation_id))
    } else {
        quote!(ApiError::NotImplemented(#operation_id))
    };
    quote! {
        pub async fn #function(#(#args),*) -> #result {
            Err(#error)
        }
    }
}

fn openapi_imports(ops: &[&Op]) -> Vec<proc_macro2::Ident> {
    let mut names = BTreeSet::new();
    for op in ops {
        match &op.input {
            Input::None => {}
            Input::Params(name) | Input::Request(name) | Input::ParamsWithHeaders(name) => {
                names.insert(name.clone());
            }
        }
        if let Output::Json(ty) = &op.output {
            let text = ty.to_string();
            for part in text.split("immich_openapi :: ").skip(1) {
                let name: String = part
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect();
                names.insert(name);
            }
        }
    }
    names
        .into_iter()
        .map(|name| format_ident!("{name}"))
        .collect()
}

fn scaffold(ops: &[&Op]) -> TokenStream {
    let imports = openapi_imports(ops);
    let openapi_use = if imports.is_empty() {
        quote!()
    } else {
        quote!(use immich_openapi::{#(#imports),*};)
    };
    let needs_body = ops.iter().any(|op| op.raw_request);
    let needs_response = ops.iter().any(|op| matches!(op.output, Output::Raw));
    let needs_auth = ops.iter().any(|op| !op.public);
    let body_use = if needs_body {
        quote!(
            use axum::body::Body;
        )
    } else {
        quote!()
    };
    let response_use = if needs_response {
        quote!(
            use axum::response::Response;
        )
    } else {
        quote!()
    };
    let services_use = if needs_auth {
        quote!(
            use immich_services::{Auth, Ctx};
        )
    } else {
        quote!(
            use immich_services::Ctx;
        )
    };
    let functions: Vec<TokenStream> = ops.iter().map(|op| handler_signature(op, false)).collect();
    quote! {
        #body_use
        #response_use
        use immich_core::error::{ApiError, ApiResult};
        #openapi_use
        #services_use

        use crate::adapter::Req;

        #(#functions)*
    }
}

fn space_items(text: &str) -> String {
    const ITEMS: &[&str] = &[
        "pub async fn ",
        "async fn ",
        "pub fn ",
        "pub const ",
        "use axum::Router;",
    ];
    let mut out = String::with_capacity(text.len() + 256);
    let mut previous = "";
    for line in text.lines() {
        let item = ITEMS.iter().any(|prefix| line.starts_with(prefix));
        let crate_use = line.starts_with("use crate::") && !previous.starts_with("use crate::");
        if !out.is_empty() && !previous.is_empty() && (item || crate_use) {
            out.push('\n');
        }
        out.push_str(line);
        out.push('\n');
        previous = line;
    }
    out
}

fn write_if_changed(path: &Path, text: &str, check: bool, stale: &mut Vec<String>) -> Result<()> {
    let current = fs::read_to_string(path).unwrap_or_default();
    if current != text {
        if check {
            stale.push(path.display().to_string());
        } else {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(path, text)?;
        }
    }
    Ok(())
}

pub fn run(root: &Path, check: bool) -> Result<()> {
    let spec = super::load_spec(&root.join("../open-api/immich-openapi-specs.json"))?;
    let zod_meta = crate::zod_meta::load(root)?;
    let ops = collect(&spec, &zod_meta)?;
    let crate_dir = root.join("crates/immich-api/src");
    let mut stale = Vec::new();

    let routes_text = space_items(&render(routes(&ops)?).context("rendering routes.rs")?);
    write_if_changed(
        &crate_dir.join("generated/routes.rs"),
        &routes_text,
        check,
        &mut stale,
    )?;

    let mut by_module: BTreeMap<String, Vec<&Op>> = BTreeMap::new();
    for op in &ops {
        by_module.entry(op.module.clone()).or_default().push(op);
    }
    let modules: Vec<proc_macro2::Ident> =
        by_module.keys().map(|name| names::ident(name)).collect();
    let mod_text = render(quote!(#(pub mod #modules;)*)).context("rendering handlers/mod.rs")?;
    write_if_changed(
        &crate_dir.join("handlers/mod.rs"),
        &mod_text,
        check,
        &mut stale,
    )?;

    let mut created = 0;
    let mut appended = 0;
    for (module, module_ops) in &by_module {
        let path = crate_dir.join(format!("handlers/{module}.rs"));
        match fs::read_to_string(&path) {
            Err(_) => {
                created += 1;
                let text = space_items(
                    &render(scaffold(module_ops)).with_context(|| format!("rendering {module}"))?,
                );
                write_if_changed(&path, &text, check, &mut stale)?;
            }
            Ok(current) => {
                let missing: Vec<&&Op> = module_ops
                    .iter()
                    .filter(|op| !current.contains(&format!("pub async fn {}(", op.function)))
                    .collect();
                if missing.is_empty() {
                    continue;
                }
                appended += missing.len();
                let functions: Vec<TokenStream> = missing
                    .iter()
                    .map(|op| handler_signature(op, true))
                    .collect();
                let addition = space_items(&render(quote!(#(#functions)*))?);
                let text = format!("{}\n{addition}", current.trim_end());
                write_if_changed(&path, &text, check, &mut stale)?;
            }
        }
    }
    eprintln!(
        "api: {} operations, {} hidden PUT routes, {} handler modules ({created} created, {appended} stubs appended)",
        ops.len(),
        HIDDEN_ALIASES.len(),
        by_module.len()
    );
    if !stale.is_empty() {
        bail!("generated API files are stale: {}", stale.join(", "));
    }
    Ok(())
}
