use std::collections::BTreeSet;

use anyhow::{Context, Result, bail};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use serde_json::{Map, Value};

use super::bodies::operations;
use super::names;
use super::schema::{Literal, Shape, ref_name};
use super::{Ctx, Spec};

pub fn route_to_error_message(method_name: &str) -> String {
    let mut out = String::from("Failed to ");
    let mut in_upper_run = false;
    for c in method_name.chars() {
        if c.is_ascii_uppercase() {
            if !in_upper_run {
                out.push(' ');
            }
            out.push(c.to_ascii_lowercase());
            in_upper_run = true;
        } else {
            out.push(c);
            in_upper_run = false;
        }
    }
    out
}

pub fn op_type_name(operation_id: &str) -> String {
    names::type_name(operation_id)
}

pub fn parameters(operation: &Map<String, Value>) -> Vec<&Map<String, Value>> {
    operation
        .get("parameters")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(Value::as_object).collect())
        .unwrap_or_default()
}

pub fn is_shared_link(operation: &Map<String, Value>) -> bool {
    let names: BTreeSet<&str> = parameters(operation)
        .iter()
        .filter(|parameter| parameter.get("in").and_then(Value::as_str) == Some("query"))
        .filter_map(|parameter| parameter.get("name").and_then(Value::as_str))
        .collect();
    names.contains("key") && names.contains("slug")
}

fn permission_variants(spec: &Spec) -> Result<Vec<(String, String)>> {
    let schema = spec.component("Permission")?;
    let Shape::Enum(values) = &schema.shape else {
        bail!("Permission is not an enum");
    };
    let wires: Vec<String> = values
        .iter()
        .filter_map(|value| match value {
            Literal::Str(text) => Some(text.clone()),
            Literal::Int(_) => None,
        })
        .collect();
    let variants = names::unique_variants(wires.iter().map(String::as_str));
    Ok(wires.into_iter().zip(variants).collect())
}

pub fn method_token(method: &str) -> Result<TokenStream> {
    Ok(match method {
        "get" => quote!(crate::meta::HttpMethod::Get),
        "post" => quote!(crate::meta::HttpMethod::Post),
        "put" => quote!(crate::meta::HttpMethod::Put),
        "patch" => quote!(crate::meta::HttpMethod::Patch),
        "delete" => quote!(crate::meta::HttpMethod::Delete),
        "options" => quote!(crate::meta::HttpMethod::Options),
        other => bail!("unsupported method {other}"),
    })
}

