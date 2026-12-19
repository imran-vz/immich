use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde_json::Value;

use super::bodies::operations;
use super::names;
use super::schema::{self, Extra, Schema, Shape};
use super::types::component_type_name;
use super::{Spec, load_spec};

pub const FILE: &str = "crates/immich-openapi/key-order.json";

pub type KeyOrder = BTreeMap<String, Vec<String>>;

pub fn load(root: &Path) -> Result<KeyOrder> {
    let path = root.join(FILE);
    match fs::read_to_string(&path) {
        Ok(text) => {
            serde_json::from_str(&text).with_context(|| format!("parsing {}", path.display()))
        }
        Err(_) => Ok(KeyOrder::new()),
    }
}

#[derive(Default)]
struct Observations {
    sequences: BTreeMap<String, BTreeMap<Vec<String>, usize>>,
    unknown_keys: BTreeMap<String, BTreeSet<String>>,
    unmatched: BTreeSet<String>,
}

impl Observations {
    fn record(&mut self, type_name: &str, keys: Vec<String>) {
        if keys.is_empty() {
            return;
        }
        *self
            .sequences
            .entry(type_name.to_owned())
            .or_default()
            .entry(keys)
            .or_default() += 1;
    }
}

fn union_variant_name(schema: &Schema) -> String {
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

struct Walker<'a> {
    spec: &'a Spec,
    out: Observations,
}

impl Walker<'_> {
    fn resolve<'s>(&'s self, schema: &'s Schema) -> &'s Schema {
        let mut current = schema;
        for _ in 0..16 {
            match &current.shape {
                Shape::Ref(name) => match self.spec.component(name) {
                    Ok(target) => current = target,
                    Err(_) => return current,
                },
                _ => return current,
            }
        }
        current
    }

    fn score(&self, schema: &Schema, value: &Value) -> i64 {
        let target = self.resolve(schema);
        match (&target.shape, value) {
            (Shape::Object(object), Value::Object(map)) => {
                let known = map
                    .keys()
                    .filter(|key| object.properties.iter().any(|p| &p.name == *key))
                    .count();
                let missing_required = object
                    .properties
                    .iter()
                    .filter(|p| p.required && !map.contains_key(&p.name))
                    .count();
                let unknown = map.len() - known;
                i64::try_from(known).unwrap_or(0) * 4
                    - i64::try_from(unknown + missing_required).unwrap_or(0) * 8
            }
            (Shape::Map(_), Value::Object(_)) => 0,
            (Shape::Array { .. }, Value::Array(_)) => 1,
            (Shape::Str(_) | Shape::Enum(_), Value::String(_)) => 1,
            (Shape::Int(_) | Shape::Num(_), Value::Number(_)) => 1,
            (Shape::Bool, Value::Bool(_)) => 1,
            (Shape::Any, _) => 0,
            _ => -1000,
        }
    }

    fn walk(&mut self, schema: &Schema, value: &Value, context: &str) {
        if value.is_null() {
            return;
        }
        match &schema.shape {
            Shape::Ref(name) => {
                let Ok(target) = self.spec.component(name) else {
                    return;
                };
                let target = target.clone();
                self.walk(&target, value, &component_type_name(name));
            }
            Shape::Object(object) => {
                let Value::Object(map) = value else {
                    self.out.unmatched.insert(context.to_owned());
                    return;
                };
                let mut keys = Vec::new();
                for (key, item) in map {
                    match object.properties.iter().find(|p| &p.name == key) {
                        Some(property) => {
                            keys.push(key.clone());
                            let child = format!("{context}{}", names::type_name(key));
                            let property_schema = property.schema.clone();
                            self.walk(&property_schema, item, &child);
                        }
                        None => {
                            if let Extra::Keep(extra) = &object.extra {
                                let extra = (**extra).clone();
                                self.walk(&extra, item, &format!("{context}Additional"));
                            } else {
                                self.out
                                    .unknown_keys
                                    .entry(context.to_owned())
                                    .or_default()
                                    .insert(key.clone());
                            }
                        }
                    }
                }
                self.out.record(context, keys);
            }
            Shape::Array { items, .. } => {
                if let Value::Array(list) = value {
                    let items = (**items).clone();
                    for item in list {
                        self.walk(&items, item, &format!("{context}Item"));
                    }
                }
            }
            Shape::Map(values) => {
                if let Value::Object(map) = value {
                    let values = (**values).clone();
                    for item in map.values() {
                        self.walk(&values, item, &format!("{context}Value"));
                    }
                }
            }
            Shape::Union(options) => {
                let best = options
                    .iter()
                    .map(|option| (self.score(option, value), option))
                    .max_by_key(|(score, _)| *score);
                if let Some((score, option)) = best
                    && score > -1000
                {
                    let option = option.clone();
                    let name = format!("{context}{}", union_variant_name(&option));
                    self.walk(&option, value, &name);
                }
            }
            _ => {}
        }
    }
}

