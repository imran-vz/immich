use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

pub const FILE: &str = "crates/immich-openapi/zod-meta.json";

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct ZodMeta {
    pub order: BTreeMap<String, Vec<String>>,
    pub flags: BTreeMap<String, String>,
}

pub fn load(root: &Path) -> Result<ZodMeta> {
    let path = root.join(FILE);
    match fs::read_to_string(&path) {
        Ok(text) => {
            serde_json::from_str(&text).with_context(|| format!("parsing {}", path.display()))
        }
        Err(_) => Ok(ZodMeta::default()),
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Ident(String),
    Str(String),
    Num(String),
    Punct(&'static str),
    Other,
}

const PUNCTS: &[&str] = &[
    "...", "===", "!==", "=>", "?.", "??", "==", "!=", "<=", ">=", "&&", "||", "{", "}", "(", ")",
    "[", "]", ",", ":", ";", ".", "=", "?", "!", "<", ">", "+", "-", "*", "%", "&", "|", "^", "~",
    "@", "#",
];

fn regex_allowed(previous: Option<&Tok>) -> bool {
    match previous {
        None => true,
        Some(Tok::Ident(word)) => matches!(
            word.as_str(),
            "return" | "typeof" | "case" | "in" | "of" | "new" | "delete" | "void" | "throw"
        ),
        Some(Tok::Num(_) | Tok::Str(_) | Tok::Other) => false,
        Some(Tok::Punct(punct)) => !matches!(*punct, ")" | "]" | "}"),
    }
}

fn tokenize(source: &str) -> Vec<Tok> {
    let chars: Vec<char> = source.chars().collect();
    let mut out: Vec<Tok> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '/' && chars.get(i + 1) == Some(&'*') {
            i += 2;
            while i + 1 < chars.len() && !(chars[i] == '*' && chars[i + 1] == '/') {
                i += 1;
            }
            i += 2;
            continue;
        }
        if c == '/' && regex_allowed(out.last()) {
            i += 1;
            let mut in_class = false;
            while i < chars.len() {
                match chars[i] {
                    '\\' => i += 1,
                    '[' => in_class = true,
                    ']' => in_class = false,
                    '/' if !in_class => break,
                    _ => {}
                }
                i += 1;
            }
            i += 1;
            while i < chars.len() && chars[i].is_ascii_alphabetic() {
                i += 1;
            }
            out.push(Tok::Other);
            continue;
        }
        if c == '\'' || c == '"' {
            let mut text = String::new();
            i += 1;
            while i < chars.len() && chars[i] != c {
                if chars[i] == '\\' {
                    i += 1;
                }
                if let Some(next) = chars.get(i) {
                    text.push(*next);
                }
                i += 1;
            }
            i += 1;
            out.push(Tok::Str(text));
            continue;
        }
        if c == '`' {
            let mut text = String::new();
            let mut plain = true;
            i += 1;
            while i < chars.len() && chars[i] != '`' {
                if chars[i] == '\\' {
                    i += 2;
                    continue;
                }
                if chars[i] == '$' && chars.get(i + 1) == Some(&'{') {
                    plain = false;
                    let mut depth = 0;
                    while i < chars.len() {
                        match chars[i] {
                            '{' => depth += 1,
                            '}' => {
                                depth -= 1;
                                if depth == 0 {
                                    break;
                                }
                            }
                            _ => {}
                        }
                        i += 1;
                    }
                    i += 1;
                    continue;
                }
                text.push(chars[i]);
                i += 1;
            }
            i += 1;
            out.push(if plain { Tok::Str(text) } else { Tok::Other });
            continue;
        }
        if c.is_ascii_alphabetic() || c == '_' || c == '$' {
            let start = i;
            while i < chars.len()
                && (chars[i].is_ascii_alphanumeric() || chars[i] == '_' || chars[i] == '$')
            {
                i += 1;
            }
            out.push(Tok::Ident(chars[start..i].iter().collect()));
            continue;
        }
        if c.is_ascii_digit() {
            let start = i;
            while i < chars.len()
                && (chars[i].is_ascii_alphanumeric() || chars[i] == '_' || chars[i] == '.')
            {
                i += 1;
            }
            out.push(Tok::Num(chars[start..i].iter().collect()));
            continue;
        }
        let rest: String = chars[i..chars.len().min(i + 3)].iter().collect();
        match PUNCTS.iter().find(|punct| rest.starts_with(**punct)) {
            Some(punct) => {
                i += punct.chars().count();
                out.push(Tok::Punct(punct));
            }
            None => {
                i += 1;
                out.push(Tok::Other);
            }
        }
    }
    out
}

fn is_punct(tok: Option<&Tok>, punct: &str) -> bool {
    matches!(tok, Some(Tok::Punct(value)) if *value == punct)
}

fn is_ident(tok: Option<&Tok>, word: &str) -> bool {
    matches!(tok, Some(Tok::Ident(value)) if value == word)
}

fn closing(tokens: &[Tok], open: usize) -> usize {
    let mut depth = 0i32;
    let mut i = open;
    while i < tokens.len() {
        if let Tok::Punct(punct) = &tokens[i] {
            match *punct {
                "(" | "[" | "{" => depth += 1,
                ")" | "]" | "}" => {
                    depth -= 1;
                    if depth == 0 {
                        return i;
                    }
                }
                _ => {}
            }
        }
        i += 1;
    }
    tokens.len()
}

fn split_top_level(tokens: &[Tok]) -> Vec<&[Tok]> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start = 0;
    for (index, tok) in tokens.iter().enumerate() {
        if let Tok::Punct(punct) = tok {
            match *punct {
                "(" | "[" | "{" => depth += 1,
                ")" | "]" | "}" => depth -= 1,
                "," if depth == 0 => {
                    out.push(&tokens[start..index]);
                    start = index + 1;
                }
                _ => {}
            }
        }
    }
    if start < tokens.len() {
        out.push(&tokens[start..]);
    }
    out
}

