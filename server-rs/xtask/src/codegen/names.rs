use heck::{ToShoutySnakeCase, ToSnakeCase, ToUpperCamelCase};
use proc_macro2::{Ident, Span};

const KEYWORDS: &[&str] = &[
    "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "do", "dyn",
    "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl", "in", "let",
    "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub", "ref", "return",
    "static", "struct", "trait", "true", "try", "type", "typeof", "unsafe", "unsized", "use",
    "virtual", "where", "while", "yield",
];

const UNRAWABLE: &[&str] = &["self", "Self", "super", "crate", "_"];

fn sanitize(text: &str) -> String {
    let mut out: String = text
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if out.is_empty() {
        out.push('_');
    }
    out
}

pub fn ident(name: &str) -> Ident {
    if UNRAWABLE.contains(&name) {
        return Ident::new(&format!("{name}_"), Span::call_site());
    }
    if KEYWORDS.contains(&name) {
        return Ident::new_raw(name, Span::call_site());
    }
    Ident::new(name, Span::call_site())
}

pub fn field_name(wire: &str) -> String {
    let snake = sanitize(&wire.to_snake_case());
    if snake.starts_with(|c: char| c.is_ascii_digit()) {
        format!("_{snake}")
    } else {
        snake
    }
}

pub fn type_name(wire: &str) -> String {
    let camel = sanitize(&wire.to_upper_camel_case()).replace('_', "");
    if camel.is_empty() {
        return "Empty".to_owned();
    }
    if camel.starts_with(|c: char| c.is_ascii_digit()) {
        format!("V{camel}")
    } else {
        camel
    }
}

pub fn variant_name(wire: &str) -> String {
    let spaced: String = wire
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { ' ' })
        .collect();
    let camel = spaced.to_upper_camel_case();
    if camel.is_empty() {
        return "Empty".to_owned();
    }
    if camel.starts_with(|c: char| c.is_ascii_digit()) {
        format!("V{camel}")
    } else if camel == "Self" {
        "SelfValue".to_owned()
    } else {
        camel
    }
}

pub fn static_name(wire: &str) -> String {
    sanitize(&wire.to_shouty_snake_case())
}

pub fn fn_name(wire: &str) -> String {
    field_name(wire)
}

pub fn unique_variants<'a>(wires: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for wire in wires {
        let base = variant_name(wire);
        let mut candidate = base.clone();
        let mut counter = 2;
        while out.contains(&candidate) {
            candidate = format!("{base}{counter}");
            counter += 1;
        }
        out.push(candidate);
    }
    out
}

pub fn is_plain_ident(name: &str) -> bool {
    name.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !KEYWORDS.contains(&name)
        && !UNRAWABLE.contains(&name)
}
