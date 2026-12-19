use std::collections::BTreeSet;

use anyhow::{Result, bail};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use super::Ctx;
use super::names;
use super::schema::{Extra, Literal, ObjectInfo, Property, Schema, Shape, contains_number_leaf};

pub fn component_type_name(name: &str) -> String {
    if names::is_plain_ident(name) {
        name.to_owned()
    } else {
        names::type_name(name)
    }
}

pub struct TypeGen {
    pub items: Vec<TokenStream>,
    pub defined: BTreeSet<String>,
    pub key_order: super::key_order::KeyOrder,
    pub raw_dates: BTreeSet<String>,
}

pub enum FieldKind {
    Plain,
    Nullable,
    Optional,
    OptionalNullable,
}

pub fn field_kind(required: bool, nullable: bool) -> FieldKind {
    match (required, nullable) {
        (true, false) => FieldKind::Plain,
        (true, true) => FieldKind::Nullable,
        (false, false) => FieldKind::Optional,
        (false, true) => FieldKind::OptionalNullable,
    }
}

impl TypeGen {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            defined: BTreeSet::new(),
            key_order: super::key_order::KeyOrder::new(),
            raw_dates: BTreeSet::new(),
        }
    }

    fn reserve(&mut self, name: &str) -> Result<()> {
        if !self.defined.insert(name.to_owned()) {
            bail!("duplicate generated type name {name}");
        }
        Ok(())
    }

    pub fn base_type(&mut self, schema: &Schema, context: &str) -> Result<TokenStream> {
        Ok(match &schema.shape {
            Shape::Ref(name) => {
                let ident = format_ident!("{}", component_type_name(name));
                quote!(#ident)
            }
            Shape::Str(info) => match info.format.as_deref() {
                Some("uuid") => quote!(::uuid::Uuid),
                Some("date-time") => quote!(crate::js::JsDate),
                _ => quote!(String),
            },
            Shape::Int(_) => quote!(i64),
            Shape::Num(_) => quote!(f64),
            Shape::Bool => quote!(bool),
            Shape::Null => quote!(()),
            Shape::Any => quote!(::serde_json::Value),
            Shape::Binary => quote!(crate::js::BinaryField),
            Shape::Array { items, .. } => {
                let inner = self.full_type(items, &format!("{context}Item"))?;
                quote!(Vec<#inner>)
            }
            Shape::Map(values) => {
                let inner = self.full_type(values, &format!("{context}Value"))?;
                quote!(::indexmap::IndexMap<String, #inner>)
            }
            Shape::Enum(values) => {
                self.emit_enum(context, values, schema.varnames.as_deref())?;
                let ident = format_ident!("{context}");
                quote!(#ident)
            }
            Shape::Object(object) => {
                self.emit_struct(context, object)?;
                let ident = format_ident!("{context}");
                quote!(#ident)
            }
            Shape::Union(options) => {
                self.emit_union(context, options)?;
                let ident = format_ident!("{context}");
                quote!(#ident)
            }
        })
    }

    pub fn full_type(&mut self, schema: &Schema, context: &str) -> Result<TokenStream> {
        let base = self.base_type(schema, context)?;
        Ok(if schema.nullable {
            quote!(Option<#base>)
        } else {
            base
        })
    }

    pub fn emit_component(&mut self, name: &str, schema: &Schema) -> Result<()> {
        let type_name = component_type_name(name);
        match &schema.shape {
            Shape::Object(object) if !schema.nullable => self.emit_struct(&type_name, object),
            Shape::Enum(values) if !schema.nullable => {
                self.emit_enum(&type_name, values, schema.varnames.as_deref())
            }
            Shape::Union(options) if !schema.nullable => self.emit_union(&type_name, options),
            _ => {
                self.reserve(&type_name)?;
                let inner = self.full_type(schema, &type_name)?;
                let ident = format_ident!("{type_name}");
                self.items.push(quote!(pub type #ident = #inner;));
                Ok(())
            }
        }
    }

    fn emit_enum(
        &mut self,
        name: &str,
        values: &[Literal],
        varnames: Option<&[String]>,
    ) -> Result<()> {
        self.reserve(name)?;
        let ident = format_ident!("{name}");
        if values.iter().all(|value| matches!(value, Literal::Str(_))) {
            let wires: Vec<&str> = values
                .iter()
                .filter_map(|value| match value {
                    Literal::Str(text) => Some(text.as_str()),
                    Literal::Int(_) => None,
                })
                .collect();
            let variants: Vec<_> = names::unique_variants(wires.iter().copied())
                .into_iter()
                .map(|variant| format_ident!("{variant}"))
                .collect();
            self.items.push(quote! {
                #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, ::serde::Serialize, ::serde::Deserialize)]
                pub enum #ident {
                    #( #[serde(rename = #wires)] #variants, )*
                }

                impl #ident {
                    pub const ALL: &'static [#ident] = &[#( #ident::#variants ),*];

                    pub const fn as_str(self) -> &'static str {
                        match self {
                            #( #ident::#variants => #wires, )*
                        }
                    }
                }

                impl ::std::fmt::Display for #ident {
                    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                        f.write_str(self.as_str())
                    }
                }

                impl ::std::str::FromStr for #ident {
                    type Err = crate::enums::UnknownVariant;

                    fn from_str(value: &str) -> Result<Self, Self::Err> {
                        match value {
                            #( #wires => Ok(#ident::#variants), )*
                            _ => Err(crate::enums::UnknownVariant::new(#name, value)),
                        }
                    }
                }
            });
            return Ok(());
        }
        let numbers: Vec<i64> = values
            .iter()
            .map(|value| match value {
                Literal::Int(number) => Ok(*number),
                Literal::Str(text) => bail!("mixed enum {name} contains {text}"),
            })
            .collect::<Result<_>>()?;
        let wires: Vec<String> = match varnames {
            Some(list) if list.len() == numbers.len() => list.to_vec(),
            _ => numbers.iter().map(i64::to_string).collect(),
        };
        let variants: Vec<_> = names::unique_variants(wires.iter().map(String::as_str))
            .into_iter()
            .map(|variant| format_ident!("{variant}"))
            .collect();
        self.items.push(quote! {
            #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
            pub enum #ident {
                #( #variants, )*
            }

            impl #ident {
                pub const ALL: &'static [#ident] = &[#( #ident::#variants ),*];

                pub const fn as_i64(self) -> i64 {
                    match self {
                        #( #ident::#variants => #numbers, )*
                    }
                }

                pub const fn from_i64(value: i64) -> Option<Self> {
                    match value {
                        #( #numbers => Some(#ident::#variants), )*
                        _ => None,
                    }
                }
            }

            impl ::std::fmt::Display for #ident {
                fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                    write!(f, "{}", self.as_i64())
                }
            }

            impl ::std::str::FromStr for #ident {
                type Err = crate::enums::UnknownVariant;

                fn from_str(value: &str) -> Result<Self, Self::Err> {
                    value
                        .parse::<i64>()
                        .ok()
                        .and_then(Self::from_i64)
                        .ok_or_else(|| crate::enums::UnknownVariant::new(#name, value))
                }
            }

            impl ::serde::Serialize for #ident {
                fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                    serializer.serialize_i64(self.as_i64())
                }
            }

            impl<'de> ::serde::Deserialize<'de> for #ident {
                fn deserialize<D: ::serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                    let value = <i64 as ::serde::Deserialize>::deserialize(deserializer)?;
                    Self::from_i64(value).ok_or_else(|| {
                        <D::Error as ::serde::de::Error>::custom(crate::enums::UnknownVariant::new(#name, &value.to_string()))
                    })
                }
            }
        });
        Ok(())
    }

    fn union_variant_name(&self, schema: &Schema) -> String {
        match &schema.shape {
            Shape::Ref(name) => component_type_name(name),
            Shape::Str(_) => "String".to_owned(),
            Shape::Int(_) => "Integer".to_owned(),
            Shape::Num(_) => "Number".to_owned(),
            Shape::Bool => "Boolean".to_owned(),
            Shape::Array { .. } => "Array".to_owned(),
            Shape::Map(_) | Shape::Object(_) => "Object".to_owned(),
            _ => "Value".to_owned(),
        }
    }

    fn emit_union(&mut self, name: &str, options: &[Schema]) -> Result<()> {
        self.reserve(name)?;
        let ident = format_ident!("{name}");
        let mut variants = Vec::new();
        let mut used: Vec<String> = Vec::new();
        for option in options {
            let base = self.union_variant_name(option);
            let mut variant = base.clone();
            let mut counter = 2;
            while used.contains(&variant) {
                variant = format!("{base}{counter}");
                counter += 1;
            }
            used.push(variant.clone());
            let ty = self.full_type(option, &format!("{name}{variant}"))?;
            let variant_ident = format_ident!("{variant}");
            let attr = if contains_number_leaf(option) {
                quote!(#[serde(serialize_with = "crate::js::number")])
            } else {
                quote!()
            };
            variants.push(quote!(#attr #variant_ident(#ty)));
        }
        self.items.push(quote! {
            #[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
            #[serde(untagged)]
            pub enum #ident {
                #( #variants, )*
            }
        });
        Ok(())
    }

    fn ordered_properties<'o>(&self, name: &str, object: &'o ObjectInfo) -> Vec<&'o Property> {
        let mut out: Vec<&Property> = Vec::with_capacity(object.properties.len());
        if let Some(order) = self.key_order.get(name) {
            for key in order {
                if let Some(property) = object.properties.iter().find(|p| &p.name == key) {
                    out.push(property);
                }
            }
        }
        for property in &object.properties {
            if !out.iter().any(|p| p.name == property.name) {
                out.push(property);
            }
        }
        out
    }

    fn emit_struct(&mut self, name: &str, object: &ObjectInfo) -> Result<()> {
        self.reserve(name)?;
        let ident = format_ident!("{name}");
        let mut fields = Vec::new();
        let mut field_names: Vec<String> = Vec::new();
        let mut all_optional = true;
        for property in self.ordered_properties(name, object) {
            let rust_name = names::field_name(&property.name);
            if field_names.contains(&rust_name) {
                bail!("field name collision {name}.{rust_name}");
            }
            field_names.push(rust_name.clone());
            let field_ident = names::ident(&rust_name);
            let context = format!("{name}{}", names::type_name(&property.name));
            let base = if self
                .raw_dates
                .contains(&format!("{name}.{}", property.name))
            {
                quote!(crate::js::RawOrJsDate)
            } else {
                self.base_type(&property.schema, &context)?
            };
            let wire = property.name.as_str();
            let mut serde_args = Vec::new();
            if field_ident.to_string().trim_start_matches("r#") != wire {
                serde_args.push(quote!(rename = #wire));
            }
            let kind = field_kind(property.required, property.schema.nullable);
            let ty = match kind {
                FieldKind::Plain if matches!(property.schema.shape, Shape::Binary) => {
                    serde_args.push(quote!(default));
                    base
                }
                FieldKind::Plain => {
                    all_optional = false;
                    base
                }
                FieldKind::Nullable => {
                    all_optional = false;
                    quote!(Option<#base>)
                }
                FieldKind::Optional => {
                    serde_args.push(quote!(default));
                    serde_args.push(quote!(skip_serializing_if = "Option::is_none"));
                    quote!(Option<#base>)
                }
                FieldKind::OptionalNullable => {
                    serde_args.push(quote!(default));
                    serde_args.push(quote!(skip_serializing_if = "Option::is_none"));
                    serde_args.push(quote!(deserialize_with = "crate::js::double_option"));
                    quote!(Option<Option<#base>>)
                }
            };
            if contains_number_leaf(&property.schema) {
                serde_args.push(quote!(serialize_with = "crate::js::number"));
            }
            let attr = if serde_args.is_empty() {
                quote!()
            } else {
                quote!(#[serde(#(#serde_args),*)])
            };
            fields.push(quote!(#attr pub #field_ident: #ty));
        }
        if let Extra::Keep(extra) = &object.extra {
            let base = self.full_type(extra, &format!("{name}Additional"))?;
            fields.push(quote! {
                #[serde(flatten)]
                pub additional_properties: ::indexmap::IndexMap<String, #base>
            });
        }
        let derives = if all_optional {
            quote!(#[derive(Debug, Clone, Default, PartialEq, ::serde::Serialize, ::serde::Deserialize)])
        } else {
            quote!(#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)])
        };
        self.items.push(quote! {
            #derives
            pub struct #ident {
                #( #fields, )*
            }
        });
        let deprecated: Vec<&str> = object
            .properties
            .iter()
            .filter(|property| property.deprecated)
            .map(|property| property.name.as_str())
            .collect();
        if !deprecated.is_empty() {
            self.items.push(quote! {
                impl #ident {
                    pub const DEPRECATED_FIELDS: &'static [&'static str] = &[#(#deprecated),*];
                }
            });
        }
        Ok(())
    }
}

pub fn generate(ctx: &Ctx, report: &mut Vec<String>) -> Result<TokenStream> {
    let mut generator = TypeGen::new();
    generator.key_order = ctx.key_order.clone();
    for (key, field) in &ctx.overrides.fields {
        if !field.raw_date {
            continue;
        }
        let known = key.split_once('.').is_some_and(|(schema, property)| {
            ctx.spec.components.iter().any(|(name, component)| {
                name == schema
                    && matches!(&component.shape, Shape::Object(object)
                        if object.properties.iter().any(|candidate| {
                            candidate.name == property
                                && matches!(&candidate.schema.shape, Shape::Str(info) if info.format.as_deref() == Some("date-time"))
                        }))
            })
        });
        if !known {
            bail!("overrides.toml raw_date names unknown date-time field {key}");
        }
        generator.raw_dates.insert(key.clone());
    }
    for hook in &ctx.refinements.schemas {
        if !ctx.spec.index.contains_key(hook) {
            bail!("refinements.toml names unknown schema {hook}");
        }
    }
    for (name, schema) in &ctx.spec.components {
        generator.emit_component(name, schema)?;
    }
    report.push(format!(
        "types: {} components, {} generated type items",
        ctx.spec.components.len(),
        generator.defined.len()
    ));
    let items = generator.items;
    Ok(quote! {
        #![allow(clippy::large_enum_variant, clippy::enum_variant_names, clippy::upper_case_acronyms)]

        #( #items )*
    })
}