fn expression_end(tokens: &[Tok], start: usize) -> usize {
    let mut depth = 0i32;
    let mut i = start;
    while i < tokens.len() {
        match &tokens[i] {
            Tok::Punct(punct) => match *punct {
                "(" | "[" | "{" => depth += 1,
                ")" | "]" | "}" => {
                    if depth == 0 {
                        return i;
                    }
                    depth -= 1;
                }
                ";" | "," if depth == 0 => return i,
                _ => {}
            },
            Tok::Ident(word)
                if depth == 0
                    && i > start
                    && matches!(
                        word.as_str(),
                        "const"
                            | "export"
                            | "class"
                            | "function"
                            | "enum"
                            | "let"
                            | "type"
                            | "interface"
                            | "import"
                    )
                    && !is_punct(tokens.get(i - 1), ".") =>
            {
                return i;
            }
            _ => {}
        }
        i += 1;
    }
    tokens.len()
}

#[derive(Debug, Clone)]
struct Field {
    tokens: Vec<Tok>,
    nested: Option<Obj>,
}

#[derive(Debug, Clone, Default)]
struct Obj {
    keys: Vec<(String, Field)>,
    id: Option<String>,
}

impl Obj {
    fn set(&mut self, key: String, field: Field) {
        match self.keys.iter_mut().find(|(name, _)| *name == key) {
            Some(slot) => slot.1 = field,
            None => self.keys.push((key, field)),
        }
    }
}

#[derive(Debug, Clone)]
enum Val {
    Schema(Obj),
    Shape(Obj),
    Plain(Obj),
    Text(String),
    Other,
}

#[derive(Debug, Clone)]
struct Func {
    params: Vec<String>,
    body: Vec<Tok>,
}

struct Module {
    consts: HashMap<String, Vec<Tok>>,
    functions: HashMap<String, Func>,
}

struct Extractor {
    modules: Vec<Module>,
    enums: HashMap<String, String>,
    memo: HashMap<(usize, String), Val>,
    named: BTreeMap<String, Obj>,
    frames: Vec<HashMap<String, Val>>,
}

impl Extractor {
    fn function(&self, module: usize, name: &str) -> Option<(usize, Func)> {
        if let Some(func) = self.modules[module].functions.get(name) {
            return Some((module, func.clone()));
        }
        self.modules
            .iter()
            .enumerate()
            .find_map(|(index, other)| other.functions.get(name).map(|func| (index, func.clone())))
    }

    fn call(&mut self, module: usize, name: &str, args: &[Tok]) -> Val {
        let Some((owner, func)) = self.function(module, name) else {
            return Val::Other;
        };
        if self.frames.len() > 8 {
            return Val::Other;
        }
        let mut frame = HashMap::new();
        for (param, arg) in func.params.iter().zip(split_top_level(args)) {
            let value = self.eval(module, arg);
            frame.insert(param.clone(), value);
        }
        self.frames.push(frame);
        let value = self.eval(owner, &func.body);
        self.frames.pop();
        value
    }

