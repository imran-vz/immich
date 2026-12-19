use std::fmt::Display;
use std::sync::LazyLock;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use bytes::{Bytes, BytesMut};
use futures::{Stream, StreamExt};
use memchr::memmem::Finder;
use regex::Regex;

const MAX_HEADER_PAIRS: usize = 2000;
const MAX_HEADER_SIZE: usize = 16 * 1024;
pub const FIELD_SIZE_LIMIT: usize = 1024 * 1024 + 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MultipartError {
    MalformedHeader,
    UnexpectedEnd,
    Read(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Part {
    Field {
        name: Option<String>,
        value: String,
        truncated: bool,
    },
    File {
        name: Option<String>,
        filename: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContentTypeCheck {
    FormData { boundary: String },
    NoBoundary,
    Unsupported,
    Malformed,
}

pub fn latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|&byte| char::from(byte)).collect()
}

pub fn latin1_bytes(text: &str) -> Vec<u8> {
    text.encode_utf16()
        .map(|unit| unit.to_le_bytes()[0])
        .collect()
}

const fn ranges(spans: &[(u8, u8)]) -> [bool; 256] {
    let mut table = [false; 256];
    let mut index = 0;
    while index < spans.len() {
        let (start, end) = spans[index];
        let mut code = start as usize;
        while code <= end as usize {
            table[code] = true;
            code += 1;
        }
        index += 1;
    }
    table
}

static TOKEN: [bool; 256] = ranges(&[
    (33, 33),
    (35, 39),
    (42, 43),
    (45, 46),
    (48, 57),
    (65, 90),
    (94, 122),
    (124, 124),
    (126, 126),
]);
static QDTEXT: [bool; 256] = ranges(&[(9, 9), (32, 33), (35, 91), (93, 126), (128, 255)]);
static CHARSET: [bool; 256] = ranges(&[
    (33, 33),
    (35, 38),
    (43, 43),
    (45, 45),
    (48, 57),
    (65, 90),
    (94, 123),
    (125, 126),
]);
static EXTENDED_VALUE: [bool; 256] = ranges(&[
    (33, 33),
    (35, 36),
    (38, 38),
    (43, 43),
    (45, 46),
    (48, 57),
    (65, 90),
    (94, 122),
    (124, 124),
    (126, 126),
]);
static FIELD_VCHAR: [bool; 256] = ranges(&[(9, 9), (32, 126), (128, 255)]);

fn is(table: &[bool; 256], code: u8) -> bool {
    table[usize::from(code)]
}

fn hex_value(code: u8) -> Option<u8> {
    match code {
        b'0'..=b'9' => Some(code - b'0'),
        b'a'..=b'f' => Some(code - b'a' + 10),
        b'A'..=b'F' => Some(code - b'A' + 10),
        _ => None,
    }
}

fn skip_whitespace(input: &[u8], mut index: usize) -> usize {
    while index < input.len() && (input[index] == b' ' || input[index] == b'\t') {
        index += 1;
    }
    index
}

fn quoted(input: &[u8], mut index: usize) -> Option<(Vec<u8>, usize)> {
    let mut value = Vec::new();
    let mut escaping = false;
    while index < input.len() {
        let code = input[index];
        if code == b'\\' && !escaping {
            escaping = true;
            index += 1;
            continue;
        }
        if code == b'"' && !escaping {
            return Some((value, index + 1));
        }
        if escaping {
            escaping = false;
            if code == b'\\' || code == b'"' {
                value.push(code);
                index += 1;
                continue;
            }
            value.push(b'\\');
        }
        if !is(&QDTEXT, code) {
            return None;
        }
        value.push(code);
        index += 1;
    }
    None
}

fn token(input: &[u8], mut index: usize) -> Option<(Vec<u8>, usize)> {
    let start = index;
    while index < input.len() && is(&TOKEN, input[index]) {
        index += 1;
    }
    if index == start {
        return None;
    }
    Some((input[start..index].to_vec(), index))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentType {
    pub kind: String,
    pub subtype: String,
    pub params: Vec<(String, String)>,
}

impl ContentType {
    pub fn param(&self, name: &str) -> Option<&str> {
        self.params
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }
}

pub fn parse_content_type(input: &[u8]) -> Option<ContentType> {
    if input.is_empty() {
        return None;
    }
    let mut index = 0;
    while index < input.len() && is(&TOKEN, input[index]) {
        index += 1;
    }
    if index == input.len() || input[index] != b'/' || index == 0 {
        return None;
    }
    let kind = latin1(&input[..index]).to_lowercase();
    index += 1;
    let subtype_start = index;
    while index < input.len() && is(&TOKEN, input[index]) {
        index += 1;
    }
    if index == subtype_start {
        return None;
    }
    let subtype = latin1(&input[subtype_start..index]).to_lowercase();
    let mut params: Vec<(String, String)> = Vec::new();
    while index < input.len() {
        index = skip_whitespace(input, index);
        if index == input.len() {
            break;
        }
        if input[index] != b';' {
            return None;
        }
        index = skip_whitespace(input, index + 1);
        if index == input.len() {
            return None;
        }
        let name_start = index;
        while index < input.len() && is(&TOKEN, input[index]) {
            index += 1;
        }
        if index == input.len() || input[index] != b'=' {
            return None;
        }
        let name = latin1(&input[name_start..index]).to_lowercase();
        index += 1;
        if index == input.len() {
            return None;
        }
        let (value, next) = if input[index] == b'"' {
            quoted(input, index + 1)?
        } else {
            token(input, index)?
        };
        index = next;
        if !params.iter().any(|(key, _)| *key == name) {
            params.push((name, latin1(&value)));
        }
    }
    Some(ContentType {
        kind,
        subtype,
        params,
    })
}

fn decode_charset(bytes: &[u8], charset: &str) -> String {
    match charset.to_lowercase().as_str() {
        "latin1" | "ascii" | "us-ascii" | "iso-8859-1" | "iso8859-1" | "iso88591"
        | "iso_8859-1" | "windows-1252" | "iso_8859-1:1987" | "cp1252" | "x-cp1252" => {
            latin1(bytes)
        }
        "utf16le" | "utf-16le" | "ucs2" | "ucs-2" => {
            let units: Vec<u16> = bytes
                .as_chunks::<2>()
                .0
                .iter()
                .map(|pair| u16::from_le_bytes(*pair))
                .collect();
            String::from_utf16_lossy(&units)
        }
        "base64" => STANDARD.encode(bytes),
        _ => String::from_utf8_lossy(bytes).into_owned(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Disposition {
    pub kind: String,
    pub params: Vec<(String, String)>,
}

impl Disposition {
    pub fn param(&self, name: &str) -> Option<&str> {
        self.params
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }
}

fn extended_value(input: &[u8], mut index: usize) -> Option<(String, usize)> {
    let charset_start = index;
    while index < input.len() && is(&CHARSET, input[index]) {
        index += 1;
    }
    if index == input.len() || input[index] != b'\'' {
        return None;
    }
    let charset = latin1(&input[charset_start..index]);
    index += 1;
    while index < input.len() && input[index] != b'\'' {
        index += 1;
    }
    if index == input.len() {
        return None;
    }
    index += 1;
    if index == input.len() {
        return None;
    }
    let mut bytes = Vec::new();
    let mut high = false;
    while index < input.len() {
        let code = input[index];
        if is(&EXTENDED_VALUE, code) {
            bytes.push(code);
            index += 1;
            continue;
        }
        if code != b'%' {
            break;
        }
        let upper = input.get(index + 1).copied().and_then(hex_value);
        let lower = input.get(index + 2).copied().and_then(hex_value);
        match (upper, lower) {
            (Some(upper), Some(lower)) if index + 2 < input.len() => {
                let byte = (upper << 4) + lower;
                high |= byte >= 128;
                bytes.push(byte);
                index += 3;
            }
            _ => return None,
        }
    }
    let lower = charset.to_lowercase();
    let value = if matches!(lower.as_str(), "utf-8" | "utf8") && !high {
        latin1(&bytes)
    } else {
        decode_charset(&bytes, &charset)
    };
    Some((value, index))
}

pub fn parse_disposition(input: &[u8]) -> Option<Disposition> {
    if input.is_empty() {
        return None;
    }
    let mut index = 0;
    while index < input.len() && is(&TOKEN, input[index]) {
        index += 1;
    }
    let kind = latin1(&input[..index]).to_lowercase();
    let mut params: Vec<(String, String)> = Vec::new();
    while index < input.len() {
        index = skip_whitespace(input, index);
        if index == input.len() {
            break;
        }
        if input[index] != b';' {
            return None;
        }
        index = skip_whitespace(input, index + 1);
        if index == input.len() {
            return None;
        }
        let name_start = index;
        while index < input.len() && is(&TOKEN, input[index]) {
            index += 1;
        }
        if index == input.len() || input[index] != b'=' {
            return None;
        }
        let name = latin1(&input[name_start..index]);
        let (value, next) = if name.ends_with('*') {
            extended_value(input, index + 1)?
        } else {
            index += 1;
            if index == input.len() {
                return None;
            }
            let (value, next) = if input[index] == b'"' {
                quoted(input, index + 1)?
            } else {
                token(input, index)?
            };
            (latin1(&value), next)
        };
        index = next;
        let name = name.to_lowercase();
        if !params.iter().any(|(key, _)| *key == name) {
            params.push((name, value));
        }
    }
    Some(Disposition { kind, params })
}

fn basename(path: &str) -> String {
    let tail = match path.rfind(['/', '\\']) {
        Some(index) => &path[index + 1..],
        None => path,
    };
    if tail == ".." || tail == "." {
        String::new()
    } else {
        tail.to_owned()
    }
}

static MEDIA_TYPE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(
        r"^ *([A-Za-z0-9][A-Za-z0-9!#$&^_-]{0,126})/([A-Za-z0-9][A-Za-z0-9!#$&^_.+-]{0,126}) *$",
    )
    .ok()
});
static MEDIA_PARAM: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(
        "^; *([!#$%&'*+.0-9A-Z^_`a-z|~-]+) *= *(\"(?:[ !\\x{23}-\\x{5b}\\x{5d}-\\x{7e}\\x{80}-\\x{ff}]|\\\\[\\x{20}-\\x{7e}])*\"|[!#$%&'*+.0-9A-Z^_`a-z|~-]+) *",
    )
    .ok()
});
static SUBTYPE_NAME: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z0-9][A-Za-z0-9!#$&^_.-]{0,126}$").ok());
static TYPE_NAME: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z0-9][A-Za-z0-9!#$&^_-]{0,126}$").ok());

fn matches(regex: &LazyLock<Option<Regex>>, text: &str) -> bool {
    regex.as_ref().is_some_and(|regex| regex.is_match(text))
}

pub fn media_type_is_multipart(value: &str) -> bool {
    if value.is_empty() {
        return false;
    }
    let (kind, rest) = match value.find(';') {
        Some(index) => (&value[..index], &value[index..]),
        None => (value, ""),
    };
    let lowered = kind.to_lowercase();
    let Some(captures) = MEDIA_TYPE
        .as_ref()
        .and_then(|regex| regex.captures(&lowered))
    else {
        return false;
    };
    let (Some(kind), Some(full_subtype)) = (
        captures.get(1).map(|m| m.as_str().to_owned()),
        captures.get(2).map(|m| m.as_str().to_owned()),
    ) else {
        return false;
    };
    let mut remaining = rest;
    while !remaining.is_empty() {
        let Some(found) = MEDIA_PARAM.as_ref().and_then(|regex| regex.find(remaining)) else {
            return false;
        };
        if found.end() == 0 {
            return false;
        }
        remaining = &remaining[found.end()..];
    }
    let (subtype, suffix) = match full_subtype.rfind('+') {
        Some(index) => (&full_subtype[..index], Some(&full_subtype[index + 1..])),
        None => (full_subtype.as_str(), None),
    };
    if !matches(&TYPE_NAME, &kind) || !matches(&SUBTYPE_NAME, subtype) {
        return false;
    }
    if suffix.is_some_and(|suffix| !matches(&TYPE_NAME, suffix)) {
        return false;
    }
    kind == "multipart"
}

pub fn check_content_type(value: &[u8]) -> ContentTypeCheck {
    let Some(parsed) = parse_content_type(value) else {
        return ContentTypeCheck::Malformed;
    };
    if parsed.kind != "multipart" || parsed.subtype != "form-data" {
        return ContentTypeCheck::Unsupported;
    }
    match parsed.param("boundary") {
        Some(boundary) => ContentTypeCheck::FormData {
            boundary: boundary.to_owned(),
        },
        None => ContentTypeCheck::NoBoundary,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HeaderState {
    Name,
    PreWhitespace,
    Value,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Pushed {
    Done(usize),
    More,
    Malformed,
}

#[derive(Debug, Clone)]
struct HeaderParser {
    headers: Vec<(String, Vec<u8>)>,
    pairs: usize,
    bytes: usize,
    state: HeaderState,
    name: Vec<u8>,
    value: Vec<u8>,
    crlf: u8,
}

impl HeaderParser {
    fn new() -> Self {
        Self {
            headers: Vec::new(),
            pairs: 0,
            bytes: 0,
            state: HeaderState::Name,
            name: Vec::new(),
            value: Vec::new(),
            crlf: 0,
        }
    }

    fn store(&mut self) {
        self.pairs += 1;
        if self.pairs < MAX_HEADER_PAIRS {
            let name = latin1(&self.name).to_lowercase();
            self.headers.push((name, std::mem::take(&mut self.value)));
        }
    }

    fn first(&self, name: &str) -> Option<&[u8]> {
        self.headers
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_slice())
    }

    fn push(&mut self, data: &[u8]) -> Pushed {
        let mut pos = 0;
        while pos < data.len() {
            if self.bytes == MAX_HEADER_SIZE {
                return Pushed::Malformed;
            }
            self.bytes += 1;
            let code = data[pos];
            match self.state {
                HeaderState::Name => {
                    if is(&TOKEN, code) {
                        self.name.push(code);
                        pos += 1;
                    } else if code == b':' && !self.name.is_empty() {
                        self.state = HeaderState::PreWhitespace;
                        pos += 1;
                    } else {
                        return Pushed::Malformed;
                    }
                }
                HeaderState::PreWhitespace => {
                    if code == b' ' || code == b'\t' {
                        pos += 1;
                    } else {
                        self.state = HeaderState::Value;
                        self.crlf = 0;
                    }
                }
                HeaderState::Value => match self.crlf {
                    0 => {
                        if is(&FIELD_VCHAR, code) {
                            self.value.push(code);
                        } else if code == b'\r' {
                            self.crlf = 1;
                        } else {
                            return Pushed::Malformed;
                        }
                        pos += 1;
                    }
                    1 => {
                        if code != b'\n' {
                            return Pushed::Malformed;
                        }
                        self.crlf = 2;
                        pos += 1;
                    }
                    2 => {
                        if code == b' ' || code == b'\t' {
                            self.crlf = 0;
                        } else {
                            self.store();
                            if code == b'\r' {
                                self.crlf = 3;
                                pos += 1;
                            } else {
                                self.crlf = 0;
                                self.state = HeaderState::Name;
                                self.name.clear();
                                self.value.clear();
                            }
                        }
                    }
                    _ => {
                        if code != b'\n' {
                            return Pushed::Malformed;
                        }
                        return Pushed::Done(pos + 1);
                    }
                },
            }
        }
        Pushed::More
    }
}

#[derive(Debug)]
enum Body {
    Skip,
    File,
    Field {
        name: Option<String>,
        charset: String,
        data: Vec<u8>,
        truncated: bool,
    },
}

#[derive(Debug)]
enum State {
    Searching,
    PostBoundary,
    Headers(Box<HeaderParser>),
    Body(Body),
    Complete,
}

pub struct Multipart<S> {
    stream: S,
    buffer: BytesMut,
    finder: Finder<'static>,
    needle_len: usize,
    state: State,
    eof: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Complete,
    Skip,
    Field,
    PostBoundary,
    Headers,
}

enum Taken {
    Data(Bytes, bool),
    NeedMore,
}

impl<S, E> Multipart<S>
where
    S: Stream<Item = Result<Bytes, E>> + Unpin,
    E: Display,
{
    pub fn new(stream: S, boundary: &str) -> Self {
        let mut needle = b"\r\n--".to_vec();
        needle.extend(latin1_bytes(boundary));
        let needle_len = needle.len();
        let mut buffer = BytesMut::with_capacity(64 * 1024);
        buffer.extend_from_slice(b"\r\n");
        Self {
            stream,
            buffer,
            finder: Finder::new(&needle).into_owned(),
            needle_len,
            state: State::Searching,
            eof: false,
        }
    }

    async fn fill(&mut self) -> Result<(), MultipartError> {
        match self.stream.next().await {
            Some(Ok(chunk)) => {
                self.buffer.extend_from_slice(&chunk);
                Ok(())
            }
            Some(Err(error)) => Err(MultipartError::Read(error.to_string())),
            None => {
                self.eof = true;
                Ok(())
            }
        }
    }

    fn take(&mut self) -> Taken {
        if let Some(position) = self.finder.find(&self.buffer) {
            let data = self.buffer.split_to(position).freeze();
            let _ = self.buffer.split_to(self.needle_len);
            return Taken::Data(data, true);
        }
        let safe = self.buffer.len().saturating_sub(self.needle_len - 1);
        if safe == 0 {
            return Taken::NeedMore;
        }
        Taken::Data(self.buffer.split_to(safe).freeze(), false)
    }

    pub async fn drain(&mut self) {
        while !self.eof {
            self.buffer.clear();
            if self.fill().await.is_err() {
                return;
            }
        }
        self.buffer.clear();
    }

    pub async fn next_chunk(&mut self) -> Result<Option<Bytes>, MultipartError> {
        loop {
            if !matches!(self.state, State::Body(Body::File)) {
                return Ok(None);
            }
            match self.take() {
                Taken::Data(data, matched) => {
                    if matched {
                        self.state = State::PostBoundary;
                    }
                    if !data.is_empty() {
                        return Ok(Some(data));
                    }
                }
                Taken::NeedMore if self.eof => return Err(MultipartError::UnexpectedEnd),
                Taken::NeedMore => self.fill().await?,
            }
        }
    }

    fn mode(&self) -> Mode {
        match &self.state {
            State::Complete => Mode::Complete,
            State::Searching | State::Body(Body::Skip | Body::File) => Mode::Skip,
            State::Body(Body::Field { .. }) => Mode::Field,
            State::PostBoundary => Mode::PostBoundary,
            State::Headers(_) => Mode::Headers,
        }
    }

    fn push_field(&mut self, chunk: &[u8]) {
        if let State::Body(Body::Field {
            data, truncated, ..
        }) = &mut self.state
            && !*truncated
        {
            let take = chunk.len().min(FIELD_SIZE_LIMIT - data.len());
            data.extend_from_slice(&chunk[..take]);
            if data.len() == FIELD_SIZE_LIMIT {
                *truncated = true;
            }
        }
    }

    fn finish_field(&mut self) -> Option<Part> {
        match std::mem::replace(&mut self.state, State::PostBoundary) {
            State::Body(Body::Field {
                name,
                charset,
                data,
                truncated,
            }) => {
                let value = if data.is_empty() {
                    String::new()
                } else {
                    decode_charset(&data, &charset)
                };
                Some(Part::Field {
                    name,
                    value,
                    truncated,
                })
            }
            _ => None,
        }
    }

    async fn post_boundary(&mut self) -> Result<(), MultipartError> {
        if self.buffer.len() < 2 && matches!(self.buffer.first(), None | Some(b'-' | b'\r')) {
            if self.eof {
                return Err(MultipartError::UnexpectedEnd);
            }
            return self.fill().await;
        }
        match (self.buffer.first(), self.buffer.get(1)) {
            (Some(b'-'), Some(b'-')) => self.state = State::Complete,
            (Some(b'\r'), Some(b'\n')) => {
                let _ = self.buffer.split_to(2);
                self.state = State::Headers(Box::new(HeaderParser::new()));
            }
            _ => self.state = State::Searching,
        }
        Ok(())
    }

    async fn headers(&mut self) -> Result<Option<Part>, MultipartError> {
        let found = self.finder.find(&self.buffer);
        let available = match found {
            Some(position) => position,
            None => self.buffer.len().saturating_sub(self.needle_len - 1),
        };
        let State::Headers(parser) = &mut self.state else {
            return Ok(None);
        };
        match parser.push(&self.buffer[..available]) {
            Pushed::Malformed => Err(MultipartError::MalformedHeader),
            Pushed::Done(consumed) => {
                let parser = std::mem::replace(parser, Box::new(HeaderParser::new()));
                let _ = self.buffer.split_to(consumed);
                Ok(self.begin(&parser))
            }
            Pushed::More => {
                let _ = self.buffer.split_to(available);
                if found.is_some() {
                    return Err(MultipartError::MalformedHeader);
                }
                if self.eof {
                    return Err(MultipartError::UnexpectedEnd);
                }
                self.fill().await?;
                Ok(None)
            }
        }
    }

    pub async fn next_part(&mut self) -> Result<Option<Part>, MultipartError> {
        loop {
            match self.mode() {
                Mode::Complete => {
                    self.buffer.clear();
                    while !self.eof {
                        self.fill().await?;
                        self.buffer.clear();
                    }
                    return Ok(None);
                }
                Mode::Skip => match self.take() {
                    Taken::Data(_, true) => self.state = State::PostBoundary,
                    Taken::Data(_, false) => {}
                    Taken::NeedMore if self.eof => return Err(MultipartError::UnexpectedEnd),
                    Taken::NeedMore => self.fill().await?,
                },
                Mode::Field => match self.take() {
                    Taken::Data(chunk, matched) => {
                        self.push_field(&chunk);
                        if matched && let Some(part) = self.finish_field() {
                            return Ok(Some(part));
                        }
                    }
                    Taken::NeedMore if self.eof => return Err(MultipartError::UnexpectedEnd),
                    Taken::NeedMore => self.fill().await?,
                },
                Mode::PostBoundary => self.post_boundary().await?,
                Mode::Headers => {
                    if let Some(part) = self.headers().await? {
                        return Ok(Some(part));
                    }
                }
            }
        }
    }

    fn begin(&mut self, parser: &HeaderParser) -> Option<Part> {
        let disposition = parser
            .first("content-disposition")
            .and_then(parse_disposition)
            .filter(|disposition| disposition.kind == "form-data");
        let Some(disposition) = disposition else {
            self.state = State::Body(Body::Skip);
            return None;
        };
        let name = disposition
            .param("name")
            .filter(|name| !name.is_empty())
            .map(str::to_owned);
        let filename = disposition
            .param("filename*")
            .filter(|value| !value.is_empty())
            .or_else(|| {
                disposition
                    .param("filename")
                    .filter(|value| !value.is_empty())
            })
            .map(basename);
        let mut part_type = "text/plain".to_owned();
        let mut charset = "utf8".to_owned();
        if let Some(content_type) = parser.first("content-type").and_then(parse_content_type) {
            part_type = format!("{}/{}", content_type.kind, content_type.subtype);
            if let Some(value) = content_type.param("charset") {
                charset = value.to_lowercase();
            }
        }
        if part_type == "application/octet-stream" || filename.is_some() {
            self.state = State::Body(Body::File);
            return Some(Part::File { name, filename });
        }
        self.state = State::Body(Body::Field {
            name,
            charset,
            data: Vec::new(),
            truncated: false,
        });
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stream(chunks: Vec<&'static [u8]>) -> impl Stream<Item = Result<Bytes, String>> + Unpin {
        futures::stream::iter(
            chunks
                .into_iter()
                .map(|chunk| Ok::<_, String>(Bytes::from_static(chunk)))
                .collect::<Vec<_>>(),
        )
    }

    async fn collect(
        chunks: Vec<&'static [u8]>,
        boundary: &str,
    ) -> Result<Vec<(Part, Vec<u8>)>, MultipartError> {
        let mut parser = Multipart::new(stream(chunks), boundary);
        let mut parts = Vec::new();
        while let Some(part) = parser.next_part().await? {
            let mut data = Vec::new();
            if matches!(part, Part::File { .. }) {
                while let Some(chunk) = parser.next_chunk().await? {
                    data.extend_from_slice(&chunk);
                }
            }
            parts.push((part, data));
        }
        Ok(parts)
    }

    fn field(name: &str, value: &str) -> Part {
        Part::Field {
            name: Some(name.to_owned()),
            value: value.to_owned(),
            truncated: false,
        }
    }

    #[tokio::test]
    async fn parses_fields_and_files_across_chunks() {
        let parts = collect(
            vec![
                b"preamble\r\n--xx\r\nContent-Disposition: form-data; name=\"a\"\r\n\r\n1",
                b"23\r\n--x",
                b"x\r\ncontent-disposition: form-data; name=assetData; filename=\"dir/f\\\"o.jpg\"\r\nContent-Type: image/jpeg\r\n\r\nAB\r\n-",
                b"-xCD\r\n--xx--\r\nepilogue",
            ],
            "xx",
        )
        .await;
        assert_eq!(
            parts,
            Ok(vec![
                (field("a", "123"), Vec::new()),
                (
                    Part::File {
                        name: Some("assetData".to_owned()),
                        filename: Some("f\"o.jpg".to_owned()),
                    },
                    b"AB\r\n--xCD".to_vec()
                ),
            ])
        );
    }

    #[tokio::test]
    async fn reports_busboy_errors() {
        assert_eq!(
            collect(
                vec![b"--b\r\nContent-Disposition: form-data; name=\"a\"\r\n\r\nabc"],
                "b"
            )
            .await,
            Err(MultipartError::UnexpectedEnd)
        );
        assert_eq!(
            collect(vec![b"--b\r\nbad header\r\n\r\nabc\r\n--b--"], "b").await,
            Err(MultipartError::MalformedHeader)
        );
        assert_eq!(collect(vec![b"--b--"], "b").await, Ok(Vec::new()));
    }

    #[tokio::test]
    async fn skips_parts_without_disposition_and_decodes_extended_filenames() {
        let parts = collect(
            vec![
                b"--b\r\nX-Other: 1\r\n\r\nignored\r\n--b\r\nContent-Disposition: form-data; name=\"f\"; filename*=utf-8''%E4%BD%A0.jpg; filename=\"x.jpg\"\r\n\r\nZ\r\n--b--",
            ],
            "b",
        )
        .await;
        assert_eq!(
            parts,
            Ok(vec![(
                Part::File {
                    name: Some("f".to_owned()),
                    filename: Some("\u{4f60}.jpg".to_owned()),
                },
                b"Z".to_vec()
            )])
        );
    }

    #[tokio::test]
    async fn truncates_long_fields() {
        let long: &'static [u8] = Box::leak(vec![b'a'; FIELD_SIZE_LIMIT + 5].into_boxed_slice());
        let parts = collect(
            vec![
                b"--b\r\nContent-Disposition: form-data; name=\"a\"\r\n\r\n",
                long,
                b"\r\n--b--",
            ],
            "b",
        )
        .await;
        let truncated = matches!(
            parts.as_deref(),
            Ok([(Part::Field { truncated: true, value, .. }, _)]) if value.len() == FIELD_SIZE_LIMIT
        );
        assert!(truncated);
    }

    #[test]
    fn content_types() {
        assert_eq!(
            check_content_type(b"multipart/form-data; boundary=\"a b\""),
            ContentTypeCheck::FormData {
                boundary: "a b".to_owned()
            }
        );
        assert_eq!(
            check_content_type(b"multipart/form-data"),
            ContentTypeCheck::NoBoundary
        );
        assert_eq!(
            check_content_type(b"multipart/mixed; boundary=x"),
            ContentTypeCheck::Unsupported
        );
        assert!(media_type_is_multipart("Multipart/Form-Data; boundary=x"));
        assert!(!media_type_is_multipart("multipart/form-data;"));
        assert!(!media_type_is_multipart("application/json"));
        assert_eq!(basename("a\\b/c.jpg"), "c.jpg");
        assert_eq!(basename("a/.."), "");
        assert_eq!(latin1_bytes(&latin1(&[0xc3, 0xa9])), vec![0xc3, 0xa9]);
    }
}
