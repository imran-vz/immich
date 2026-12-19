use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Result, bail};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use super::names;
use super::schema::{Extra, Literal, NumInfo, Schema, Shape, StrInfo};
use super::{Ctx, FieldOverride, Overrides, PatternMessage};

pub fn hook_wrapper_name(schema: &str) -> proc_macro2::Ident {
    format_ident!("refine_{}", names::fn_name(schema))
}

pub const EMAIL_PATTERN: &str = r"^[\p{L}\p{M}\p{N}.!#$%&'*+/=?^_`{|}~-]+@[\p{L}\p{N}](?:[\p{L}\p{M}\p{N}-]{0,61}[\p{L}\p{M}\p{N}])?(?:\.[\p{L}\p{N}](?:[\p{L}\p{M}\p{N}-]{0,61}[\p{L}\p{M}\p{N}])?)*$";

const DATETIME_MESSAGE: &str = "Invalid input: expected ISO 8601 datetime string, received ";
const DATE_MESSAGE: &str = "Invalid input: expected ISO date string (YYYY-MM-DD), received ";
const EMAIL_MESSAGE: &str = "Invalid input: expected email, received ";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Body,
    Param,
}

#[derive(Debug, Clone, Default)]
pub struct ParamFlags {
    pub strict: bool,
    pub comma_split: bool,
    pub loose_bool: bool,
    pub coerce_number: bool,
    pub string_bool: bool,
    pub json_parsed: bool,
    pub zod_messages: bool,
    pub union_message: Option<String>,
}

impl ParamFlags {
    pub fn from_override(value: &FieldOverride) -> Self {
        Self {
            strict: false,
            comma_split: value.comma_split,
            loose_bool: value.loose_bool,
            coerce_number: value.coerce_number,
            string_bool: value.string_bool,
            json_parsed: value.json_parsed,
            zod_messages: value.zod_messages,
            union_message: value.union_message.clone(),
        }
    }
}

pub struct NodeGen<'a> {
    pub ctx: &'a Ctx,
    pub overrides: &'a Overrides,
    pub patterns: BTreeMap<String, usize>,
    pub components_path: TokenStream,
    pub hooks: BTreeSet<String>,
}

pub fn component_static(name: &str) -> proc_macro2::Ident {
    format_ident!("{}", names::static_name(name))
}