    fn binding(&self, name: &str) -> Option<Val> {
        self.frames
            .last()
            .and_then(|frame| frame.get(name).cloned())
    }

    fn lookup(&self, module: usize, name: &str) -> Option<(usize, Vec<Tok>)> {
        if let Some(tokens) = self.modules[module].consts.get(name) {
            return Some((module, tokens.clone()));
        }
        self.modules
            .iter()
            .enumerate()
            .find_map(|(index, other)| other.consts.get(name).map(|tokens| (index, tokens.clone())))
    }

    fn resolve_const(&mut self, module: usize, name: &str) -> Val {
        if let Some(value) = self.binding(name) {
            return value;
        }
        let Some((owner, tokens)) = self.lookup(module, name) else {
            return Val::Other;
        };
        let key = (owner, name.to_owned());
        if let Some(value) = self.memo.get(&key) {
            return value.clone();
        }
        self.memo.insert(key.clone(), Val::Other);
        let value = self.eval(owner, &tokens);
        self.memo.insert(key, value.clone());
        value
    }

    fn key_name(&mut self, module: usize, tokens: &[Tok]) -> Option<String> {
        match tokens {
            [Tok::Ident(name)] | [Tok::Str(name)] | [Tok::Num(name)] => Some(name.clone()),
            [Tok::Punct("["), inner @ .., Tok::Punct("]")] => match inner {
                [Tok::Str(name)] => Some(name.clone()),
                [Tok::Ident(owner), Tok::Punct("."), Tok::Ident(member)] => {
                    self.enums.get(&format!("{owner}.{member}")).cloned()
                }
                [Tok::Ident(name)] => match self.lookup(module, name) {
                    Some((_, value)) => match value.as_slice() {
                        [Tok::Str(text)] => Some(text.clone()),
                        _ => None,
                    },
                    None => None,
                },
                _ => None,
            },
            _ => None,
        }
    }

    fn object_literal(&mut self, module: usize, tokens: &[Tok]) -> Obj {
        let mut obj = Obj::default();
        for entry in split_top_level(tokens) {
            if entry.is_empty() {
                continue;
            }
            if is_punct(entry.first(), "...") {
                match self.eval(module, &entry[1..]) {
                    Val::Schema(inner) | Val::Shape(inner) | Val::Plain(inner) => {
                        for (key, field) in inner.keys {
                            obj.set(key, field);
                        }
                    }
                    Val::Text(_) | Val::Other => {}
                }
                continue;
            }
            let colon = {
                let mut depth = 0i32;
                let mut found = None;
                for (index, tok) in entry.iter().enumerate() {
                    if let Tok::Punct(punct) = tok {
                        match *punct {
                            "(" | "[" | "{" => depth += 1,
                            ")" | "]" | "}" => depth -= 1,
                            ":" if depth == 0 => {
                                found = Some(index);
                                break;
                            }
                            _ => {}
                        }
                    }
                }
                found
            };
            let (key_tokens, value_tokens) = match colon {
                Some(index) => (&entry[..index], &entry[index + 1..]),
                None => (entry, entry),
            };
            let Some(key) = self.key_name(module, key_tokens) else {
                continue;
            };
            let nested = match self.eval(module, value_tokens) {
                Val::Schema(inner) => Some(inner),
                _ => None,
            };
            obj.set(
                key,
                Field {
                    tokens: value_tokens.to_vec(),
                    nested,
                },
            );
        }
        obj
    }

    fn mask_keys(&mut self, module: usize, tokens: &[Tok]) -> Vec<String> {
        match self.eval(module, tokens) {
            Val::Plain(obj) => obj.keys.into_iter().map(|(key, _)| key).collect(),
            _ => Vec::new(),
        }
    }