fn response_schemas(spec: &Spec) -> Result<BTreeMap<String, Schema>> {
    let mut out = BTreeMap::new();
    for (_, _, operation) in operations(spec) {
        let Some(operation_id) = operation.get("operationId").and_then(Value::as_str) else {
            continue;
        };
        let Some(responses) = operation.get("responses").and_then(Value::as_object) else {
            continue;
        };
        for (code, response) in responses {
            if !code.starts_with('2') {
                continue;
            }
            if let Some(schema) = response.pointer("/content/application~1json/schema") {
                out.insert(operation_id.to_owned(), schema::parse(schema)?);
                break;
            }
        }
    }
    Ok(out)
}

fn read_records(path: &Path, out: &mut Vec<Value>) -> Result<()> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Ok(());
    }
    if let Ok(value) = serde_json::from_str::<Value>(trimmed) {
        match value {
            Value::Array(items) => out.extend(items),
            other => out.push(other),
        }
        return Ok(());
    }
    for line in trimmed.lines().filter(|line| !line.trim().is_empty()) {
        out.push(
            serde_json::from_str(line).with_context(|| format!("parsing {}", path.display()))?,
        );
    }
    Ok(())
}

fn collect_files(path: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    if path.is_dir() {
        let mut entries: Vec<PathBuf> = fs::read_dir(path)?
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .collect();
        entries.sort();
        for entry in entries {
            collect_files(&entry, out)?;
        }
    } else if path
        .extension()
        .is_some_and(|ext| ext == "json" || ext == "jsonl")
    {
        out.push(path.to_path_buf());
    }
    Ok(())
}

pub fn merge_sequences(sequences: &[(Vec<String>, usize)]) -> (Vec<String>, bool) {
    let mut nodes: Vec<String> = Vec::new();
    for (sequence, _) in sequences {
        for key in sequence {
            if !nodes.contains(key) {
                nodes.push(key.clone());
            }
        }
    }
    let mut before: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    for (sequence, weight) in sequences {
        let positions: Vec<usize> = sequence
            .iter()
            .filter_map(|key| nodes.iter().position(|node| node == key))
            .collect();
        for (i, a) in positions.iter().enumerate() {
            for b in &positions[i + 1..] {
                *before.entry((*a, *b)).or_default() += weight;
            }
        }
    }
    let precedes = |a: usize, b: usize| {
        before.get(&(a, b)).copied().unwrap_or(0) > before.get(&(b, a)).copied().unwrap_or(0)
    };
    let mut remaining: Vec<usize> = (0..nodes.len()).collect();
    let mut order = Vec::new();
    let mut conflict = false;
    while !remaining.is_empty() {
        let free = remaining
            .iter()
            .copied()
            .find(|candidate| !remaining.iter().any(|other| precedes(*other, *candidate)));
        let next = match free {
            Some(next) => next,
            None => {
                conflict = true;
                remaining
                    .iter()
                    .copied()
                    .min_by_key(|candidate| {
                        remaining
                            .iter()
                            .filter(|other| precedes(**other, *candidate))
                            .count()
                    })
                    .unwrap_or(remaining[0])
            }
        };
        remaining.retain(|item| *item != next);
        order.push(nodes[next].clone());
    }
    (order, conflict)
}

