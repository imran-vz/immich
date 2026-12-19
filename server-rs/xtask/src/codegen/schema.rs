use anyhow::{Context, Result, bail};
use serde_json::{Map, Value};

#[derive(Debug, Clone, PartialEq)]
pub enum Literal {
    Str(String),
    Int(i64),
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct StrInfo {
    pub format: Option<String>,
    pub pattern: Option<String>,
    pub min_length: Option<u64>,
    pub max_length: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct NumInfo {
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
    pub exclusive_minimum: Option<f64>,
    pub exclusive_maximum: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Extra {
    Strip,
    Reject,
    Keep(Box<Schema>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Property {
    pub name: String,
    pub schema: Schema,
    pub required: bool,
    pub deprecated: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ObjectInfo {
    pub properties: Vec<Property>,
    pub extra: Extra,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Ref(String),
    Str(StrInfo),
    Int(NumInfo),
    Num(NumInfo),
    Bool,
    Null,
    Enum(Vec<Literal>),
    Array {
        items: Box<Schema>,
        min_items: Option<u64>,
        max_items: Option<u64>,
    },
    Object(ObjectInfo),
    Map(Box<Schema>),
    Union(Vec<Schema>),
    Any,
    Binary,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Schema {
    pub shape: Shape,
    pub nullable: bool,
    pub default: Option<Value>,
    pub varnames: Option<Vec<String>>,
}

impl Schema {
    fn new(shape: Shape) -> Self {
        Self {
            shape,
            nullable: false,
            default: None,
            varnames: None,
        }
    }
}

pub fn ref_name(reference: &str) -> Result<String> {
    reference
        .strip_prefix("#/components/schemas/")
        .map(str::to_owned)
        .with_context(|| format!("unsupported $ref {reference}"))
}

fn as_u64(map: &Map<String, Value>, key: &str) -> Option<u64> {
    map.get(key).and_then(Value::as_u64)
}

fn as_f64(map: &Map<String, Value>, key: &str) -> Option<f64> {
    map.get(key).and_then(Value::as_f64)
}

fn num_info(map: &Map<String, Value>) -> NumInfo {
    NumInfo {
        minimum: as_f64(map, "minimum"),
        maximum: as_f64(map, "maximum"),
        exclusive_minimum: as_f64(map, "exclusiveMinimum"),
        exclusive_maximum: as_f64(map, "exclusiveMaximum"),
    }
}

fn parse_literals(values: &[Value]) -> Result<Vec<Literal>> {
    values
        .iter()
        .map(|value| match value {
            Value::String(text) => Ok(Literal::Str(text.clone())),
            Value::Number(number) => number
                .as_i64()
                .map(Literal::Int)
                .with_context(|| format!("unsupported enum number {number}")),
            other => bail!("unsupported enum value {other}"),
        })
        .collect()
}

fn parse_object(map: &Map<String, Value>) -> Result<Shape> {
    let properties = map.get("properties").and_then(Value::as_object);
    let additional = map.get("additionalProperties");
    let required: Vec<&str> = map
        .get("required")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let has_properties = properties.is_some_and(|props| !props.is_empty());
    if !has_properties {
        return Ok(match additional {
            Some(Value::Bool(false)) | None => Shape::Map(Box::new(Schema::new(Shape::Any))),
            Some(Value::Bool(true)) => Shape::Map(Box::new(Schema::new(Shape::Any))),
            Some(schema) => Shape::Map(Box::new(parse(schema)?)),
        });
    }
    let mut out = Vec::new();
    for (name, schema) in properties.into_iter().flatten() {
        let deprecated = schema
            .get("deprecated")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        out.push(Property {
            name: name.clone(),
            schema: parse(schema).with_context(|| format!("property {name}"))?,
            required: required.contains(&name.as_str()),
            deprecated,
        });
    }
    let extra = match additional {
        None => Extra::Strip,
        Some(Value::Bool(false)) => Extra::Reject,
        Some(Value::Bool(true)) => Extra::Keep(Box::new(Schema::new(Shape::Any))),
        Some(schema) => Extra::Keep(Box::new(parse(schema)?)),
    };
    Ok(Shape::Object(ObjectInfo {
        properties: out,
        extra,
    }))
}

fn parse_typed(type_name: &str, map: &Map<String, Value>) -> Result<Shape> {
    if let Some(values) = map.get("enum").and_then(Value::as_array) {
        return Ok(Shape::Enum(parse_literals(values)?));
    }
    Ok(match type_name {
        "string" => {
            let format = map.get("format").and_then(Value::as_str).map(str::to_owned);
            if format.as_deref() == Some("binary") {
                Shape::Binary
            } else {
                Shape::Str(StrInfo {
                    format,
                    pattern: map
                        .get("pattern")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                    min_length: as_u64(map, "minLength"),
                    max_length: as_u64(map, "maxLength"),
                })
            }
        }
        "integer" => Shape::Int(num_info(map)),
        "number" => Shape::Num(num_info(map)),
        "boolean" => Shape::Bool,
        "null" => Shape::Null,
        "array" => {
            let items = map.get("items").context("array without items")?;
            Shape::Array {
                items: Box::new(parse(items)?),
                min_items: as_u64(map, "minItems"),
                max_items: as_u64(map, "maxItems"),
            }
        }
        "object" => parse_object(map)?,
        other => bail!("unsupported type {other}"),
    })
}

pub fn parse(value: &Value) -> Result<Schema> {
    let map = value.as_object().context("schema is not an object")?;
    let default = map.get("default").cloned();
    let mut schema = if let Some(reference) = map.get("$ref").and_then(Value::as_str) {
        Schema::new(Shape::Ref(ref_name(reference)?))
    } else if let Some(options) = map
        .get("anyOf")
        .or_else(|| map.get("oneOf"))
        .and_then(Value::as_array)
    {
        let mut nullable = false;
        let mut branches = Vec::new();
        for option in options {
            let parsed = parse(option)?;
            if parsed.shape == Shape::Null {
                nullable = true;
            } else {
                branches.push(parsed);
            }
        }
        let mut schema = if branches.len() == 1 {
            branches.remove(0)
        } else {
            Schema::new(Shape::Union(branches))
        };
        schema.nullable = schema.nullable || nullable;
        schema
    } else if let Some(all) = map.get("allOf").and_then(Value::as_array) {
        match all.as_slice() {
            [single] => parse(single)?,
            _ => bail!("unsupported allOf with {} members", all.len()),
        }
    } else {
        match map.get("type") {
            Some(Value::String(type_name)) => Schema::new(parse_typed(type_name, map)?),
            Some(Value::Array(types)) => {
                let names: Vec<&str> = types.iter().filter_map(Value::as_str).collect();
                let non_null: Vec<&str> = names
                    .iter()
                    .copied()
                    .filter(|name| *name != "null")
                    .collect();
                let [single] = non_null.as_slice() else {
                    bail!("unsupported type list {names:?}");
                };
                let mut schema = Schema::new(parse_typed(single, map)?);
                schema.nullable = names.contains(&"null");
                schema
            }
            None if map.contains_key("properties") || map.contains_key("additionalProperties") => {
                Schema::new(parse_object(map)?)
            }
            None => Schema::new(Shape::Any),
            Some(other) => bail!("unsupported type value {other}"),
        }
    };
    if schema.default.is_none() {
        schema.default = default;
    }
    if let Some(names) = map.get("x-enum-varnames").and_then(Value::as_array) {
        schema.varnames = Some(
            names
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect(),
        );
    }
    Ok(schema)
}

pub fn contains_number_leaf(schema: &Schema) -> bool {
    match &schema.shape {
        Shape::Num(_) => true,
        Shape::Array { items, .. } => contains_number_leaf(items),
        Shape::Map(values) => contains_number_leaf(values),
        _ => false,
    }
}