    fn eval(&mut self, module: usize, tokens: &[Tok]) -> Val {
        let mut tokens = tokens;
        while let Some(Tok::Ident(word)) = tokens.first() {
            if matches!(word.as_str(), "export" | "const" | "let" | "await") {
                tokens = &tokens[1..];
            } else {
                break;
            }
        }
        let Some(first) = tokens.first() else {
            return Val::Other;
        };
        let (mut value, mut i) = match first {
            Tok::Punct("{") => {
                let end = closing(tokens, 0);
                (
                    Val::Plain(self.object_literal(module, &tokens[1..end])),
                    end + 1,
                )
            }
            Tok::Punct("(") => {
                let end = closing(tokens, 0);
                (self.eval(module, &tokens[1..end]), end + 1)
            }
            Tok::Ident(name) if name == "z" => {
                let mut i = 1;
                let mut path = Vec::new();
                while is_punct(tokens.get(i), ".") {
                    if let Some(Tok::Ident(member)) = tokens.get(i + 1) {
                        path.push(member.clone());
                    }
                    i += 2;
                    if is_punct(tokens.get(i), "(") {
                        break;
                    }
                }
                let constructor = path.join(".");
                if is_punct(tokens.get(i), "(")
                    && matches!(
                        constructor.as_str(),
                        "object" | "strictObject" | "looseObject"
                    )
                {
                    let end = closing(tokens, i);
                    let args = split_top_level(&tokens[i + 1..end]);
                    let value = match args.first() {
                        Some(arg) if is_punct(arg.first(), "{") => {
                            let inner_end = closing(arg, 0);
                            Val::Schema(self.object_literal(module, &arg[1..inner_end]))
                        }
                        Some(arg) => match self.eval(module, arg) {
                            Val::Plain(obj) | Val::Shape(obj) | Val::Schema(obj) => {
                                Val::Schema(Obj {
                                    keys: obj.keys,
                                    id: None,
                                })
                            }
                            Val::Text(_) | Val::Other => Val::Other,
                        },
                        None => Val::Schema(Obj::default()),
                    };
                    (value, end + 1)
                } else {
                    (Val::Other, i)
                }
            }
            Tok::Ident(name) if name == "createZodDto" && is_punct(tokens.get(1), "(") => {
                let end = closing(tokens, 1);
                let args = split_top_level(&tokens[2..end]);
                let value = match args.first() {
                    Some(arg) if is_punct(arg.first(), "{") => {
                        let inner_end = closing(arg, 0);
                        Val::Schema(self.object_literal(module, &arg[1..inner_end]))
                    }
                    Some(arg) => match self.eval(module, arg) {
                        Val::Schema(obj) => Val::Schema(obj),
                        _ => Val::Other,
                    },
                    None => Val::Other,
                };
                (value, end + 1)
            }
            Tok::Str(text) if tokens.len() == 1 => (Val::Text(text.clone()), 1),
            Tok::Ident(name) => {
                if is_punct(tokens.get(1), "(") {
                    let end = closing(tokens, 1);
                    let name = name.clone();
                    (self.call(module, &name, &tokens[2..end]), end + 1)
                } else {
                    (self.resolve_const(module, name), 1)
                }
            }
            _ => (Val::Other, 1),
        };
        while i < tokens.len() {
            match &tokens[i] {
                Tok::Punct(".") | Tok::Punct("?.") => {
                    let Some(Tok::Ident(method)) = tokens.get(i + 1) else {
                        return Val::Other;
                    };
                    let method = method.clone();
                    i += 2;
                    let args: Vec<Tok> = if is_punct(tokens.get(i), "(") {
                        let end = closing(tokens, i);
                        let args = tokens[i + 1..end].to_vec();
                        i = end + 1;
                        args
                    } else {
                        if method == "shape" {
                            value = match value {
                                Val::Schema(obj) => Val::Shape(obj),
                                other => other,
                            };
                        } else {
                            value = Val::Other;
                        }
                        continue;
                    };
                    value = self.apply_method(module, value, &method, &args);
                }
                Tok::Punct("!") => i += 1,
                Tok::Ident(word) if word == "as" => {
                    i += 1;
                    while i < tokens.len() && !is_punct(tokens.get(i), ".") {
                        i += 1;
                    }
                }
                _ => break,
            }
        }
        value
    }

