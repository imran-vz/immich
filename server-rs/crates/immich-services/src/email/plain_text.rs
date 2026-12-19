use super::html_dom::{Element, Node, parse};

const WHITESPACE: &[char] = &[' ', '\t', '\r', '\n', '\x0c', '\u{200b}'];

fn is_html_whitespace(c: char) -> bool {
    WHITESPACE.contains(&c)
}

#[derive(Debug, Default)]
struct InlineTextBuilder {
    lines: Vec<Vec<String>>,
    next_line_words: Vec<String>,
    stashed_space: bool,
}

impl InlineTextBuilder {
    fn push_word(&mut self, word: String) {
        self.next_line_words.push(word);
    }

    fn concat_word(&mut self, word: &str) {
        match self.next_line_words.pop() {
            Some(mut last) => {
                last.push_str(word);
                self.next_line_words.push(last);
            }
            None => self.next_line_words.push(word.to_owned()),
        }
    }

    fn start_new_line(&mut self, n: usize) {
        self.lines.push(std::mem::take(&mut self.next_line_words));
        for _ in 1..n {
            self.lines.push(Vec::new());
        }
    }

    fn is_empty(&self) -> bool {
        self.lines.is_empty() && self.next_line_words.is_empty()
    }

    fn clear(&mut self) {
        self.lines.clear();
        self.next_line_words.clear();
    }