pub fn run(root: &Path, args: &[String]) -> Result<()> {
    let merge = args.iter().any(|arg| arg == "--merge");
    let inputs: Vec<&String> = args.iter().filter(|arg| !arg.starts_with("--")).collect();
    if inputs.is_empty() {
        bail!("usage: cargo xtask key-order [--merge] <capture dir or file>...");
    }
    let spec = load_spec(&root.join("../open-api/immich-openapi-specs.json"))?;
    let schemas = response_schemas(&spec)?;
    let mut files = Vec::new();
    for input in inputs {
        collect_files(Path::new(input), &mut files)?;
    }
    let mut records = Vec::new();
    for file in &files {
        read_records(file, &mut records)?;
    }
    let mut walker = Walker {
        spec: &spec,
        out: Observations::default(),
    };
    let mut used = 0;
    let mut unknown_ops = BTreeSet::new();
    for record in &records {
        let Some(operation_id) = record.get("operationId").and_then(Value::as_str) else {
            continue;
        };
        let Some(body) = record.get("body") else {
            continue;
        };
        match schemas.get(operation_id) {
            Some(schema) => {
                used += 1;
                let context = match &schema.shape {
                    Shape::Ref(name) => component_type_name(name),
                    _ => names::type_name(operation_id),
                };
                walker.walk(schema, body, &context);
            }
            None => {
                unknown_ops.insert(operation_id.to_owned());
            }
        }
    }
    let mut observations = walker.out;
    if merge {
        for (name, keys) in load(root)? {
            *observations
                .sequences
                .entry(name)
                .or_default()
                .entry(keys)
                .or_default() += 1;
        }
    }
    let mut out = KeyOrder::new();
    for (name, counted) in &observations.sequences {
        let mut sequences: Vec<(Vec<String>, usize)> = counted
            .iter()
            .map(|(keys, count)| (keys.clone(), *count))
            .collect();
        sequences.sort_by_key(|a| std::cmp::Reverse(a.1));
        let (order, conflict) = merge_sequences(&sequences);
        if conflict {
            eprintln!("key-order: cyclic observations for {name}");
        }
        for (keys, count) in &sequences {
            let positions: Vec<usize> = keys
                .iter()
                .filter_map(|key| order.iter().position(|item| item == key))
                .collect();
            if positions.windows(2).any(|pair| pair[0] > pair[1]) {
                eprintln!("key-order: {name} observed {count}x in a different order: {keys:?}");
            }
        }
        out.insert(name.clone(), order);
    }
    for (name, keys) in &observations.unknown_keys {
        eprintln!("key-order: keys not in the spec for {name}: {keys:?}");
    }
    for name in &observations.unmatched {
        eprintln!("key-order: value did not match schema at {name}");
    }
    if !unknown_ops.is_empty() {
        eprintln!("key-order: records without a JSON response schema: {unknown_ops:?}");
    }
    let text = serde_json::to_string_pretty(&out)? + "\n";
    fs::write(root.join(FILE), text)?;
    eprintln!(
        "key-order: {} files, {used} records, {} types",
        files.len(),
        out.len()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| (*item).to_owned()).collect()
    }

    #[test]
    fn merges_partial_observations() {
        let (order, conflict) = merge_sequences(&[
            (strings(&["id", "name", "createdAt"]), 1),
            (strings(&["id", "description", "name"]), 1),
        ]);
        assert!(!conflict);
        assert_eq!(order, strings(&["id", "description", "name", "createdAt"]));
    }

    #[test]
    fn majority_wins_on_conflict() {
        let (order, _) = merge_sequences(&[
            (strings(&["status", "id"]), 1),
            (strings(&["id", "status"]), 2),
        ]);
        assert_eq!(order, strings(&["id", "status"]));
    }
}