    fn apply_method(&mut self, module: usize, value: Val, method: &str, args: &[Tok]) -> Val {
        let Val::Schema(mut obj) = value else {
            return Val::Other;
        };
        match method {
            "extend" | "safeExtend" | "merge" => {
                let extension = match args.first() {
                    Some(Tok::Punct("{")) => {
                        let end = closing(args, 0);
                        Val::Plain(self.object_literal(module, &args[1..end]))
                    }
                    _ => self.eval(module, args),
                };
                if let Val::Plain(extra) | Val::Schema(extra) | Val::Shape(extra) = extension {
                    for (key, field) in extra.keys {
                        obj.set(key, field);
                    }
                }
                obj.id = None;
                Val::Schema(obj)
            }
            "pick" => {
                let mask = self.mask_keys(module, args);
                let keys = mask
                    .iter()
                    .filter_map(|key| obj.keys.iter().find(|(name, _)| name == key).cloned())
                    .collect();
                Val::Schema(Obj { keys, id: None })
            }
            "omit" => {
                let mask = self.mask_keys(module, args);
                obj.keys.retain(|(name, _)| !mask.contains(name));
                obj.id = None;
                Val::Schema(obj)
            }
            "meta" => {
                if let Val::Plain(meta) = self.eval(module, args)
                    && let Some((_, field)) = meta.keys.iter().find(|(key, _)| key == "id")
                {
                    let id = match field.tokens.as_slice() {
                        [Tok::Str(id)] => Some(id.clone()),
                        [Tok::Ident(name)] => match self.binding(name) {
                            Some(Val::Text(id)) => Some(id),
                            _ => None,
                        },
                        _ => None,
                    };
                    if let Some(id) = id {
                        obj.id = Some(id.clone());
                        self.named.insert(id, obj.clone());
                    }
                }
                Val::Schema(obj)
            }
            "array" | "keyof" | "and" | "or" => Val::Other,
            _ => Val::Schema(obj),
        }
    }

    fn flag(&mut self, module: usize, tokens: &[Tok], depth: usize) -> Option<&'static str> {
        match tokens.first() {
            Some(Tok::Ident(name)) if name == "configBool" => return Some("loose_bool"),
            Some(Tok::Ident(name)) if name == "stringToBool" => return Some("string_bool"),
            Some(Tok::Ident(name)) if name == "JsonParsed" => return Some("json_parsed"),
            _ => {}
        }
        if is_ident(tokens.first(), "z")
            && is_punct(tokens.get(1), ".")
            && is_ident(tokens.get(2), "coerce")
            && is_punct(tokens.get(3), ".")
            && is_ident(tokens.get(4), "number")
        {
            return Some("coerce_number");
        }
        if depth < 4
            && let Some(Tok::Ident(name)) = tokens.first()
            && name != "z"
            && let Some((owner, value)) = self.lookup(module, name)
        {
            return self.flag(owner, &value, depth + 1);
        }
        None
    }

    fn emit(&mut self, module: usize, name: &str, obj: &Obj, meta: &mut ZodMeta) {
        if meta.order.contains_key(name) {
            return;
        }
        meta.order.insert(
            name.to_owned(),
            obj.keys.iter().map(|(key, _)| key.clone()).collect(),
        );
        for (key, field) in &obj.keys {
            if let Some(flag) = self.flag(module, &field.tokens, 0) {
                meta.flags.insert(format!("{name}.{key}"), flag.to_owned());
            }
            if let Some(nested) = &field.nested {
                let child = nested.id.clone().unwrap_or_else(|| format!("{name}.{key}"));
                self.emit(module, &child, nested, meta);
            }
        }
    }
}

fn collect_enums(tokens: &[Tok], out: &mut HashMap<String, String>) {
    let mut i = 0;
    while i + 2 < tokens.len() {
        if is_ident(tokens.get(i), "enum")
            && let Some(Tok::Ident(name)) = tokens.get(i + 1)
            && is_punct(tokens.get(i + 2), "{")
        {
            let end = closing(tokens, i + 2);
            for entry in split_top_level(&tokens[i + 3..end]) {
                if let [Tok::Ident(member), Tok::Punct("="), Tok::Str(value)] = entry {
                    out.insert(format!("{name}.{member}"), value.clone());
                }
            }
            i = end;
        }
        i += 1;
    }
}

fn collect_consts(tokens: &[Tok]) -> HashMap<String, Vec<Tok>> {
    let mut out = HashMap::new();
    let mut i = 0;
    while i + 2 < tokens.len() {
        if (is_ident(tokens.get(i), "const") || is_ident(tokens.get(i), "let"))
            && let Some(Tok::Ident(name)) = tokens.get(i + 1)
        {
            let mut j = i + 2;
            if is_punct(tokens.get(j), ":") {
                while j < tokens.len() && !is_punct(tokens.get(j), "=") {
                    j += 1;
                }
            }
            if is_punct(tokens.get(j), "=") {
                let end = expression_end(tokens, j + 1);
                out.insert(name.clone(), tokens[j + 1..end].to_vec());
                i = end;
                continue;
            }
        }
        i += 1;
    }
    out
}