    fn render(&self) -> String {
        self.lines
            .iter()
            .chain(std::iter::once(&self.next_line_words))
            .map(|words| words.join(" "))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[derive(Debug)]
enum ItemKind {
    Block,
    List {
        max_prefix_length: usize,
        inter_row_line_breaks: usize,
    },
    ListItem {
        prefix: String,
    },
}

#[derive(Debug)]
struct StackItem {
    kind: ItemKind,
    leading_line_breaks: usize,
    inline: InlineTextBuilder,
    raw_text: String,
    stashed_line_breaks: usize,
    is_pre: bool,
}

impl StackItem {
    fn new(kind: ItemKind, leading_line_breaks: usize, is_pre: bool) -> Self {
        Self {
            kind,
            leading_line_breaks,
            inline: InlineTextBuilder::default(),
            raw_text: String::new(),
            stashed_line_breaks: 0,
            is_pre,
        }
    }

    fn text(&self) -> String {
        if self.inline.is_empty() {
            self.raw_text.clone()
        } else {
            format!("{}{}", self.raw_text, self.inline.render())
        }
    }

    fn add_text(&mut self, text: &str, leading_line_breaks: usize, trailing_line_breaks: usize) {
        let parent_text = self.text();
        let line_breaks = self.stashed_line_breaks.max(leading_line_breaks);
        self.inline.clear();
        if parent_text.is_empty() {
            self.raw_text = text.to_owned();
            self.leading_line_breaks = line_breaks;
        } else {
            self.raw_text = format!("{parent_text}{}{text}", "\n".repeat(line_breaks));
        }
        self.stashed_line_breaks = trailing_line_breaks;
    }
}

#[derive(Debug, Clone, Copy)]
enum Transform {
    Uppercase,
    Collect(usize),
}

struct Builder {
    stack: Vec<StackItem>,
    transforms: Vec<Transform>,
    collected: Vec<String>,
}

impl Builder {
    fn new() -> Self {
        Self {
            stack: vec![StackItem::new(ItemKind::Block, 1, false)],
            transforms: Vec::new(),
            collected: Vec::new(),
        }
    }

    fn top(&mut self) -> &mut StackItem {
        let index = self.stack.len() - 1;
        &mut self.stack[index]
    }

    fn pop(&mut self) -> Option<StackItem> {
        if self.stack.len() > 1 {
            self.stack.pop()
        } else {
            None
        }
    }

    fn transform_word(&mut self, word: &str) -> String {
        let mut value = word.to_owned();
        for transform in self.transforms.iter().rev() {
            match transform {
                Transform::Uppercase => value = value.to_uppercase(),
                Transform::Collect(index) => {
                    if let Some(collected) = self.collected.get_mut(*index) {
                        collected.push_str(&value);
                    }
                }
            }
        }
        value
    }

    fn add_line_break(&mut self) {
        let top = self.top();
        if top.is_pre {
            top.raw_text.push('\n');
        } else {
            top.inline.start_new_line(1);
        }
    }

    fn add_inline(&mut self, text: &str, word_transform: bool) {
        if self.top().is_pre {
            self.top().raw_text.push_str(text);
            return;
        }
        let contains_words = text.chars().any(|c| !is_html_whitespace(c));
        if text.is_empty() || (self.top().stashed_line_breaks > 0 && !contains_words) {
            return;
        }
        let stashed = self.top().stashed_line_breaks;
        if stashed > 0 {
            self.top().inline.start_new_line(stashed);
        }
        let words: Vec<&str> = text
            .split(is_html_whitespace)
            .filter(|word| !word.is_empty())
            .collect();
        let words: Vec<String> = words
            .into_iter()
            .map(|word| {
                if word_transform {
                    self.transform_word(word)
                } else {
                    word.to_owned()
                }
            })
            .collect();
        let leading_whitespace = text.chars().next().is_some_and(is_html_whitespace);
        let trailing_whitespace = text.chars().last().is_some_and(is_html_whitespace);
        let top = self.top();
        let previously_stashed_space = top.inline.stashed_space;
        let any_match = !words.is_empty();
        for (index, word) in words.into_iter().enumerate() {
            if index == 0 && !(previously_stashed_space || leading_whitespace) {
                top.inline.concat_word(&word);
            } else {
                top.inline.push_word(word);
            }
        }
        top.inline.stashed_space = (previously_stashed_space && !any_match) || trailing_whitespace;
        top.stashed_line_breaks = 0;
    }

    fn open_block(&mut self, leading_line_breaks: usize, is_pre: bool) {
        let parent_pre = self.top().is_pre;
        self.stack.push(StackItem::new(
            ItemKind::Block,
            leading_line_breaks,
            is_pre || parent_pre,
        ));
    }

    fn close_block(
        &mut self,
        trailing_line_breaks: usize,
        transform: Option<&dyn Fn(String) -> String>,
    ) {
        let Some(block) = self.pop() else {
            return;
        };
        let text = match transform {
            Some(transform) => transform(block.text()),
            None => block.text(),
        };
        let trailing = block.stashed_line_breaks.max(trailing_line_breaks);
        self.top()
            .add_text(&text, block.leading_line_breaks, trailing);
    }

    fn open_list(&mut self, max_prefix_length: usize, leading_line_breaks: usize) {
        let parent_pre = self.top().is_pre;
        self.stack.push(StackItem::new(
            ItemKind::List {
                max_prefix_length,
                inter_row_line_breaks: 1,
            },
            leading_line_breaks,
            parent_pre,
        ));
    }

    fn open_list_item(&mut self, prefix: String) {
        let (inter_row_line_breaks, parent_pre) = match &self.top().kind {
            ItemKind::List {
                inter_row_line_breaks,
                ..
            } => (*inter_row_line_breaks, self.top().is_pre),
            _ => (1, self.top().is_pre),
        };
        self.stack.push(StackItem::new(
            ItemKind::ListItem { prefix },
            inter_row_line_breaks,
            parent_pre,
        ));
    }

    fn close_list_item(&mut self) {
        let Some(item) = self.pop() else {
            return;
        };
        let prefix = match &item.kind {
            ItemKind::ListItem { prefix } => prefix.clone(),
            _ => String::new(),
        };
        let (max_prefix_length, inter_row_line_breaks) = match &self.top().kind {
            ItemKind::List {
                max_prefix_length,
                inter_row_line_breaks,
            } => (*max_prefix_length, *inter_row_line_breaks),
            _ => (0, 1),
        };
        let prefix_length = prefix.chars().count().max(max_prefix_length);
        let spacing = format!("\n{}", " ".repeat(prefix_length));
        let padded = format!("{prefix:<prefix_length$}");
        let text = format!("{padded}{}", item.text().replace('\n', &spacing));
        let trailing = item.stashed_line_breaks.max(inter_row_line_breaks);
        self.top()
            .add_text(&text, item.leading_line_breaks, trailing);
    }

    fn close_list(&mut self, trailing_line_breaks: usize) {
        let Some(list) = self.pop() else {
            return;
        };
        let text = list.text();
        if !text.is_empty() {
            self.top()
                .add_text(&text, list.leading_line_breaks, trailing_line_breaks);
        }
    }

    fn finish(mut self) -> String {
        while self.stack.len() > 1 {
            self.close_block(1, None);
        }
        self.stack.first().map(StackItem::text).unwrap_or_default()
    }
}

fn walk(nodes: &[Node], builder: &mut Builder, parent: Option<&Element>) {
    for node in nodes {
        match node {
            Node::Text(text) => builder.add_inline(text, true),
            Node::Element(element) if element.is_walkable() => format(element, builder, parent),
            _ => {}
        }
    }
}

fn block(element: &Element, builder: &mut Builder, leading: usize, trailing: usize) {
    builder.open_block(leading, false);
    walk(&element.children, builder, Some(element));
    builder.close_block(trailing, None);
}

fn format(element: &Element, builder: &mut Builder, parent: Option<&Element>) {
    if element.attr("data-skip-in-text") == Some("true") {
        return;
    }
    match element.name.as_str() {
        "img" => {}
        "a" => anchor(element, builder),
        "td" | "th" | "article" | "aside" | "div" | "footer" | "form" | "header" | "main"
        | "nav" | "section" => block(element, builder, 1, 1),
        "blockquote" => {
            builder.open_block(2, false);
            walk(&element.children, builder, Some(element));
            builder.close_block(
                2,
                Some(&|text: String| {
                    text.trim_matches('\n')
                        .split('\n')
                        .map(|line| format!("> {line}"))
                        .collect::<Vec<_>>()
                        .join("\n")
                }),
            );
        }
        "br" => builder.add_line_break(),
        "h1" | "h2" | "h3" => heading(element, builder, 3),
        "h4" | "h5" | "h6" => heading(element, builder, 2),
        "hr" => {
            builder.open_block(2, false);
            builder.add_inline(&"-".repeat(40), true);
            builder.close_block(2, None);
        }
        "p" | "table" => block(element, builder, 2, 2),
        "pre" => {
            builder.open_block(2, true);
            walk(&element.children, builder, Some(element));
            builder.close_block(2, None);
        }
        "ul" => list(element, builder, parent, |_| " * ".to_owned()),
        "ol" => {
            let start = element
                .attr("start")
                .and_then(|value| value.trim().parse::<i64>().ok())
                .unwrap_or(1);
            let kind = element.attr("type").unwrap_or("1").to_owned();
            list(element, builder, parent, move |index| {
                format!(" {}. ", ordered_index(&kind, start + index as i64))
            });
        }
        "wbr" => {}
        _ => walk(&element.children, builder, Some(element)),
    }
}

fn heading(element: &Element, builder: &mut Builder, leading: usize) {
    builder.open_block(leading, false);
    builder.transforms.push(Transform::Uppercase);
    walk(&element.children, builder, Some(element));
    builder.transforms.pop();
    builder.close_block(2, None);
}

fn anchor(element: &Element, builder: &mut Builder) {
    let href = element
        .attr("href")
        .map(|href| href.strip_prefix("mailto:").unwrap_or(href).to_owned())
        .filter(|href| !href.is_empty() && !href.starts_with('#'));
    let Some(href) = href else {
        walk(&element.children, builder, Some(element));
        return;
    };
    let index = builder.collected.len();
    builder.collected.push(String::new());
    builder.transforms.push(Transform::Collect(index));
    walk(&element.children, builder, Some(element));
    builder.transforms.pop();
    let text = builder.collected.get(index).cloned().unwrap_or_default();
    if href != text {
        let addition = if text.is_empty() {
            href
        } else {
            format!(" {href}")
        };
        builder.add_inline(&addition, false);
    }
}

fn list(
    element: &Element,
    builder: &mut Builder,
    parent: Option<&Element>,
    prefix_for: impl Fn(usize) -> String,
) {
    let is_nested = parent.is_some_and(|parent| parent.name == "li");
    let mut index = 0;
    let items: Vec<(&Node, String)> = element
        .children
        .iter()
        .filter(|child| match child {
            Node::Text(text) => !text.chars().all(char::is_whitespace),
            _ => true,
        })
        .map(|child| match child {
            Node::Element(item) if item.name == "li" => {
                let prefix = prefix_for(index);
                index += 1;
                let prefix = if is_nested {
                    prefix.trim_start().to_owned()
                } else {
                    prefix
                };
                (child, prefix)
            }
            _ => (child, String::new()),
        })
        .collect();
    if items.is_empty() {
        return;
    }
    let max_prefix_length = items
        .iter()
        .map(|(_, prefix)| prefix.chars().count())
        .max()
        .unwrap_or(0);
    builder.open_list(max_prefix_length, if is_nested { 1 } else { 2 });
    for (node, prefix) in items {
        builder.open_list_item(prefix);
        walk(std::slice::from_ref(node), builder, Some(element));
        builder.close_list_item();
    }
    builder.close_list(if is_nested { 1 } else { 2 });
}

fn ordered_index(kind: &str, index: i64) -> String {
    match kind {
        "a" => letters(index, b'a'),
        "A" => letters(index, b'A'),
        "i" => roman(index).to_lowercase(),
        "I" => roman(index),
        _ => index.to_string(),
    }
}

fn letters(mut num: i64, base: u8) -> String {
    let mut out = Vec::new();
    while num > 0 {
        num -= 1;
        out.push(char::from(base + u8::try_from(num % 26).unwrap_or(0)));
        num /= 26;
    }
    out.iter().rev().collect()
}

fn roman(num: i64) -> String {
    const VALUES: &[(i64, &str)] = &[
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut remaining = num;
    let mut out = String::new();
    for (value, symbol) in VALUES {
        while remaining >= *value {
            out.push_str(symbol);
            remaining -= value;
        }
    }
    out
}

fn find_bodies(nodes: &[Node], out: &mut Vec<Node>) {
    for node in nodes {
        if let Node::Element(element) = node {
            if element.name == "body" {
                out.push(node.clone());
            } else {
                find_bodies(&element.children, out);
            }
        }
    }
}

pub fn html_to_text(html: &str) -> String {
    let document = parse(html);
    let mut bases = Vec::new();
    find_bodies(&document, &mut bases);
    let nodes = if bases.is_empty() { document } else { bases };
    let mut builder = Builder::new();
    walk(&nodes, &mut builder, None);
    builder.finish()
}
