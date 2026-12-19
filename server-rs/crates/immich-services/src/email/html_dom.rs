#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    Text(String),
    Element(Element),
    Ignored,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<Node>,
}

impl Element {
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    pub fn is_walkable(&self) -> bool {
        !matches!(self.name.as_str(), "script" | "style")
    }
}

const VOID_ELEMENTS: &[&str] = &[
    "area", "base", "basefont", "br", "col", "command", "embed", "frame", "hr", "img", "input",
    "isindex", "keygen", "link", "meta", "param", "source", "track", "wbr",
];

const FORM_TAGS: &[&str] = &[
    "input", "option", "optgroup", "select", "button", "datalist", "textarea",
];
const P_TAG: &[&str] = &["p"];

fn implies_close(name: &str) -> Option<&'static [&'static str]> {
    Some(match name {
        "tr" => &["tr", "th", "td"],
        "th" => &["th"],
        "td" => &["thead", "th", "td"],
        "body" => &["head", "link", "script"],
        "li" => &["li"],
        "select" | "input" | "output" | "button" | "datalist" | "textarea" => FORM_TAGS,
        "option" => &["option"],
        "optgroup" => &["optgroup", "option"],
        "dd" | "dt" => &["dd", "dt"],
        "rt" | "rp" => &["rt", "rp"],
        "tbody" | "tfoot" => &["thead", "tbody"],
        "p" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "address" | "article" | "aside"
        | "blockquote" | "details" | "div" | "dl" | "fieldset" | "figcaption" | "figure"
        | "footer" | "form" | "header" | "hr" | "main" | "nav" | "ol" | "pre" | "section"
        | "table" | "ul" => P_TAG,
        _ => return None,
    })
}

fn is_void(name: &str) -> bool {
    VOID_ELEMENTS.contains(&name)
}

struct TreeBuilder {
    stack: Vec<Element>,
    foreign: Vec<bool>,
}

impl TreeBuilder {
    fn new() -> Self {
        Self {
            stack: vec![Element {
                name: String::new(),
                attrs: Vec::new(),
                children: Vec::new(),
            }],
            foreign: vec![false],
        }
    }

    fn current(&mut self) -> &mut Element {
        let index = self.stack.len() - 1;
        &mut self.stack[index]
    }

    fn text(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        let children = &mut self.current().children;
        if let Some(Node::Text(previous)) = children.last_mut() {
            previous.push_str(text);
        } else {
            children.push(Node::Text(text.to_owned()));
        }
    }

    fn ignored(&mut self) {
        self.current().children.push(Node::Ignored);
    }

    fn open_names(&self) -> impl Iterator<Item = &str> {
        self.stack
            .iter()
            .skip(1)
            .rev()
            .map(|element| element.name.as_str())
    }

    fn close_top(&mut self) {
        if self.stack.len() > 1
            && let Some(element) = self.stack.pop()
        {
            self.current().children.push(Node::Element(element));
        }
    }

    fn open(&mut self, name: &str, attrs: Vec<(String, String)>, self_closing: bool) {
        if let Some(closes) = implies_close(name) {
            while self
                .stack
                .last()
                .is_some_and(|top| self.stack.len() > 1 && closes.contains(&top.name.as_str()))
            {
                self.close_top();
            }
        }
        let element = Element {
            name: name.to_owned(),
            attrs,
            children: Vec::new(),
        };
        if is_void(name) {
            self.current().children.push(Node::Element(element));
            return;
        }
        if name == "math" || name == "svg" {
            self.foreign.push(true);
        } else if matches!(
            name,
            "mi" | "mo"
                | "mn"
                | "ms"
                | "mtext"
                | "annotation-xml"
                | "foreignobject"
                | "desc"
                | "title"
        ) {
            self.foreign.push(false);
        }
        self.stack.push(element);
        if self_closing && self.foreign.last().copied().unwrap_or(false) {
            self.close_top();
        }
    }

    fn close(&mut self, name: &str) {
        if matches!(
            name,
            "math"
                | "svg"
                | "mi"
                | "mo"
                | "mn"
                | "ms"
                | "mtext"
                | "annotation-xml"
                | "foreignobject"
                | "desc"
                | "title"
        ) && self.foreign.len() > 1
        {
            self.foreign.pop();
        }
        if is_void(name) {
            if name == "br" {
                self.current().children.push(Node::Element(Element {
                    name: "br".to_owned(),
                    attrs: Vec::new(),
                    children: Vec::new(),
                }));
            }
            return;
        }
        let position = self.open_names().position(|open| open == name);
        if let Some(position) = position {
            for _ in 0..=position {
                self.close_top();
            }
        } else if name == "p" {
            self.open("p", Vec::new(), false);
            self.close_top();
        }
    }

