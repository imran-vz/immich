pub mod api;
mod bodies;
pub mod key_order;
mod names;
mod nodes;
mod ops;
mod params;
mod schema;
mod types;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};
use proc_macro2::TokenStream;
use serde::Deserialize;
use serde_json::Value;

pub use schema::{Schema, Shape};

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Overrides {
    #[serde(default)]
    pub setup: Vec<String>,
    #[serde(default)]
    pub permission_not_required: Vec<String>,
    #[serde(default)]
    pub body_before_params: Vec<String>,
    #[serde(default)]
    pub strict_query: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    pub comma_split_query: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    pub query_defaults: BTreeMap<String, BTreeMap<String, Value>>,
    #[serde(default)]
    pub pattern_messages: BTreeMap<String, PatternMessage>,
    #[serde(default)]
    pub fields: BTreeMap<String, FieldOverride>,
    #[serde(default)]
    pub response_schemas: BTreeMap<String, BTreeMap<String, toml::Value>>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum PatternMessage {
    Fixed(String),
    Typeof {
        typeof_prefix: String,
        format: Option<String>,
    },
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldOverride {
    #[serde(default)]
    pub zod_messages: bool,
    #[serde(default)]
    pub comma_split: bool,
    #[serde(default)]
    pub loose_bool: bool,
    #[serde(default)]
    pub coerce_number: bool,
    #[serde(default)]
    pub string_bool: bool,
    #[serde(default)]
    pub json_parsed: bool,
    #[serde(default)]
    pub union_message: Option<String>,
    #[serde(default)]
    pub raw_date: bool,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Refinements {
    #[serde(default)]
    pub schemas: Vec<String>,
    #[serde(default)]
    pub params: Vec<String>,
    #[serde(default)]
    pub fields: BTreeMap<String, String>,
}

pub struct Spec {
    pub raw: Value,
    pub components: Vec<(String, Schema)>,
    pub index: BTreeMap<String, usize>,
}

impl Spec {
    pub fn component(&self, name: &str) -> Result<&Schema> {
        self.index
            .get(name)
            .map(|index| &self.components[*index].1)
            .with_context(|| format!("unknown component {name}"))
    }

    pub fn refs(&self, schema: &Schema, out: &mut BTreeSet<String>) {
        match &schema.shape {
            Shape::Ref(name) => {
                if out.insert(name.clone())
                    && let Ok(target) = self.component(name)
                {
                    self.refs(target, out);
                }
            }
            Shape::Array { items, .. } => self.refs(items, out),
            Shape::Map(values) => self.refs(values, out),
            Shape::Union(options) => {
                for option in options {
                    self.refs(option, out);
                }
            }
            Shape::Object(object) => {
                for property in &object.properties {
                    self.refs(&property.schema, out);
                }
                if let schema::Extra::Keep(extra) = &object.extra {
                    self.refs(extra, out);
                }
            }
            _ => {}
        }
    }
}

pub struct Ctx {
    pub spec: Spec,
    pub overrides: Overrides,
    pub refinements: Refinements,
    pub key_order: key_order::KeyOrder,
    pub zod_meta: crate::zod_meta::ZodMeta,
}

impl Ctx {
    pub fn field_override(&self, schema: &str, field: &str) -> FieldOverride {
        let key = format!("{schema}.{field}");
        let mut out = self.overrides.fields.get(&key).cloned().unwrap_or_default();
        match self.zod_meta.flags.get(&key).map(String::as_str) {
            Some("loose_bool") => out.loose_bool = true,
            Some("coerce_number") => out.coerce_number = true,
            Some("string_bool") => out.string_bool = true,
            Some("json_parsed") => out.json_parsed = true,
            _ => {}
        }
        out
    }

    pub fn zod_order<'a, T>(
        &self,
        schema: &str,
        items: &'a [T],
        name: impl Fn(&T) -> &str,
    ) -> Vec<&'a T> {
        let mut out: Vec<&T> = Vec::with_capacity(items.len());
        if let Some(order) = self.zod_meta.order.get(schema) {
            for key in order {
                if let Some(item) = items.iter().find(|item| name(item) == key) {
                    out.push(item);
                }
            }
        }
        for item in items {
            if !out.iter().any(|existing| name(existing) == name(item)) {
                out.push(item);
            }
        }
        out
    }

    pub fn zod_order_for_keys(&self, keys: &[&str]) -> Option<Vec<String>> {
        let wanted: BTreeSet<&str> = keys.iter().copied().collect();
        let mut found: Option<&Vec<String>> = None;
        for order in self.zod_meta.order.values() {
            let have: BTreeSet<&str> = order.iter().map(String::as_str).collect();
            if have != wanted {
                continue;
            }
            match found {
                Some(existing) if existing != order => return None,
                _ => found = Some(order),
            }
        }
        found.cloned()
    }
}

pub fn load_spec(path: &Path) -> Result<Spec> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let raw: Value = serde_json::from_str(&text)?;
    let schemas = raw
        .pointer("/components/schemas")
        .and_then(Value::as_object)
        .context("spec has no components.schemas")?;
    let mut components = Vec::new();
    let mut index = BTreeMap::new();
    for (name, value) in schemas {
        let parsed = schema::parse(value).with_context(|| format!("schema {name}"))?;
        index.insert(name.clone(), components.len());
        components.push((name.clone(), parsed));
    }
    Ok(Spec {
        raw,
        components,
        index,
    })
}