fn skip_generics(tokens: &[Tok], start: usize) -> usize {
    if !is_punct(tokens.get(start), "<") {
        return start;
    }
    let mut depth = 0i32;
    let mut i = start;
    while i < tokens.len() {
        match &tokens[i] {
            Tok::Punct("<") => depth += 1,
            Tok::Punct(">") => {
                depth -= 1;
                if depth == 0 {
                    return i + 1;
                }
            }
            Tok::Punct("=>") => {}
            _ => {}
        }
        i += 1;
    }
    tokens.len()
}

fn params(tokens: &[Tok]) -> Vec<String> {
    split_top_level(tokens)
        .into_iter()
        .filter_map(|param| match param.first() {
            Some(Tok::Ident(name)) => Some(name.clone()),
            _ => None,
        })
        .collect()
}

fn function_body(tokens: &[Tok], start: usize) -> Vec<Tok> {
    if !is_punct(tokens.get(start), "{") {
        let end = expression_end(tokens, start);
        return tokens[start..end].to_vec();
    }
    let end = closing(tokens, start);
    let mut depth = 0i32;
    let mut i = start + 1;
    while i < end {
        match &tokens[i] {
            Tok::Punct("(" | "[" | "{") => depth += 1,
            Tok::Punct(")" | "]" | "}") => depth -= 1,
            Tok::Ident(word) if word == "return" && depth == 0 => {
                let stop = expression_end(tokens, i + 1).min(end);
                return tokens[i + 1..stop].to_vec();
            }
            _ => {}
        }
        i += 1;
    }
    Vec::new()
}

fn arrow(tokens: &[Tok]) -> Option<Func> {
    let open = skip_generics(tokens, 0);
    if !is_punct(tokens.get(open), "(") {
        return None;
    }
    let close = closing(tokens, open);
    let mut i = close + 1;
    if is_punct(tokens.get(i), ":") {
        while i < tokens.len() && !is_punct(tokens.get(i), "=>") {
            i += 1;
        }
    }
    if !is_punct(tokens.get(i), "=>") {
        return None;
    }
    Some(Func {
        params: params(&tokens[open + 1..close]),
        body: function_body(tokens, i + 1),
    })
}

fn collect_functions(tokens: &[Tok], consts: &HashMap<String, Vec<Tok>>) -> HashMap<String, Func> {
    let mut out = HashMap::new();
    for (name, value) in consts {
        if let Some(func) = arrow(value) {
            out.insert(name.clone(), func);
        }
    }
    let mut i = 0;
    while i + 2 < tokens.len() {
        if is_ident(tokens.get(i), "function")
            && let Some(Tok::Ident(name)) = tokens.get(i + 1)
        {
            let open = skip_generics(tokens, i + 2);
            if is_punct(tokens.get(open), "(") {
                let close = closing(tokens, open);
                let mut body = close + 1;
                while body < tokens.len() && !is_punct(tokens.get(body), "{") {
                    body += 1;
                }
                out.insert(
                    name.clone(),
                    Func {
                        params: params(&tokens[open + 1..close]),
                        body: function_body(tokens, body),
                    },
                );
                i = closing(tokens, body);
                continue;
            }
        }
        i += 1;
    }
    out
}

fn class_dtos(tokens: &[Tok]) -> Vec<(String, Vec<Tok>)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i + 4 < tokens.len() {
        if is_ident(tokens.get(i), "class")
            && let Some(Tok::Ident(name)) = tokens.get(i + 1)
            && is_ident(tokens.get(i + 2), "extends")
            && is_ident(tokens.get(i + 3), "createZodDto")
            && is_punct(tokens.get(i + 4), "(")
        {
            let end = closing(tokens, i + 4);
            out.push((name.clone(), tokens[i + 3..=end].to_vec()));
            i = end;
        }
        i += 1;
    }
    out
}