fn opt_u64(value: Option<u64>) -> TokenStream {
    match value {
        Some(value) => quote!(Some(#value)),
        None => quote!(None),
    }
}

fn opt_f64(value: Option<f64>) -> TokenStream {
    match value {
        Some(value) => quote!(Some(#value)),
        None => quote!(None),
    }
}

impl<'a> NodeGen<'a> {
    pub fn new(ctx: &'a Ctx, components_path: TokenStream) -> Self {
        Self {
            ctx,
            overrides: &ctx.overrides,
            patterns: BTreeMap::new(),
            components_path,
            hooks: BTreeSet::new(),
        }
    }

    fn pattern_ref(&mut self, pattern: &str) -> TokenStream {
        let next = self.patterns.len();
        let index = *self.patterns.entry(pattern.to_owned()).or_insert(next);
        let ident = format_ident!("PATTERN_{index}");
        quote!(&#ident)
    }

    pub fn pattern_list(&self, name: &str) -> TokenStream {
        let mut ordered: Vec<&usize> = self.patterns.values().collect();
        ordered.sort();
        let idents = ordered
            .into_iter()
            .map(|index| format_ident!("PATTERN_{index}"));
        let list = format_ident!("{name}");
        quote!(pub static #list: &[&crate::zod::Pattern] = &[#(&#idents),*];)
    }

    pub fn pattern_statics(&self) -> Vec<TokenStream> {
        let mut ordered: Vec<(&String, &usize)> = self.patterns.iter().collect();
        ordered.sort_by_key(|(_, index)| **index);
        ordered
            .into_iter()
            .map(|(source, index)| {
                let ident = format_ident!("PATTERN_{index}");
                let flags = if source.contains("\\p{") { "u" } else { "" };
                quote! {
                    static #ident: crate::zod::Pattern = crate::zod::Pattern {
                        source: #source,
                        flags: #flags,
                        regex: ::std::sync::LazyLock::new(|| crate::zod::compile_js_regex(#source)),
                    };
                }
            })
            .collect()
    }

    fn string_node(&mut self, info: &StrInfo, flags: &ParamFlags) -> TokenStream {
        let is_email = info.pattern.as_deref() == Some(EMAIL_PATTERN);
        let pattern_override = info
            .pattern
            .as_ref()
            .and_then(|pattern| self.overrides.pattern_messages.get(pattern))
            .cloned();
        let (format, type_message, format_message) = match (info.format.as_deref(), is_email) {
            (Some("date-time"), _) if flags.zod_messages => (
                quote!(crate::zod::StringFormat::DateTime),
                quote!(crate::zod::Message::Default),
                quote!(crate::zod::Message::Default),
            ),
            (Some("date"), _) if flags.zod_messages => (
                quote!(crate::zod::StringFormat::Date),
                quote!(crate::zod::Message::Default),
                quote!(crate::zod::Message::Default),
            ),
            (None, false) if pattern_override.is_some() => match pattern_override {
                Some(PatternMessage::Typeof {
                    typeof_prefix,
                    format,
                }) => {
                    let format = match format {
                        Some(name) => quote!(crate::zod::StringFormat::Other(#name)),
                        None => quote!(crate::zod::StringFormat::None),
                    };
                    (
                        format,
                        quote!(crate::zod::Message::Typeof(#typeof_prefix)),
                        quote!(crate::zod::Message::Typeof(#typeof_prefix)),
                    )
                }
                Some(PatternMessage::Fixed(text)) => (
                    quote!(crate::zod::StringFormat::None),
                    quote!(crate::zod::Message::Default),
                    quote!(crate::zod::Message::Fixed(#text)),
                ),
                None => (
                    quote!(crate::zod::StringFormat::None),
                    quote!(crate::zod::Message::Default),
                    quote!(crate::zod::Message::Default),
                ),
            },
            (_, true) => (
                quote!(crate::zod::StringFormat::Email),
                quote!(crate::zod::Message::Typeof(#EMAIL_MESSAGE)),
                quote!(crate::zod::Message::Typeof(#EMAIL_MESSAGE)),
            ),
            (Some("date-time"), _) => (
                quote!(crate::zod::StringFormat::DateTime),
                quote!(crate::zod::Message::Typeof(#DATETIME_MESSAGE)),
                quote!(crate::zod::Message::Typeof(#DATETIME_MESSAGE)),
            ),
            (Some("date"), _) => (
                quote!(crate::zod::StringFormat::Date),
                quote!(crate::zod::Message::Typeof(#DATE_MESSAGE)),
                quote!(crate::zod::Message::Typeof(#DATE_MESSAGE)),
            ),
            (Some("uuid"), _) => (
                quote!(crate::zod::StringFormat::Uuid),
                quote!(crate::zod::Message::Default),
                quote!(crate::zod::Message::Default),
            ),
            (Some("uri"), _) => (
                quote!(crate::zod::StringFormat::Url),
                quote!(crate::zod::Message::Default),
                quote!(crate::zod::Message::Default),
            ),
            (Some("base64url"), _) => (
                quote!(crate::zod::StringFormat::Base64Url),
                quote!(crate::zod::Message::Default),
                quote!(crate::zod::Message::Default),
            ),
            (Some(other), _) => (
                quote!(crate::zod::StringFormat::Other(#other)),
                quote!(crate::zod::Message::Default),
                quote!(crate::zod::Message::Default),
            ),
            (None, false) => (
                quote!(crate::zod::StringFormat::None),
                quote!(crate::zod::Message::Default),
                quote!(crate::zod::Message::Default),
            ),
        };
        let pattern = match &info.pattern {
            Some(pattern) => {
                let reference = self.pattern_ref(pattern);
                quote!(Some(#reference))
            }
            None => quote!(None),
        };
        let min_length = opt_u64(info.min_length);
        let max_length = opt_u64(info.max_length);
        quote! {
            &crate::zod::StringNode {
                format: #format,
                pattern: #pattern,
                min_length: #min_length,
                max_length: #max_length,
                type_message: #type_message,
                format_message: #format_message,
            }
        }
    }

    fn number_node(info: &NumInfo, integer: bool) -> TokenStream {
        let minimum = opt_f64(info.minimum);
        let maximum = opt_f64(info.maximum);
        let exclusive_minimum = opt_f64(info.exclusive_minimum);
        let exclusive_maximum = opt_f64(info.exclusive_maximum);
        quote! {
            &crate::zod::NumberNode {
                integer: #integer,
                minimum: #minimum,
                maximum: #maximum,
                exclusive_minimum: #exclusive_minimum,
                exclusive_maximum: #exclusive_maximum,
            }
        }
    }

    fn literals(values: &[Literal]) -> TokenStream {
        let items = values.iter().map(|value| match value {
            Literal::Str(text) => quote!(crate::zod::Literal::Str(#text)),
            Literal::Int(number) => quote!(crate::zod::Literal::Int(#number)),
        });
        quote!(&[#(#items),*])
    }

    fn array_node(
        &mut self,
        items: &Schema,
        min_items: Option<u64>,
        max_items: Option<u64>,
    ) -> Result<TokenStream> {
        let items = self.node(items, Mode::Body, &ParamFlags::default())?;
        let min_items = opt_u64(min_items);
        let max_items = opt_u64(max_items);
        Ok(quote! {
            &crate::zod::ArrayNode {
                items: #items,
                min_items: #min_items,
                max_items: #max_items,
            }
        })
    }

    pub fn object_node(
        &mut self,
        name: &str,
        fields: &[(String, Schema, bool)],
        extra: &Extra,
    ) -> Result<TokenStream> {
        let mut out = Vec::new();
        let ctx = self.ctx;
        for (field_name, schema, required) in ctx.zod_order(name, fields, |field| field.0.as_str())
        {
            let flags = ParamFlags::from_override(&ctx.field_override(name, field_name));
            let node = self.node(schema, Mode::Body, &flags)?;
            let check = match ctx.refinements.fields.get(&format!("{name}.{field_name}")) {
                Some(function) => {
                    let ident = format_ident!("{function}");
                    quote!(Some(crate::refine::fields::#ident))
                }
                None => quote!(None),
            };
            let optional = !required;
            let default = match &schema.default {
                Some(value) => {
                    let text = serde_json::to_string(value)?;
                    quote!(Some(#text))
                }
                None => quote!(None),
            };
            out.push(quote! {
                crate::zod::Field { name: #field_name, node: #node, optional: #optional, default: #default, check: #check }
            });
        }
        let unknown = match extra {
            Extra::Strip => quote!(crate::zod::Unknown::Strip),
            Extra::Reject => quote!(crate::zod::Unknown::Reject),
            Extra::Keep(schema) => {
                let node = self.node(schema, Mode::Body, &ParamFlags::default())?;
                quote!(crate::zod::Unknown::Keep(&#node))
            }
        };
        let refine =
            if !name.is_empty() && ctx.refinements.schemas.iter().any(|schema| schema == name) {
                self.hooks.insert(name.to_owned());
                let wrapper = hook_wrapper_name(name);
                quote!(Some(crate::generated::bodies::#wrapper))
            } else {
                quote!(None)
            };
        Ok(quote! {
            crate::zod::ObjectNode {
                name: #name,
                fields: &[#(#out),*],
                unknown: #unknown,
                refine: #refine,
            }
        })
    }

    pub fn node(&mut self, schema: &Schema, mode: Mode, flags: &ParamFlags) -> Result<TokenStream> {
        let base = match (&schema.shape, mode) {
            (Shape::Ref(name), _) => {
                let ident = component_static(name);
                let path = &self.components_path;
                quote!(crate::zod::Node::Ref(&#path #ident))
            }
            (Shape::Str(info), _) => {
                let node = self.string_node(info, flags);
                quote!(crate::zod::Node::String(#node))
            }
            (Shape::Int(info), _) if flags.coerce_number => {
                let node = Self::number_node(info, true);
                quote!(crate::zod::Node::CoerceNumber(#node))
            }
            (Shape::Num(info), _) if flags.coerce_number => {
                let node = Self::number_node(info, false);
                quote!(crate::zod::Node::CoerceNumber(#node))
            }
            (Shape::Int(info), Mode::Param) if !flags.strict => {
                let node = Self::number_node(info, true);
                quote!(crate::zod::Node::CoerceNumber(#node))
            }
            (Shape::Num(info), Mode::Param) if !flags.strict => {
                let node = Self::number_node(info, false);
                quote!(crate::zod::Node::CoerceNumber(#node))
            }
            (Shape::Int(info), _) => {
                let node = Self::number_node(info, true);
                quote!(crate::zod::Node::Number(#node))
            }
            (Shape::Num(info), _) => {
                let node = Self::number_node(info, false);
                quote!(crate::zod::Node::Number(#node))
            }
            (Shape::Bool, _) if flags.string_bool => quote!(crate::zod::Node::StringBool),
            (Shape::Bool, Mode::Param) if !flags.strict => quote!(crate::zod::Node::StringBool),
            (Shape::Bool, _) if flags.loose_bool => quote!(crate::zod::Node::LooseBool),
            (Shape::Bool, _) => quote!(crate::zod::Node::Boolean),
            (Shape::Null, _) => quote!(crate::zod::Node::Enum(&[])),
            (Shape::Enum(values), _) => {
                let literals = Self::literals(values);
                quote!(crate::zod::Node::Enum(#literals))
            }
            (
                Shape::Array {
                    items,
                    min_items,
                    max_items,
                },
                _,
            ) => {
                let node = self.array_node(items, *min_items, *max_items)?;
                if flags.comma_split {
                    quote!(crate::zod::Node::CommaSplit(#node))
                } else {
                    quote!(crate::zod::Node::Array(#node))
                }
            }
            (Shape::Object(object), _) => {
                let fields: Vec<(String, Schema, bool)> = object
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
                let node = self.object_node("", &fields, &object.extra)?;
                quote!(crate::zod::Node::Object(&#node))
            }
            (Shape::Map(values), _) => {
                let node = self.node(values, Mode::Body, &ParamFlags::default())?;
                quote!(crate::zod::Node::Record(&#node))
            }
            (Shape::Union(options), _) => {
                let mut nodes = Vec::new();
                for option in options {
                    nodes.push(self.node(option, Mode::Body, &ParamFlags::default())?);
                }
                let message = match &flags.union_message {
                    Some(text) => quote!(Some(#text)),
                    None => quote!(None),
                };
                quote!(crate::zod::Node::Union(&crate::zod::UnionNode { options: &[#(#nodes),*], message: #message }))
            }
            (Shape::Any, _) => quote!(crate::zod::Node::Any),
            (Shape::Binary, _) => quote!(crate::zod::Node::Binary),
        };
        let base = if flags.json_parsed {
            quote!(crate::zod::Node::JsonParsed(&#base))
        } else {
            base
        };
        if schema.nullable {
            if let Shape::Null = schema.shape {
                bail!("bare null schema");
            }
            Ok(quote!(crate::zod::Node::Nullable(&#base)))
        } else {
            Ok(base)
        }
    }
}