    fn finish(mut self) -> Vec<Node> {
        while self.stack.len() > 1 {
            self.close_top();
        }
        self.stack
            .pop()
            .map(|root| root.children)
            .unwrap_or_default()
    }
}

fn is_whitespace(c: char) -> bool {
    matches!(c, ' ' | '\n' | '\t' | '\x0c' | '\r')
}

fn is_end_of_tag_section(c: char) -> bool {
    c == '/' || c == '>' || is_whitespace(c)
}

fn decode_text(raw: &str) -> String {
    htmlize::unescape(raw).into_owned()
}

fn decode_attribute(raw: &str) -> String {
    htmlize::unescape_attribute(raw).into_owned()
}

struct Tokenizer<'a> {
    chars: Vec<char>,
    index: usize,
    tree: &'a mut TreeBuilder,
}

impl Tokenizer<'_> {
    fn peek(&self, offset: usize) -> Option<char> {
        self.chars.get(self.index + offset).copied()
    }

    fn slice(&self, start: usize, end: usize) -> String {
        self.chars[start..end.min(self.chars.len())]
            .iter()
            .collect()
    }

    fn find_from(&self, start: usize, target: char) -> Option<usize> {
        (start..self.chars.len()).find(|&i| self.chars[i] == target)
    }

    fn starts_with_ci(&self, at: usize, sequence: &str) -> bool {
        sequence.chars().enumerate().all(|(offset, expected)| {
            self.chars
                .get(at + offset)
                .is_some_and(|c| c.to_ascii_lowercase() == expected)
        })
    }

    fn run(&mut self) {
        let mut text_start = 0;
        while self.index < self.chars.len() {
            if self.chars[self.index] != '<' {
                self.index += 1;
                continue;
            }
            let lt = self.index;
            let Some(next) = self.peek(1) else {
                break;
            };
            let consumed = if next == '!' {
                self.flush_text(text_start, lt);
                self.declaration(lt)
            } else if next == '?' {
                self.flush_text(text_start, lt);
                self.skip_to_gt(lt + 2)
            } else if next.is_ascii_alphabetic() {
                self.flush_text(text_start, lt);
                self.open_tag(lt + 1)
            } else if next == '/' {
                self.flush_text(text_start, lt);
                self.closing_tag(lt + 2)
            } else {
                None
            };
            match consumed {
                Some(end) => {
                    self.index = end;
                    text_start = end;
                }
                None => {
                    if next == '!' || next == '?' || next == '/' || next.is_ascii_alphabetic() {
                        self.index = self.chars.len();
                        text_start = self.chars.len();
                    } else {
                        self.index += 1;
                    }
                }
            }
        }
        self.flush_text(text_start, self.chars.len());
    }

    fn flush_text(&mut self, start: usize, end: usize) {
        if end > start {
            let raw = self.slice(start, end);
            self.tree.text(&decode_text(&raw));
        }
    }

    fn skip_to_gt(&mut self, from: usize) -> Option<usize> {
        let end = self.find_from(from, '>')?;
        self.tree.ignored();
        Some(end + 1)
    }

    fn declaration(&mut self, lt: usize) -> Option<usize> {
        let start = lt + 2;
        if self.chars.get(start) == Some(&'-') && self.chars.get(start + 1) == Some(&'-') {
            self.tree.ignored();
            if self.chars.get(start + 2) == Some(&'>') {
                return Some(start + 3);
            }
            let end = (start + 2..self.chars.len())
                .find(|&i| self.starts_with_ci(i, "-->"))
                .map_or(self.chars.len(), |i| i + 3);
            return Some(end);
        }
        if self.chars.get(start) == Some(&'[') && self.starts_with_ci(start, "[cdata[") {
            let mut i = start + 7;
            while i < self.chars.len() {
                if self.starts_with_ci(i, "]]>") {
                    self.tree.ignored();
                    return Some(i + 3);
                }
                i += 1;
            }
            return None;
        }
        self.skip_to_gt(start)
    }

    fn closing_tag(&mut self, start: usize) -> Option<usize> {
        let mut i = start;
        while self.chars.get(i).copied().is_some_and(is_whitespace) {
            i += 1;
        }
        let first = self.chars.get(i).copied()?;
        if first == '>' {
            return Some(i + 1);
        }
        if !first.is_ascii_alphabetic() {
            return self.skip_to_gt(i);
        }
        let name_start = i;
        while self
            .chars
            .get(i)
            .copied()
            .is_some_and(|c| c != '>' && !is_whitespace(c))
        {
            i += 1;
        }
        let name = self.slice(name_start, i).to_lowercase();
        let end = self.find_from(i, '>')?;
        self.tree.close(&name);
        Some(end + 1)
    }

    fn open_tag(&mut self, start: usize) -> Option<usize> {
        let mut i = start;
        while self
            .chars
            .get(i)
            .copied()
            .is_some_and(|c| !is_end_of_tag_section(c))
        {
            i += 1;
        }
        self.chars.get(i)?;
        let name = self.slice(start, i).to_lowercase();
        let mut attrs: Vec<(String, String)> = Vec::new();
        let mut self_closing = false;
        loop {
            let c = self.chars.get(i).copied()?;
            if c == '>' {
                i += 1;
                break;
            }
            if c == '/' {
                let mut j = i + 1;
                while self.chars.get(j).copied().is_some_and(is_whitespace) {
                    j += 1;
                }
                if self.chars.get(j) == Some(&'>') {
                    self_closing = true;
                    i = j + 1;
                    break;
                }
                i = j;
                continue;
            }
            if is_whitespace(c) {
                i += 1;
                continue;
            }
            let attr_start = i;
            while self
                .chars
                .get(i)
                .copied()
                .is_some_and(|c| c != '=' && !is_end_of_tag_section(c))
            {
                i += 1;
            }
            let attr_name = self.slice(attr_start, i).to_lowercase();
            while self.chars.get(i).copied().is_some_and(is_whitespace) {
                i += 1;
            }
            let mut value = String::new();
            if self.chars.get(i) == Some(&'=') {
                i += 1;
                while self.chars.get(i).copied().is_some_and(is_whitespace) {
                    i += 1;
                }
                match self.chars.get(i).copied()? {
                    quote @ ('"' | '\'') => {
                        let end = self.find_from(i + 1, quote)?;
                        value = decode_attribute(&self.slice(i + 1, end));
                        i = end + 1;
                    }
                    _ => {
                        let value_start = i;
                        while self
                            .chars
                            .get(i)
                            .copied()
                            .is_some_and(|c| c != '>' && !is_whitespace(c))
                        {
                            i += 1;
                        }
                        value = decode_attribute(&self.slice(value_start, i));
                    }
                }
            }
            if !attrs.iter().any(|(key, _)| *key == attr_name) {
                attrs.push((attr_name, value));
            }
        }
        let special = matches!(
            name.as_str(),
            "script" | "style" | "title" | "textarea" | "xmp"
        );
        self.tree.open(&name, attrs, self_closing);
        if special && !self_closing {
            return Some(self.raw_text(i, &name));
        }
        Some(i)
    }

    fn raw_text(&mut self, start: usize, name: &str) -> usize {
        let sequence = format!("</{name}");
        let mut i = start;
        while i < self.chars.len() {
            if self.starts_with_ci(i, &sequence)
                && self
                    .chars
                    .get(i + sequence.chars().count())
                    .copied()
                    .is_some_and(|c| c == '>' || is_whitespace(c))
            {
                let raw = self.slice(start, i);
                if name == "title" {
                    self.tree.text(&decode_text(&raw));
                } else {
                    self.tree.text(&raw);
                }
                let after = i + sequence.chars().count();
                let end = self
                    .find_from(after, '>')
                    .map_or(self.chars.len(), |end| end + 1);
                self.tree.close(name);
                return end;
            }
            i += 1;
        }
        let raw = self.slice(start, self.chars.len());
        if name == "title" {
            self.tree.text(&decode_text(&raw));
        } else {
            self.tree.text(&raw);
        }
        self.chars.len()
    }
}

pub fn parse(html: &str) -> Vec<Node> {
    let mut tree = TreeBuilder::new();
    let mut tokenizer = Tokenizer {
        chars: html.chars().collect(),
        index: 0,
        tree: &mut tree,
    };
    tokenizer.run();
    tree.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(nodes: &[Node]) -> Vec<String> {
        nodes
            .iter()
            .map(|node| match node {
                Node::Text(text) => format!("#{text}"),
                Node::Element(element) => {
                    format!("{}({})", element.name, names(&element.children).join(","))
                }
                Node::Ignored => "!".to_owned(),
            })
            .collect()
    }

    #[test]
    fn implied_closes_and_stray_tags() {
        let dom = parse("<p>a<div>b</div></p></br><DIV Class=\"x\">c &amp; d</DIV>");
        assert_eq!(
            names(&dom),
            vec!["p(#a)", "div(#b)", "p()", "br()", "div(#c & d)"]
        );
    }

    #[test]
    fn raw_text_and_comments() {
        let dom = parse("<style>.a{b}</style><!-- c --><script>x<y</script>t");
        assert_eq!(
            names(&dom),
            vec!["style(#.a{b})", "!", "script(#x<y)", "#t"]
        );
    }
}