fn request_body(operation: &Map<String, Value>) -> Result<TokenStream> {
    let Some(body) = operation.get("requestBody").and_then(Value::as_object) else {
        return Ok(quote!(crate::meta::RequestBody::None));
    };
    let required = body
        .get("required")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let content = body
        .get("content")
        .and_then(Value::as_object)
        .context("requestBody without content")?;
    let Some((content_type, media)) = content.iter().next() else {
        bail!("requestBody with empty content");
    };
    let schema = media
        .get("schema")
        .context("requestBody media without schema")?;
    let reference = schema.get("$ref").and_then(Value::as_str);
    Ok(match (content_type.as_str(), reference) {
        ("application/json", Some(reference)) => {
            let name = ref_name(reference)?;
            quote!(crate::meta::RequestBody::Json { schema: #name, required: #required })
        }
        ("multipart/form-data", Some(reference)) => {
            let name = ref_name(reference)?;
            quote!(crate::meta::RequestBody::Multipart { schema: #name, required: #required })
        }
        ("application/x-www-form-urlencoded", Some(reference)) => {
            let name = ref_name(reference)?;
            quote!(crate::meta::RequestBody::FormUrlEncoded { schema: #name, required: #required })
        }
        (content_type, None) => {
            quote!(crate::meta::RequestBody::Binary { content_type: #content_type, required: #required })
        }
        (content_type, Some(_)) => bail!("unsupported request content type {content_type}"),
    })
}

fn response(operation: &Map<String, Value>) -> Result<(u16, Vec<u16>, TokenStream)> {
    let responses = operation
        .get("responses")
        .and_then(Value::as_object)
        .context("operation without responses")?;
    let mut statuses = Vec::new();
    let mut success = None;
    for (code, value) in responses {
        let status: u16 = code.parse().with_context(|| format!("status {code}"))?;
        statuses.push(status);
        if success.is_none() && (200..300).contains(&status) {
            success = Some((status, value));
        }
    }
    let (status, value) = success.context("operation without 2xx response")?;
    let content = value.get("content").and_then(Value::as_object);
    let Some((content_type, media)) = content.and_then(|content| content.iter().next()) else {
        return Ok((status, statuses, quote!(crate::meta::ResponseKind::Empty)));
    };
    let schema = media.get("schema").cloned().unwrap_or(Value::Null);
    let kind = if content_type == "application/json" {
        let (array, target) = match schema.get("items") {
            Some(items) => (true, items),
            None => (false, &schema),
        };
        let name = match target.get("$ref").and_then(Value::as_str) {
            Some(reference) => ref_name(reference)?,
            None => target
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or("object")
                .to_owned(),
        };
        quote!(crate::meta::ResponseKind::Json { schema: #name, array: #array })
    } else if schema.get("format").and_then(Value::as_str) == Some("binary") {
        quote!(crate::meta::ResponseKind::Binary { content_type: #content_type })
    } else {
        quote!(crate::meta::ResponseKind::Other { content_type: #content_type })
    };
    Ok((status, statuses, kind))
}

pub fn validation_order(
    ctx: &Ctx,
    operation_id: &str,
    operation: &Map<String, Value>,
) -> Vec<&'static str> {
    let params = parameters(operation);
    let has = |location: &str| {
        params.iter().any(|parameter| {
            parameter.get("in").and_then(Value::as_str) == Some(location)
                && !(location == "query"
                    && is_shared_link(operation)
                    && matches!(
                        parameter.get("name").and_then(Value::as_str),
                        Some("key" | "slug")
                    ))
        })
    };
    let has_body = operation.get("requestBody").is_some();
    let mut declared = Vec::new();
    let body_first = ctx
        .overrides
        .body_before_params
        .iter()
        .any(|name| name == operation_id);
    if body_first && has_body {
        declared.push("Body");
    }
    if has("path") {
        declared.push("Path");
    }
    if has("query") {
        declared.push("Query");
    }
    if has("header") {
        declared.push("Headers");
    }
    if !body_first && has_body {
        declared.push("Body");
    }
    declared.reverse();
    declared
}

pub fn generate(ctx: &Ctx, report: &mut Vec<String>) -> Result<TokenStream> {
    let spec = &ctx.spec;
    let permissions = permission_variants(spec)?;
    let mut variants = Vec::new();
    let mut wires = Vec::new();
    let mut metas = Vec::new();
    let mut unknown_permissions = BTreeSet::new();
    let mut seen_routes = BTreeSet::new();
    for (path, method, operation) in operations(spec) {
        let operation_id = operation
            .get("operationId")
            .and_then(Value::as_str)
            .context("operationId")?;
        let variant = format_ident!("{}", op_type_name(operation_id));
        if !seen_routes.insert((method.to_owned(), path.to_owned())) {
            bail!("duplicate route {method} {path}");
        }
        let method_token = method_token(method)?;
        let tag = operation
            .get("tags")
            .and_then(Value::as_array)
            .and_then(|tags| tags.first())
            .and_then(Value::as_str)
            .unwrap_or("");
        let (success, statuses, response) = response(operation)?;
        let body = request_body(operation)?;
        let public = operation.get("security").is_none();
        let setup = ctx.overrides.setup.iter().any(|name| name == operation_id);
        let admin_only = operation
            .get("x-immich-admin-only")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let shared_link = is_shared_link(operation);
        let permission = match operation.get("x-immich-permission").and_then(Value::as_str) {
            Some(wire) => match permissions.iter().find(|(candidate, _)| candidate == wire) {
                Some((_, variant)) => {
                    let variant = format_ident!("{variant}");
                    quote!(crate::meta::PermissionRequirement::Required(crate::generated::types::Permission::#variant))
                }
                None => {
                    unknown_permissions.insert(wire.to_owned());
                    quote!(crate::meta::PermissionRequirement::All)
                }
            },
            None if ctx
                .overrides
                .permission_not_required
                .iter()
                .any(|name| name == operation_id) =>
            {
                quote!(crate::meta::PermissionRequirement::NotRequired)
            }
            None => quote!(crate::meta::PermissionRequirement::All),
        };
        let error_message = route_to_error_message(operation_id);
        let deprecated = operation
            .get("deprecated")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let params = parameters(operation)
            .into_iter()
            .map(|parameter| {
                let name = parameter.get("name").and_then(Value::as_str).unwrap_or("");
                let required = parameter.get("required").and_then(Value::as_bool).unwrap_or(false);
                let location = match parameter.get("in").and_then(Value::as_str) {
                    Some("path") => quote!(crate::meta::Input::Path),
                    Some("query") => quote!(crate::meta::Input::Query),
                    _ => quote!(crate::meta::Input::Headers),
                };
                quote!(crate::meta::ParamMeta { name: #name, location: #location, required: #required })
            })
            .collect::<Vec<_>>();
        let order = validation_order(ctx, operation_id, operation)
            .into_iter()
            .map(|input| {
                let ident = format_ident!("{input}");
                quote!(crate::meta::Input::#ident)
            })
            .collect::<Vec<_>>();
        metas.push(quote! {
            crate::meta::OperationMeta {
                id: OperationId::#variant,
                operation_id: #operation_id,
                method: #method_token,
                path: #path,
                tag: #tag,
                success_status: #success,
                statuses: &[#(#statuses),*],
                request_body: #body,
                response: #response,
                auth: crate::meta::AuthMeta {
                    public: #public,
                    setup: #setup,
                    admin_only: #admin_only,
                    shared_link: #shared_link,
                    permission: #permission,
                },
                error_message: #error_message,
                params: &[#(#params),*],
                validation_order: &[#(#order),*],
                deprecated: #deprecated,
            }
        });
        variants.push(variant);
        wires.push(operation_id.to_owned());
    }
    if !unknown_permissions.is_empty() {
        report.push(format!(
            "ops: x-immich-permission values missing from Permission enum: {unknown_permissions:?}"
        ));
    }
    for name in ctx
        .overrides
        .setup
        .iter()
        .chain(&ctx.overrides.permission_not_required)
        .chain(&ctx.overrides.body_before_params)
    {
        if !wires.contains(name) {
            bail!("overrides.toml names unknown operation {name}");
        }
    }
    report.push(format!("ops: {} operations", variants.len()));
    let count = variants.len();
    let indices: Vec<usize> = (0..count).collect();
    Ok(quote! {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum OperationId {
            #( #variants, )*
        }

        impl OperationId {
            pub const COUNT: usize = #count;

            pub const ALL: &'static [OperationId] = &[#( OperationId::#variants ),*];

            pub const fn index(self) -> usize {
                match self {
                    #( OperationId::#variants => #indices, )*
                }
            }

            pub const fn as_str(self) -> &'static str {
                match self {
                    #( OperationId::#variants => #wires, )*
                }
            }

            pub fn meta(self) -> &'static crate::meta::OperationMeta {
                &OPERATIONS[self.index()]
            }
        }

        impl ::std::fmt::Display for OperationId {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl ::std::str::FromStr for OperationId {
            type Err = crate::enums::UnknownVariant;

            fn from_str(value: &str) -> Result<Self, Self::Err> {
                match value {
                    #( #wires => Ok(OperationId::#variants), )*
                    _ => Err(crate::enums::UnknownVariant::new("OperationId", value)),
                }
            }
        }

        pub static OPERATIONS: &[crate::meta::OperationMeta] = &[#( #metas ),*];
    })
}