fn rustfmt(text: &str) -> Result<String> {
    let mut child = Command::new("rustfmt")
        .args(["--edition", "2024", "--emit", "stdout"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("running rustfmt")?;
    child
        .stdin
        .take()
        .context("rustfmt stdin")?
        .write_all(text.as_bytes())?;
    let output = child.wait_with_output()?;
    if !output.status.success() {
        bail!(
            "rustfmt failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    Ok(String::from_utf8(output.stdout)?)
}

pub fn render(tokens: TokenStream) -> Result<String> {
    let file: syn::File = syn::parse2(tokens).context("generated tokens do not parse")?;
    rustfmt(&prettyplease::unparse(&file))
}

pub fn run(root: &Path, check: bool) -> Result<()> {
    let spec_path = root.join("../open-api/immich-openapi-specs.json");
    let crate_dir = root.join("crates/immich-openapi");
    let overrides: Overrides =
        toml::from_str(&fs::read_to_string(crate_dir.join("overrides.toml"))?)?;
    let refinements: Refinements =
        toml::from_str(&fs::read_to_string(crate_dir.join("refinements.toml"))?)?;
    let ctx = Ctx {
        spec: load_spec(&spec_path)?,
        overrides,
        refinements,
        key_order: key_order::load(root)?,
        zod_meta: crate::zod_meta::load(root)?,
    };

    for (name, patches) in &ctx.overrides.response_schemas {
        for pointer in patches.keys() {
            if ctx
                .spec
                .raw
                .pointer(&format!("/components/schemas/{name}{pointer}"))
                .is_none()
            {
                bail!("overrides.toml response_schemas names unknown schema path {name}{pointer}");
            }
        }
    }

    let mut report = Vec::new();
    let outputs = vec![
        ("types.rs", types::generate(&ctx, &mut report)?),
        ("ops.rs", ops::generate(&ctx, &mut report)?),
        ("bodies.rs", bodies::generate(&ctx, &mut report)?),
        ("params.rs", params::generate(&ctx, &mut report)?),
    ];

    let out_dir = crate_dir.join("src/generated");
    fs::create_dir_all(&out_dir)?;
    let mut stale = Vec::new();
    for (name, tokens) in outputs {
        let text = render(tokens).with_context(|| format!("rendering {name}"))?;
        let path = out_dir.join(name);
        let current = fs::read_to_string(&path).unwrap_or_default();
        if current != text {
            if check {
                stale.push(name);
            } else {
                fs::write(&path, text)?;
            }
        }
    }
    for line in &report {
        eprintln!("{line}");
    }
    if !stale.is_empty() {
        bail!("generated files are stale: {}", stale.join(", "));
    }
    Ok(())
}