fn sources(server: &Path) -> Result<Vec<PathBuf>> {
    let mut files: Vec<PathBuf> = fs::read_dir(server.join("src/dtos"))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
            path.extension().is_some_and(|ext| ext == "ts")
                && !path.to_string_lossy().ends_with(".spec.ts")
        })
        .collect();
    files.sort();
    for extra in ["src/validation.ts", "src/enum.ts"] {
        files.push(server.join(extra));
    }
    Ok(files)
}

pub fn extract(server: &Path) -> Result<ZodMeta> {
    let mut extractor = Extractor {
        modules: Vec::new(),
        enums: HashMap::new(),
        memo: HashMap::new(),
        named: BTreeMap::new(),
        frames: Vec::new(),
    };
    let mut classes = Vec::new();
    let mut module_consts = Vec::new();
    for (index, path) in sources(server)?.iter().enumerate() {
        let text =
            fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        let tokens = tokenize(&text);
        collect_enums(&tokens, &mut extractor.enums);
        let consts = collect_consts(&tokens);
        let functions = collect_functions(&tokens, &consts);
        module_consts.push(
            consts
                .keys()
                .filter(|name| !functions.contains_key(*name))
                .cloned()
                .collect::<Vec<_>>(),
        );
        extractor.modules.push(Module { consts, functions });
        for (name, expr) in class_dtos(&tokens) {
            classes.push((index, name, expr));
        }
    }
    for (module, names) in module_consts.iter().enumerate() {
        for name in names {
            extractor.resolve_const(module, name);
        }
    }
    let mut meta = ZodMeta::default();
    let mut owners: Vec<(usize, String, Obj)> = Vec::new();
    for (module, name, expr) in classes {
        if let Val::Schema(obj) = extractor.eval(module, &expr) {
            owners.push((module, name, obj));
        }
    }
    let named: Vec<(String, Obj)> = extractor
        .named
        .iter()
        .map(|(name, obj)| (name.clone(), obj.clone()))
        .collect();
    for (name, obj) in named {
        extractor.emit(0, &name, &obj, &mut meta);
    }
    for (module, name, obj) in owners {
        extractor.emit(module, &name, &obj, &mut meta);
    }
    Ok(meta)
}

pub fn run(root: &Path) -> Result<()> {
    let meta = extract(&root.join("../server"))?;
    let text = serde_json::to_string_pretty(&meta)? + "\n";
    fs::write(root.join(FILE), text)?;
    eprintln!(
        "zod-meta: {} schemas, {} flagged fields",
        meta.order.len(),
        meta.flags.len()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenizes_regex_literals() {
        let tokens = tokenize("const a = z.string().regex(/^[^/]*$/, `x ${y}`); const b = {}");
        assert!(tokens.contains(&Tok::Ident("b".to_owned())));
        assert_eq!(collect_consts(&tokens).len(), 2);
    }

    #[test]
    fn extends_keep_positions() {
        let source = "const A = z.object({ a: z.string(), b: z.int() });\nconst B = A.extend({ c: configBool, a: z.coerce.number() }).meta({ id: 'B' });\nexport class C extends createZodDto({ ...A.shape, d: z.string() }) {}";
        let tokens = tokenize(source);
        let mut extractor = Extractor {
            modules: vec![Module {
                consts: collect_consts(&tokens),
                functions: HashMap::new(),
            }],
            enums: HashMap::new(),
            memo: HashMap::new(),
            named: BTreeMap::new(),
            frames: Vec::new(),
        };
        let Val::Schema(b) = extractor.resolve_const(0, "B") else {
            panic!("B is not a schema");
        };
        let keys: Vec<&str> = b.keys.iter().map(|(key, _)| key.as_str()).collect();
        assert_eq!(keys, ["a", "b", "c"]);
        let mut meta = ZodMeta::default();
        extractor.emit(0, "B", &b, &mut meta);
        assert_eq!(
            meta.flags.get("B.c").map(String::as_str),
            Some("loose_bool")
        );
        assert_eq!(
            meta.flags.get("B.a").map(String::as_str),
            Some("coerce_number")
        );
        let (_, _, expr) = class_dtos(&tokens)
            .into_iter()
            .map(|(name, expr)| (0, name, expr))
            .next()
            .expect("class dto");
        let Val::Schema(c) = extractor.eval(0, &expr) else {
            panic!("C is not a schema");
        };
        let keys: Vec<&str> = c.keys.iter().map(|(key, _)| key.as_str()).collect();
        assert_eq!(keys, ["a", "b", "d"]);
    }
}
