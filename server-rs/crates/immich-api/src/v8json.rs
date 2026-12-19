const MAX_CONTEXT: usize = 10;
const MIN_LENGTH_FOR_CONTEXT: usize = MAX_CONTEXT * 2 + 1;
const SPECIAL_STRINGS: &[&str] = &["[object Object]", "undefined", "Infinity", "NaN"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Template {
    ExpectedPropNameOrRBrace,
    ExpectedCommaOrRBrack,
    ExpectedCommaOrRBrace,
    ExpectedColonAfterPropertyName,
    ExpectedDoubleQuotedPropertyName,
    UnterminatedString,
    BadControlCharacter,
    BadEscapedCharacter,
    BadUnicodeEscape,
    NoNumberAfterMinusSign,
    ExponentPartMissingNumber,
    UnterminatedFractionalNumber,
    NonWhitespaceAfterJson,
    UnexpectedNumber,
    UnexpectedString,
}

impl Template {
    fn text(self) -> &'static str {
        match self {
            Template::ExpectedPropNameOrRBrace => "Expected property name or '}'",
            Template::ExpectedCommaOrRBrack => "Expected ',' or ']' after array element",
            Template::ExpectedCommaOrRBrace => "Expected ',' or '}' after property value",
            Template::ExpectedColonAfterPropertyName => "Expected ':' after property name",
            Template::ExpectedDoubleQuotedPropertyName => "Expected double-quoted property name",
            Template::UnterminatedString => "Unterminated string",
            Template::BadControlCharacter => "Bad control character in string literal",
            Template::BadEscapedCharacter => "Bad escaped character",
            Template::BadUnicodeEscape => "Bad Unicode escape",
            Template::NoNumberAfterMinusSign => "No number after minus sign",
            Template::ExponentPartMissingNumber => "Exponent part is missing a number",
            Template::UnterminatedFractionalNumber => "Unterminated fractional number",
            Template::NonWhitespaceAfterJson => "Unexpected non-whitespace character after JSON",
            Template::UnexpectedNumber => "Unexpected number",
            Template::UnexpectedString => "Unexpected string",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Failure {
    EndOfInput,
    Token(usize),
    At(Template, usize),
}

struct Scanner<'a> {
    src: &'a [u16],
    pos: usize,
}

fn is_whitespace(unit: u16) -> bool {
    matches!(unit, 0x20 | 0x09 | 0x0a | 0x0d)
}

fn is_digit(unit: u16) -> bool {
    (u16::from(b'0')..=u16::from(b'9')).contains(&unit)
}

fn is_hex(unit: u16) -> bool {
    is_digit(unit)
        || (u16::from(b'a')..=u16::from(b'f')).contains(&unit)
        || (u16::from(b'A')..=u16::from(b'F')).contains(&unit)
}

fn unit(c: u8) -> u16 {
    u16::from(c)
}

impl Scanner<'_> {
    fn peek(&self) -> Option<u16> {
        self.src.get(self.pos).copied()
    }

    fn skip_whitespace(&mut self) {
        while self.peek().is_some_and(is_whitespace) {
            self.pos += 1;
        }
    }

    fn unexpected_here(&self) -> Failure {
        match self.peek() {
            None => Failure::EndOfInput,
            Some(c) if c == unit(b'"') => Failure::At(Template::UnexpectedString, self.pos),
            Some(c) if c == unit(b'-') || is_digit(c) => {
                Failure::At(Template::UnexpectedNumber, self.pos)
            }
            Some(_) => Failure::Token(self.pos),
        }
    }

    fn document(&mut self) -> Result<(), Failure> {
        self.value()?;
        self.skip_whitespace();
        if self.pos < self.src.len() {
            return Err(Failure::At(Template::NonWhitespaceAfterJson, self.pos));
        }
        Ok(())
    }

    fn value(&mut self) -> Result<(), Failure> {
        self.skip_whitespace();
        let Some(c) = self.peek() else {
            return Err(Failure::EndOfInput);
        };
        match c {
            c if c == unit(b'"') => self.string(),
            c if c == unit(b'-') || is_digit(c) => self.number(),
            c if c == unit(b'{') => self.object(),
            c if c == unit(b'[') => self.array(),
            c if c == unit(b't') => self.literal(b"true"),
            c if c == unit(b'f') => self.literal(b"false"),
            c if c == unit(b'n') => self.literal(b"null"),
            _ => Err(self.unexpected_here()),
        }
    }

    fn literal(&mut self, word: &[u8]) -> Result<(), Failure> {
        self.pos += 1;
        for expected in &word[1..] {
            match self.peek() {
                None => return Err(Failure::EndOfInput),
                Some(c) if c == unit(*expected) => self.pos += 1,
                Some(_) => return Err(self.unexpected_here()),
            }
        }
        Ok(())
    }

    fn digits(&mut self) {
        while self.peek().is_some_and(is_digit) {
            self.pos += 1;
        }
    }

    fn number(&mut self) -> Result<(), Failure> {
        if self.peek() == Some(unit(b'-')) {
            self.pos += 1;
        }
        match self.peek() {
            Some(c) if c == unit(b'0') => {
                self.pos += 1;
                if self.peek().is_some_and(is_digit) {
                    return Err(Failure::At(Template::UnexpectedNumber, self.pos));
                }
            }
            Some(c) if is_digit(c) => self.digits(),
            _ => return Err(Failure::At(Template::NoNumberAfterMinusSign, self.pos)),
        }
        if self.peek() == Some(unit(b'.')) {
            self.pos += 1;
            if !self.peek().is_some_and(is_digit) {
                return Err(Failure::At(
                    Template::UnterminatedFractionalNumber,
                    self.pos,
                ));
            }
            self.digits();
        }
        if matches!(self.peek(), Some(c) if c == unit(b'e') || c == unit(b'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some(c) if c == unit(b'+') || c == unit(b'-')) {
                self.pos += 1;
            }
            if !self.peek().is_some_and(is_digit) {
                return Err(Failure::At(Template::ExponentPartMissingNumber, self.pos));
            }
            self.digits();
        }
        Ok(())
    }

    fn string(&mut self) -> Result<(), Failure> {
        self.pos += 1;
        loop {
            let Some(c) = self.peek() else {
                return Err(Failure::At(Template::UnterminatedString, self.pos));
            };
            if c == unit(b'"') {
                self.pos += 1;
                return Ok(());
            }
            if c < 0x20 {
                return Err(Failure::At(Template::BadControlCharacter, self.pos));
            }
            if c != unit(b'\\') {
                self.pos += 1;
                continue;
            }
            self.pos += 1;
            let Some(escape) = self.peek() else {
                return Err(Failure::At(Template::UnterminatedString, self.pos));
            };
            if b"\"\\/bfnrt".iter().any(|allowed| unit(*allowed) == escape) {
                self.pos += 1;
                continue;
            }
            if escape == unit(b'u') {
                self.pos += 1;
                for _ in 0..4 {
                    match self.peek() {
                        Some(c) if is_hex(c) => self.pos += 1,
                        _ => return Err(Failure::At(Template::BadUnicodeEscape, self.pos)),
                    }
                }
                continue;
            }
            return Err(Failure::At(Template::BadEscapedCharacter, self.pos));
        }
    }

    fn expect(&mut self, c: u8, template: Template) -> Result<(), Failure> {
        self.skip_whitespace();
        if self.peek() == Some(unit(c)) {
            Ok(())
        } else {
            Err(Failure::At(template, self.pos))
        }
    }

    fn object(&mut self) -> Result<(), Failure> {
        self.pos += 1;
        self.skip_whitespace();
        if self.peek() == Some(unit(b'}')) {
            self.pos += 1;
            return Ok(());
        }
        self.expect(b'"', Template::ExpectedPropNameOrRBrace)?;
        loop {
            self.string()?;
            self.expect(b':', Template::ExpectedColonAfterPropertyName)?;
            self.pos += 1;
            self.value()?;
            self.skip_whitespace();
            match self.peek() {
                Some(c) if c == unit(b',') => {
                    self.pos += 1;
                    self.expect(b'"', Template::ExpectedDoubleQuotedPropertyName)?;
                }
                Some(c) if c == unit(b'}') => {
                    self.pos += 1;
                    return Ok(());
                }
                _ => return Err(Failure::At(Template::ExpectedCommaOrRBrace, self.pos)),
            }
        }
    }

    fn array(&mut self) -> Result<(), Failure> {
        self.pos += 1;
        self.skip_whitespace();
        if self.peek() == Some(unit(b']')) {
            self.pos += 1;
            return Ok(());
        }
        loop {
            self.value()?;
            self.skip_whitespace();
            match self.peek() {
                Some(c) if c == unit(b',') => self.pos += 1,
                Some(c) if c == unit(b']') => {
                    self.pos += 1;
                    return Ok(());
                }
                _ => return Err(Failure::At(Template::ExpectedCommaOrRBrack, self.pos)),
            }
        }
    }
}

fn line_column(src: &[u16], pos: usize) -> (usize, usize) {
    let before = &src[..pos.min(src.len())];
    let line = before.iter().filter(|c| **c == unit(b'\n')).count() + 1;
    let column = match before.iter().rposition(|c| *c == unit(b'\n')) {
        Some(index) => pos - index,
        None => pos + 1,
    };
    (line, column)
}

fn token_message(src: &[u16], pos: usize) -> String {
    let whole = String::from_utf16_lossy(src);
    if SPECIAL_STRINGS.contains(&whole.as_str()) {
        return format!("\"{whole}\" is not valid JSON");
    }
    let token = String::from_utf16_lossy(&src[pos..(pos + 1).min(src.len())]);
    let length = src.len();
    if length < MIN_LENGTH_FOR_CONTEXT {
        return format!("Unexpected token '{token}', \"{whole}\" is not valid JSON");
    }
    if pos < MAX_CONTEXT {
        let context = String::from_utf16_lossy(&src[..(pos + MAX_CONTEXT).min(length)]);
        format!("Unexpected token '{token}', \"{context}\"... is not valid JSON")
    } else if pos < length - MAX_CONTEXT {
        let context = String::from_utf16_lossy(&src[pos - MAX_CONTEXT..pos + MAX_CONTEXT]);
        format!("Unexpected token '{token}', ...\"{context}\"... is not valid JSON")
    } else {
        let context = String::from_utf16_lossy(&src[pos - MAX_CONTEXT..]);
        format!("Unexpected token '{token}', ...\"{context}\" is not valid JSON")
    }
}

fn failure_message(src: &[u16], failure: Failure) -> String {
    match failure {
        Failure::EndOfInput => "Unexpected end of JSON input".to_owned(),
        Failure::Token(pos) => token_message(src, pos),
        Failure::At(template, pos) => {
            let (line, column) = line_column(src, pos);
            let infix = if template == Template::NonWhitespaceAfterJson {
                ""
            } else {
                " in JSON"
            };
            format!(
                "{}{infix} at position {pos} (line {line} column {column})",
                template.text()
            )
        }
    }
}

pub fn json_parse_error(text: &str) -> Option<String> {
    let src: Vec<u16> = text.encode_utf16().collect();
    let mut scanner = Scanner { src: &src, pos: 0 };
    scanner
        .document()
        .err()
        .map(|failure| failure_message(&src, failure))
}

fn strict_violation(text: &str, index: usize) -> String {
    let src: Vec<u16> = text.encode_utf16().collect();
    let mut partial = src[..index].to_vec();
    partial.resize(src.len(), unit(b'#'));
    let message = json_parse_error(&String::from_utf16_lossy(&partial)).unwrap_or_default();
    let mut out = String::with_capacity(message.len());
    let mut chars = message.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '#' {
            out.push(c);
            continue;
        }
        let mut run = 1;
        while chars.peek() == Some(&'#') {
            chars.next();
            run += 1;
        }
        let end = (index + run).min(src.len());
        out.push_str(&String::from_utf16_lossy(&src[index..end]));
    }
    out
}

