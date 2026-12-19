#[derive(Debug, Clone, PartialEq)]
pub enum BareItem {
    Number(f64),
    String(String),
    Token(String),
    Bytes(Vec<u8>),
    Boolean(bool),
    Date(f64),
    DisplayString(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Member {
    Item(BareItem),
    InnerList(Vec<BareItem>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError;

type ParseResult<T> = Result<T, ParseError>;

struct Parser {
    input: Vec<char>,
    pos: usize,
}

pub fn parse_dictionary(input: &str) -> ParseResult<Vec<(String, Member)>> {
    let mut parser = Parser {
        input: input.chars().collect(),
        pos: 0,
    };
    parser.dictionary()
}

fn is_digit(char: Option<char>) -> bool {
    char.is_some_and(|char| char.is_ascii_digit())
}

fn is_token_char(char: char) -> bool {
    char.is_ascii_alphanumeric() || ":/!#$%&'*+-.^_`|~".contains(char)
}

fn is_key_char(char: char) -> bool {
    char.is_ascii_lowercase() || char.is_ascii_digit() || "_-.*".contains(char)
}

impl Parser {
    fn look(&self) -> Option<char> {
        self.input.get(self.pos).copied()
    }

    fn next_char(&mut self) -> Option<char> {
        let char = self.look();
        self.pos += 1;
        char
    }

    fn eof(&self) -> bool {
        self.pos >= self.input.len()
    }

    fn expect(&self, char: char) -> ParseResult<()> {
        if self.look() == Some(char) {
            Ok(())
        } else {
            Err(ParseError)
        }
    }

    fn skip_ows(&mut self) {
        while matches!(self.look(), Some(' ' | '\t')) {
            self.pos += 1;
        }
    }

    fn skip_ws(&mut self) {
        while self.look() == Some(' ') {
            self.pos += 1;
        }
    }

    fn dictionary(&mut self) -> ParseResult<Vec<(String, Member)>> {
        self.skip_ws();
        let mut dictionary: Vec<(String, Member)> = Vec::new();
        while !self.eof() {
            let key = self.key()?;
            let member = if self.look() == Some('=') {
                self.pos += 1;
                self.item_or_inner_list()?
            } else {
                self.parameters()?;
                Member::Item(BareItem::Boolean(true))
            };
            match dictionary.iter_mut().find(|(existing, _)| *existing == key) {
                Some(entry) => entry.1 = member,
                None => dictionary.push((key, member)),
            }
            self.skip_ows();
            if self.eof() {
                return Ok(dictionary);
            }
            self.expect(',')?;
            self.pos += 1;
            self.skip_ows();
            if self.eof() {
                return Err(ParseError);
            }
        }
        Ok(dictionary)
    }

    fn item_or_inner_list(&mut self) -> ParseResult<Member> {
        if self.look() == Some('(') {
            return self.inner_list();
        }
        let item = self.bare_item()?;
        self.parameters()?;
        Ok(Member::Item(item))
    }

    fn inner_list(&mut self) -> ParseResult<Member> {
        self.expect('(')?;
        self.pos += 1;
        let mut items = Vec::new();
        while !self.eof() {
            self.skip_ws();
            if self.look() == Some(')') {
                self.pos += 1;
                self.parameters()?;
                return Ok(Member::InnerList(items));
            }
            items.push(self.bare_item()?);
            self.parameters()?;
            if !matches!(self.look(), Some(' ' | ')')) {
                return Err(ParseError);
            }
        }
        Err(ParseError)
    }

    fn bare_item(&mut self) -> ParseResult<BareItem> {
        match self.look() {
            None => Err(ParseError),
            Some(char) if char == '-' || char.is_ascii_digit() => self.number(),
            Some('"') => self.string(),
            Some(char) if char.is_ascii_alphabetic() || char == '*' => Ok(self.token()),
            Some(':') => self.byte_sequence(),
            Some('?') => self.boolean(),
            Some('@') => self.date(),
            Some('%') => self.display_string(),
            Some(_) => Err(ParseError),
        }
    }

    fn parameters(&mut self) -> ParseResult<()> {
        while self.look() == Some(';') {
            self.pos += 1;
            self.skip_ws();
            self.key()?;
            if self.look() == Some('=') {
                self.pos += 1;
                self.bare_item()?;
            }
        }
        Ok(())
    }

    fn number(&mut self) -> ParseResult<BareItem> {
        let mut decimal = false;
        let mut sign = 1.0;
        let mut digits = String::new();
        if self.look() == Some('-') {
            sign = -1.0;
            self.pos += 1;
        }
        if !is_digit(self.look()) {
            return Err(ParseError);
        }
        while let Some(char) = self.next_char() {
            if char.is_ascii_digit() {
                digits.push(char);
            } else if !decimal && char == '.' {
                if digits.len() > 12 {
                    return Err(ParseError);
                }
                digits.push('.');
                decimal = true;
            } else {
                self.pos -= 1;
                break;
            }
            if !decimal && digits.len() > 15 {
                return Err(ParseError);
            }
            if decimal && digits.len() > 16 {
                return Err(ParseError);
            }
        }
        if decimal {
            if digits.ends_with('.') {
                return Err(ParseError);
            }
            if digits
                .split('.')
                .nth(1)
                .is_some_and(|fraction| fraction.len() > 3)
            {
                return Err(ParseError);
            }
        }
        let value: f64 = digits.parse().map_err(|_| ParseError)?;
        Ok(BareItem::Number(value * sign))
    }

    fn string(&mut self) -> ParseResult<BareItem> {
        let mut output = String::new();
        self.expect('"')?;
        self.pos += 1;
        while let Some(char) = self.next_char() {
            match char {
                '\\' => match self.next_char() {
                    Some(next @ ('\\' | '"')) => output.push(next),
                    _ => return Err(ParseError),
                },
                '"' => return Ok(BareItem::String(output)),
                ' '..='~' => output.push(char),
                _ => return Err(ParseError),
            }
        }
        Err(ParseError)
    }

    fn display_string(&mut self) -> ParseResult<BareItem> {
        if self.next_char() != Some('%') || self.next_char() != Some('"') {
            return Err(ParseError);
        }
        let mut bytes = Vec::new();
        while let Some(char) = self.next_char() {
            let code = u32::from(char);
            if code <= 0x1f || (0x7f..=0xff).contains(&code) {
                return Err(ParseError);
            }
            match char {
                '%' => {
                    let high = self.next_char();
                    let low = self.next_char();
                    let hex = |char: Option<char>| {
                        char.filter(|char| char.is_ascii_digit() || ('a'..='f').contains(char))
                            .and_then(|char| char.to_digit(16))
                    };
                    match (hex(high), hex(low)) {
                        (Some(high), Some(low)) => {
                            bytes.push(u8::try_from(high * 16 + low).map_err(|_| ParseError)?);
                        }
                        _ => return Err(ParseError),
                    }
                }
                '"' => {
                    return String::from_utf8(bytes)
                        .map(BareItem::DisplayString)
                        .map_err(|_| ParseError);
                }
                _ => bytes.push(u8::try_from(code).map_err(|_| ParseError)?),
            }
        }
        Err(ParseError)
    }

    fn token(&mut self) -> BareItem {
        let mut output = String::new();
        while let Some(char) = self.look().filter(|char| is_token_char(*char)) {
            output.push(char);
            self.pos += 1;
        }
        BareItem::Token(output)
    }

    fn byte_sequence(&mut self) -> ParseResult<BareItem> {
        self.expect(':')?;
        self.pos += 1;
        let end = self.input[self.pos..]
            .iter()
            .position(|char| *char == ':')
            .ok_or(ParseError)?;
        let content: String = self.input[self.pos..self.pos + end].iter().collect();
        self.pos += end + 1;
        if !content
            .chars()
            .all(|char| char.is_ascii_alphanumeric() || "+/=".contains(char))
        {
            return Err(ParseError);
        }
        forgiving_base64(&content).map(BareItem::Bytes)
    }

    fn boolean(&mut self) -> ParseResult<BareItem> {
        self.expect('?')?;
        self.pos += 1;
        match self.next_char() {
            Some('1') => Ok(BareItem::Boolean(true)),
            Some('0') => Ok(BareItem::Boolean(false)),
            _ => Err(ParseError),
        }
    }

    fn date(&mut self) -> ParseResult<BareItem> {
        self.expect('@')?;
        self.pos += 1;
        let mut sign = 1.0;
        let mut digits = String::new();
        if self.look() == Some('-') {
            sign = -1.0;
            self.pos += 1;
        }
        if !is_digit(self.look()) {
            return Err(ParseError);
        }
        while let Some(char) = self.next_char() {
            if char.is_ascii_digit() {
                digits.push(char);
            } else {
                return Err(ParseError);
            }
        }
        if digits.len() > 15 {
            return Err(ParseError);
        }
        let seconds: f64 = digits.parse().map_err(|_| ParseError)?;
        Ok(BareItem::Date(seconds * sign * 1000.0))
    }

    fn key(&mut self) -> ParseResult<String> {
        if !self
            .look()
            .is_some_and(|char| char.is_ascii_lowercase() || char == '*')
        {
            return Err(ParseError);
        }
        let mut output = String::new();
        while let Some(char) = self.look().filter(|char| is_key_char(*char)) {
            output.push(char);
            self.pos += 1;
        }
        Ok(output)
    }
}

fn base64_value(char: char) -> Option<u32> {
    match char {
        'A'..='Z' => Some(u32::from(char) - u32::from('A')),
        'a'..='z' => Some(u32::from(char) - u32::from('a') + 26),
        '0'..='9' => Some(u32::from(char) - u32::from('0') + 52),
        '+' => Some(62),
        '/' => Some(63),
        _ => None,
    }
}

pub fn forgiving_base64(input: &str) -> ParseResult<Vec<u8>> {
    let mut data: Vec<char> = input.chars().collect();
    if data.len().is_multiple_of(4) {
        if data.ends_with(&['=', '=']) {
            data.truncate(data.len() - 2);
        } else if data.ends_with(&['=']) {
            data.truncate(data.len() - 1);
        }
    }
    if data.len() % 4 == 1 {
        return Err(ParseError);
    }
    let mut output = Vec::with_capacity(data.len() * 3 / 4);
    let mut buffer: u32 = 0;
    let mut bits = 0;
    for char in data {
        let value = base64_value(char).ok_or(ParseError)?;
        buffer = (buffer << 6) | value;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            output.push(u8::try_from((buffer >> bits) & 0xff).map_err(|_| ParseError)?);
        }
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(input: &str) -> Option<Member> {
        parse_dictionary(input)
            .ok()
            .and_then(|dictionary| dictionary.into_iter().next().map(|(_, member)| member))
    }

    #[test]
    fn parses_asset_data() {
        let parsed = parse_dictionary(
            r#"original-file-name="photo.jpg", file-created-at="2024-01-01T00:00:00Z", is-favorite, visibility=archive"#,
        );
        assert_eq!(
            parsed,
            Ok(vec![
                (
                    "original-file-name".to_owned(),
                    Member::Item(BareItem::String("photo.jpg".to_owned()))
                ),
                (
                    "file-created-at".to_owned(),
                    Member::Item(BareItem::String("2024-01-01T00:00:00Z".to_owned()))
                ),
                (
                    "is-favorite".to_owned(),
                    Member::Item(BareItem::Boolean(true))
                ),
                (
                    "visibility".to_owned(),
                    Member::Item(BareItem::Token("archive".to_owned()))
                ),
            ])
        );
    }

    #[test]
    fn parses_display_strings() {
        assert_eq!(
            item(r#"a=%"%c3%a9t%c3%a9.jpg""#),
            Some(Member::Item(BareItem::DisplayString("été.jpg".to_owned())))
        );
        assert_eq!(item(r#"a=%"%C3%A9""#), None);
        assert_eq!(item(r#"a=%"%ff""#), None);
    }

    #[test]
    fn parses_byte_sequences() {
        assert_eq!(
            item("sha=:qUqP5cyxm6YcTAhz05Hph5gvu9M=:"),
            Some(Member::Item(BareItem::Bytes(vec![
                0xa9, 0x4a, 0x8f, 0xe5, 0xcc, 0xb1, 0x9b, 0xa6, 0x1c, 0x4c, 0x08, 0x73, 0xd3, 0x91,
                0xe9, 0x87, 0x98, 0x2f, 0xbb, 0xd3
            ])))
        );
        assert_eq!(
            item("sha=:YQ:"),
            Some(Member::Item(BareItem::Bytes(vec![b'a'])))
        );
        assert_eq!(item("sha=:Y:"), None);
        assert_eq!(item("sha=:Y=Q=:"), None);
    }

    #[test]
    fn rejects_malformed_dictionaries() {
        assert!(parse_dictionary(r#"a="x","#).is_err());
        assert!(parse_dictionary("A=1").is_err());
        assert!(parse_dictionary("a=1 b=2").is_err());
        assert!(parse_dictionary("a=1.2345").is_err());
        assert!(parse_dictionary("a=1234567890123456").is_err());
        assert!(parse_dictionary(r#"a="é""#).is_err());
        assert!(parse_dictionary("a=@1, b=2").is_err());
        assert_eq!(parse_dictionary(""), Ok(Vec::new()));
    }

    #[test]
    fn keeps_first_position_of_duplicate_keys() {
        assert_eq!(
            parse_dictionary("a=1, b=2, a=3"),
            Ok(vec![
                ("a".to_owned(), Member::Item(BareItem::Number(3.0))),
                ("b".to_owned(), Member::Item(BareItem::Number(2.0))),
            ])
        );
    }

    #[test]
    fn parses_numbers_params_and_inner_lists() {
        assert_eq!(
            item("a=-12.5;x=1"),
            Some(Member::Item(BareItem::Number(-12.5)))
        );
        assert_eq!(
            item("a=(1 2);p"),
            Some(Member::InnerList(vec![
                BareItem::Number(1.0),
                BareItem::Number(2.0)
            ]))
        );
        assert_eq!(item("a=@5"), Some(Member::Item(BareItem::Date(5000.0))));
    }
}
