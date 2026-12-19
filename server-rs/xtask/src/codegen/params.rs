use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, bail};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use serde_json::Value;

use super::Ctx;
use super::bodies::{BODY_CONTENT_TYPES, body_schema, operations, parse_fn_name};
use super::names;
use super::nodes::{Mode, NodeGen, ParamFlags};
use super::ops::{is_shared_link, op_type_name, parameters, validation_order};
use super::schema::{self, contains_number_leaf};
use super::types::{TypeGen, component_type_name};

struct Param {
    name: String,
    location: String,
    required: bool,
    schema: schema::Schema,
    flags: ParamFlags,
}

pub fn generate(ctx: &Ctx, report: &mut Vec<String>) -> Result<TokenStream> {
    let spec = &ctx.spec;
    let mut types = TypeGen::new();
    for (name, _) in &spec.components {
        types.defined.insert(component_type_name(name));
    }
    let mut nodes = NodeGen::new(ctx, quote!(super::bodies::));
    let mut items = Vec::new();
    let mut params_count = 0;
    let mut request_count = 0;
    let mut header_ops = Vec::new();
    let params_hooks: BTreeSet<&String> = ctx.refinements.params.iter().collect();
    let mut known_ops = BTreeSet::new();
    let mut dispatch = Vec::new();
    let strict_known: BTreeSet<&String> = ctx
        .overrides
        .strict_query
        .keys()
        .chain(ctx.overrides.comma_split_query.keys())
        .collect();

    for (_, _, operation) in operations(spec) {
        let operation_id = operation
            .get("operationId")
            .and_then(Value::as_str)
            .context("operationId")?;
        known_ops.insert(operation_id.to_owned());
        let op_name = op_type_name(operation_id);
        let shared_link = is_shared_link(operation);
        let strict = ctx.overrides.strict_query.get(operation_id);
        let comma = ctx.overrides.comma_split_query.get(operation_id);
        let mut list = Vec::new();
        let mut passthrough = Vec::new();
        let headers_schema = header_schema(&ctx.zod_meta, operation_id, operation);
        for parameter in parameters(operation) {
            let name = parameter
                .get("name")
                .and_then(Value::as_str)
                .context("parameter name")?
                .to_owned();
            let location = parameter
                .get("in")
                .and_then(Value::as_str)
                .context("parameter in")?
                .to_owned();
            let header_flags = match (&headers_schema, location.as_str()) {
                (Some(schema_name), "header") => Some(ParamFlags::from_override(
                    &ctx.field_override(schema_name, &name),
                )),
                (None, "header") => {
                    header_ops.push(format!("{operation_id}:{name}"));
                    continue;
                }
                _ => None,
            };
            if location == "query" && shared_link && (name == "key" || name == "slug") {
                passthrough.push(name);
                continue;
            }
            let query_default = ctx
                .overrides
                .query_defaults
                .get(operation_id)
                .and_then(|defaults| defaults.get(&name))
                .filter(|_| location == "query");
            let required = query_default.is_none()
                && parameter
                    .get("required")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
            let mut schema = schema::parse(parameter.get("schema").context("parameter schema")?)?;
            if let Some(value) = query_default {
                schema.default = Some(value.clone());
            }
            let flags = header_flags.unwrap_or(ParamFlags {
                strict: location == "query" && strict.is_some_and(|names| names.contains(&name)),
                comma_split: location == "query"
                    && comma.is_some_and(|names| names.contains(&name)),
                ..ParamFlags::default()
            });
            list.push(Param {
                name,
                location,
                required,
                schema,
                flags,
            });
        }
        for name in ctx
            .overrides
            .query_defaults
            .get(operation_id)
            .into_iter()
            .flat_map(BTreeMap::keys)
        {
            if !list.iter().any(|param| &param.name == name) {
                bail!(
                    "overrides.toml query_defaults names unknown parameter {operation_id}.{name}"
                );
            }
        }
        for names_list in [strict, comma].into_iter().flatten() {
            for name in names_list {
                if !list.iter().any(|param| &param.name == name) {
                    bail!("overrides.toml names unknown parameter {operation_id}.{name}");
                }
            }
        }

        let query_names: Vec<&str> = list
            .iter()
            .filter(|param| param.location == "query")
            .map(|param| param.name.as_str())
            .collect();
        if query_names.len() > 1 {
            let with_passthrough: Vec<&str> = query_names
                .iter()
                .copied()
                .chain(passthrough.iter().map(String::as_str))
                .collect();
            let found = ctx
                .zod_order_for_keys(&query_names)
                .or_else(|| ctx.zod_order_for_keys(&with_passthrough));
            match found {
                Some(zod_order) => list.sort_by_key(|param| {
                    (
                        param.location == "query",
                        zod_order.iter().position(|key| key == &param.name),
                    )
                }),
                None => report.push(format!(
                    "params: no unique zod schema for {operation_id} query keys"
                )),
            }
        }
        let order = validation_order(ctx, operation_id, operation);
        let variant = format_ident!("{op_name}");
        let has_params = !list.is_empty() || !passthrough.is_empty();
        let params_ident = format_ident!("{op_name}Params");
        if has_params {
            params_count += 1;
            let mut fields = Vec::new();
            let mut all_optional = true;
            let mut path_fields = Vec::new();
            let mut query_fields = Vec::new();
            let mut header_fields = Vec::new();
            for param in &list {
                let field_ident = names::ident(&names::field_name(&param.name));
                let context = format!("{op_name}{}", names::type_name(&param.name));
                let base = types.full_type(&param.schema, &context)?;
                let wire = param.name.as_str();
                let has_default = param.schema.default.is_some();
                let mut serde_args = vec![quote!(rename = #wire)];
                let ty = if param.required || has_default {
                    all_optional = false;
                    base
                } else {
                    serde_args.push(quote!(default));
                    serde_args.push(quote!(skip_serializing_if = "Option::is_none"));
                    quote!(Option<#base>)
                };
                if contains_number_leaf(&param.schema) {
                    serde_args.push(quote!(serialize_with = "crate::js::number"));
                }
                fields.push(quote!(#[serde(#(#serde_args),*)] pub #field_ident: #ty));
                let node = nodes.node(&param.schema, Mode::Param, &param.flags)?;
                let optional = !param.required;
                let default = match &param.schema.default {
                    Some(value) => {
                        let text = serde_json::to_string(value)?;
                        quote!(Some(#text))
                    }
                    None => quote!(None),
                };
                let field = quote!(crate::zod::Field { name: #wire, node: #node, optional: #optional, default: #default, check: None });
                match param.location.as_str() {
                    "path" => path_fields.push(field),
                    "header" => header_fields.push(field),
                    _ => query_fields.push(field),
                }
            }
            for name in &passthrough {
                let field_ident = names::ident(&names::field_name(name));
                fields.push(quote!(#[serde(rename = #name, default, skip_serializing_if = "Option::is_none")] pub #field_ident: Option<String>));
            }
            let static_base = names::static_name(operation_id);
            let path_static = format_ident!("{static_base}_PATH");
            let query_static = format_ident!("{static_base}_QUERY");
            let spec_static = format_ident!("{static_base}_PARAMS");
            let header_static = format_ident!("{static_base}_HEADERS");
            let header_ref = if header_fields.is_empty() {
                quote!(None)
            } else {
                let object_name = format!("{operation_id}.headers");
                items.push(quote! {
                    static #header_static: crate::zod::ObjectNode = crate::zod::ObjectNode {
                        name: #object_name,
                        fields: &[#(#header_fields),*],
                        unknown: crate::zod::Unknown::Strip,
                        refine: None,
                    };
                });
                quote!(Some(&#header_static))
            };
            let path_ref = if path_fields.is_empty() {
                quote!(None)
            } else {
                let object_name = format!("{operation_id}.path");
                items.push(quote! {
                    static #path_static: crate::zod::ObjectNode = crate::zod::ObjectNode {
                        name: #object_name,
                        fields: &[#(#path_fields),*],
                        unknown: crate::zod::Unknown::Strip,
                        refine: None,
                    };
                });
                quote!(Some(&#path_static))
            };
            let query_ref = if query_fields.is_empty() {
                quote!(None)
            } else {
                let object_name = format!("{operation_id}.query");
                items.push(quote! {
                    static #query_static: crate::zod::ObjectNode = crate::zod::ObjectNode {
                        name: #object_name,
                        fields: &[#(#query_fields),*],
                        unknown: crate::zod::Unknown::Strip,
                        refine: None,
                    };
                });
                quote!(Some(&#query_static))
            };
            let mut sources = order
                .iter()
                .filter_map(|input| match *input {
                    "Path" => Some(quote!(crate::zod::ParamSource::Path)),
                    "Query" => Some(quote!(crate::zod::ParamSource::Query)),
                    _ => None,
                })
                .collect::<Vec<_>>();
            if !header_fields.is_empty() {
                sources.push(quote!(crate::zod::ParamSource::Headers));
            }
            let hook = params_hooks.contains(&operation_id.to_owned());
            let (binding, refine) = if hook {
                let hook_fn = format_ident!("{}", names::fn_name(operation_id));
                (
                    quote!(let mut parsed),
                    quote! {
                        let mut issues = Vec::new();
                        crate::refine::params::#hook_fn(&mut parsed, &mut issues);
                        if !issues.is_empty() {
                            return Err(issues);
                        }
                    },
                )
            } else {
                (quote!(let parsed), quote!())
            };
            let parse_fns = if header_fields.is_empty() {
                quote! {
                    pub fn parse(path: &[(String, String)], query: &[(String, String)]) -> Result<Self, Vec<crate::ValidationIssue>> {
                        let value = crate::zod::parse_params(&#spec_static, path, query)?;
                        #binding: Self = crate::zod::deserialize(value)?;
                        #refine
                        Ok(parsed)
                    }
                }
            } else {
                quote! {
                    pub fn parse(path: &[(String, String)], query: &[(String, String)]) -> Result<Self, Vec<crate::ValidationIssue>> {
                        Self::parse_with_headers(path, query, &[])
                    }

                    pub fn parse_with_headers(path: &[(String, String)], query: &[(String, String)], headers: &[(String, String)]) -> Result<Self, Vec<crate::ValidationIssue>> {
                        let value = crate::zod::parse_params_with_headers(&#spec_static, path, query, headers)?;
                        #binding: Self = crate::zod::deserialize(value)?;
                        #refine
                        Ok(parsed)
                    }
                }
            };
            let derives = if all_optional {
                quote!(#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)])
            } else {
                quote!(#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)])
            };
            items.push(quote! {
                static #spec_static: crate::zod::ParamsSpec = crate::zod::ParamsSpec {
                    path: #path_ref,
                    query: #query_ref,
                    headers: #header_ref,
                    passthrough: &[#(#passthrough),*],
                    order: &[#(#sources),*],
                };

                #derives
                pub struct #params_ident {
                    #( #fields, )*
                }

                impl #params_ident {
                    #parse_fns
                }
            });
        }

        let validated_body = body_schema(operation)?
            .filter(|(content_type, _)| BODY_CONTENT_TYPES.contains(&content_type.as_str()));
        if validated_body.is_some() {
            let request_ident = format_ident!("{op_name}Request");
            dispatch.push(quote!(crate::generated::ops::OperationId::#variant => #request_ident::parse(path, query, body).map(|_| ()),));
        } else if has_params {
            dispatch.push(quote!(crate::generated::ops::OperationId::#variant => #params_ident::parse(path, query).map(|_| ()),));
        }
        if let Some((_, schema_name)) = validated_body {
            request_count += 1;
            let request_ident = format_ident!("{op_name}Request");
            let body_ty = format_ident!("{}", component_type_name(&schema_name));
            let parse_body = parse_fn_name(&schema_name);
            let body_first = order.first() == Some(&"Body");
            if has_params {
                let steps = if body_first {
                    quote! {
                        let body = super::bodies::#parse_body(body)?;
                        let params = #params_ident::parse(path, query)?;
                    }
                } else {
                    quote! {
                        let params = #params_ident::parse(path, query)?;
                        let body = super::bodies::#parse_body(body)?;
                    }
                };
                items.push(quote! {
                    #[derive(Debug, Clone, PartialEq)]
                    pub struct #request_ident {
                        pub params: #params_ident,
                        pub body: #body_ty,
                    }

                    impl #request_ident {
                        pub fn parse(
                            path: &[(String, String)],
                            query: &[(String, String)],
                            body: Option<&::serde_json::Value>,
                        ) -> Result<Self, Vec<crate::ValidationIssue>> {
                            #steps
                            Ok(Self { params, body })
                        }
                    }
                });
            } else {
                items.push(quote! {
                    #[derive(Debug, Clone, PartialEq)]
                    pub struct #request_ident {
                        pub body: #body_ty,
                    }

                    impl #request_ident {
                        pub fn parse(
                            _path: &[(String, String)],
                            _query: &[(String, String)],
                            body: Option<&::serde_json::Value>,
                        ) -> Result<Self, Vec<crate::ValidationIssue>> {
                            let body = super::bodies::#parse_body(body)?;
                            Ok(Self { body })
                        }
                    }
                });
            }
        }
    }
    for name in &ctx.refinements.params {
        if !known_ops.contains(name) {
            bail!("refinements.toml names unknown operation {name}");
        }
    }
    for name in strict_known {
        if !known_ops.contains(name) {
            bail!("overrides.toml names unknown operation {name}");
        }
    }
    report.push(format!(
        "params: {params_count} params structs, {request_count} request structs; header parameters not validated: {}",
        header_ops.join(", ")
    ));
    let inline_types = types.items;
    let patterns = nodes.pattern_statics();
    let pattern_list = nodes.pattern_list("PARAM_PATTERNS");
    Ok(quote! {
        #![allow(clippy::unreadable_literal, clippy::excessive_precision)]

        use crate::generated::types::*;

        #( #patterns )*

        #pattern_list

        #( #inline_types )*

        #( #items )*

        pub fn validate_request(
            operation: crate::generated::ops::OperationId,
            path: &[(String, String)],
            query: &[(String, String)],
            body: Option<&::serde_json::Value>,
        ) -> Result<(), Vec<crate::ValidationIssue>> {
            let _ = (path, query, body);
            #[allow(unreachable_patterns)]
            match operation {
                #( #dispatch )*
                _ => Ok(()),
            }
        }
    })
}

const HAND_PORTED_HEADERS: &[&str] = &["startUpload", "resumeUpload"];

pub fn header_schema(
    zod_meta: &crate::zod_meta::ZodMeta,
    operation_id: &str,
    operation: &serde_json::Map<String, Value>,
) -> Option<String> {
    if HAND_PORTED_HEADERS.contains(&operation_id) {
        return None;
    }
    let names: BTreeSet<&str> = parameters(operation)
        .iter()
        .filter(|parameter| parameter.get("in").and_then(Value::as_str) == Some("header"))
        .filter_map(|parameter| parameter.get("name").and_then(Value::as_str))
        .collect();
    if names.is_empty() {
        return None;
    }
    let mut found = zod_meta.order.iter().filter_map(|(schema, keys)| {
        let have: BTreeSet<&str> = keys.iter().map(String::as_str).collect();
        (have == names).then(|| schema.clone())
    });
    let first = found.next()?;
    found.next().is_none().then_some(first)
}