pub fn body_parser_json(text: &str) -> Result<serde_json::Value, String> {
    let first = text
        .encode_utf16()
        .enumerate()
        .find(|(_, unit)| !is_whitespace(*unit));
    if let Some((index, first)) = first
        && first != unit(b'{')
        && first != unit(b'[')
    {
        return Err(strict_violation(text, index));
    }
    serde_json::from_str(text)
        .map_err(|error| json_parse_error(text).unwrap_or_else(|| error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_v8_messages() {
        let cases: Vec<(String, Option<String>)> =
            match serde_json::from_str(include_str!("../tests/data/v8_json_errors.json")) {
                Ok(cases) => cases,
                Err(error) => panic!("fixture: {error}"),
            };
        for (input, expected) in cases {
            assert_eq!(json_parse_error(&input), expected, "input {input:?}");
        }
    }

    #[test]
    fn matches_body_parser_strict_mode() {
        let cases = [
            ("abc", "Unexpected token 'a', \"abc\" is not valid JSON"),
            (
                "\"abc\"",
                "Unexpected token '\"', \"\"abc\"\" is not valid JSON",
            ),
            ("1", "Unexpected token '1', \"1\" is not valid JSON"),
            ("null", "Unexpected token 'n', \"null\" is not valid JSON"),
            (" ", "Unexpected end of JSON input"),
            ("{\"email\":", "Unexpected end of JSON input"),
            ("[1,]", "Unexpected token ']', \"[1,]\" is not valid JSON"),
            (
                "{\"a\":1}x",
                "Unexpected non-whitespace character after JSON at position 7 (line 1 column 8)",
            ),
            (
                "{a:1}",
                "Expected property name or '}' in JSON at position 1 (line 1 column 2)",
            ),
            (
                "{\"a\":tru}",
                "Unexpected token '}', \"{\"a\":tru}\" is not valid JSON",
            ),
        ];
        for (input, expected) in cases {
            assert_eq!(body_parser_json(input).err().as_deref(), Some(expected));
        }
        assert!(body_parser_json("[]").is_ok());
        assert!(body_parser_json(" {\"a\": 1} ").is_ok());
    }
}
