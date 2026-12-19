use std::collections::VecDeque;
use std::fmt::Display;
use std::io::{IsTerminal, Read, Write};

const WIDTH: usize = 80;
const TAB_SIZE: usize = 8;
const READ_CHUNK: usize = 4096;

#[derive(Debug, thiserror::Error)]
pub enum PromptError {
    #[error("Error [ERR_USE_AFTER_CLOSE]: readline was closed")]
    Closed,
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Join(#[from] tokio::task::JoinError),
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Key {
    Char(char),
    Submit,
    Backspace,
    Delete,
    Left,
    Right,
    Home,
    End,
    KillToEnd,
    KillToStart,
    Interrupt,
    EndOfTransmission,
    Other,
}

#[derive(Debug, Default)]
pub struct Input {
    pending: VecDeque<char>,
    undecoded: Vec<u8>,
    eof: bool,
    after_return: bool,
}

impl Input {
    async fn fill(&mut self) -> Result<(), PromptError> {
        let (bytes, read) = tokio::task::spawn_blocking(|| {
            let mut buffer = vec![0u8; READ_CHUNK];
            let read = std::io::stdin().lock().read(&mut buffer);
            (buffer, read)
        })
        .await?;
        let read = read?;
        if read == 0 {
            self.eof = true;
            let rest = std::mem::take(&mut self.undecoded);
            self.pending.extend(String::from_utf8_lossy(&rest).chars());
            return Ok(());
        }
        self.undecoded.extend_from_slice(&bytes[..read]);
        let valid = match std::str::from_utf8(&self.undecoded) {
            Ok(text) => text.len(),
            Err(error) if error.error_len().is_none() => error.valid_up_to(),
            Err(_) => self.undecoded.len(),
        };
        let decoded: Vec<u8> = self.undecoded.drain(..valid).collect();
        self.pending
            .extend(String::from_utf8_lossy(&decoded).chars());
        Ok(())
    }

    async fn next_char(&mut self) -> Result<Option<char>, PromptError> {
        loop {
            if let Some(c) = self.pending.pop_front() {
                return Ok(Some(c));
            }
            if self.eof {
                return Ok(None);
            }
            self.fill().await?;
        }
    }

    async fn next_key(&mut self) -> Result<Option<Key>, PromptError> {
        loop {
            let Some(c) = self.next_char().await? else {
                return Ok(None);
            };
            let after_return = std::mem::replace(&mut self.after_return, false);
            let key = match c {
                '\r' => {
                    self.after_return = true;
                    Key::Submit
                }
                '\n' if after_return => continue,
                '\n' => Key::Submit,
                '\u{7f}' | '\u{8}' => Key::Backspace,
                '\u{1}' => Key::Home,
                '\u{2}' => Key::Left,
                '\u{3}' => Key::Interrupt,
                '\u{4}' => Key::EndOfTransmission,
                '\u{5}' => Key::End,
                '\u{6}' => Key::Right,
                '\u{b}' => Key::KillToEnd,
                '\u{15}' => Key::KillToStart,
                '\u{1b}' => self.escape().await?,
                '\t' => Key::Char('\t'),
                c if c.is_control() => Key::Other,
                c => Key::Char(c),
            };
            return Ok(Some(key));
        }
    }

    async fn escape(&mut self) -> Result<Key, PromptError> {
        let Some(kind) = self.pending.front().copied() else {
            return Ok(Key::Other);
        };
        if kind != '[' && kind != 'O' {
            return Ok(Key::Other);
        }
        self.pending.pop_front();
        let mut parameters = String::new();
        while let Some(c) = self.next_char().await? {
            if c.is_ascii_digit() || c == ';' {
                parameters.push(c);
                continue;
            }
            return Ok(match (c, parameters.as_str()) {
                ('D', _) => Key::Left,
                ('C', _) => Key::Right,
                ('H', _) | ('~', "1" | "7") => Key::Home,
                ('F', _) | ('~', "4" | "8") => Key::End,
                ('~', "3") => Key::Delete,
                _ => Key::Other,
            });
        }
        Ok(Key::Other)
    }
}

#[derive(Debug, Default)]
struct Screen {
    height: usize,
    extra_lines: usize,
}

impl Screen {
    fn render(&mut self, content: &str) -> String {
        self.render_at(content, "", 0)
    }

    fn render_at(&mut self, content: &str, line: &str, cursor: usize) -> String {
        let mut out = String::new();
        if self.extra_lines > 0 {
            out.push_str(&format!("\x1b[{}B", self.extra_lines));
        }
        out.push_str(&erase_lines(self.height));

        let prompt_line = last_line(content);
        let prompt_length = prompt_line.encode_utf16().count();
        let prompt_units: Vec<u16> = prompt_line.encode_utf16().collect();
        let line_units = line.encode_utf16().count();
        let prompt = String::from_utf16_lossy(
            &prompt_units[..prompt_units.len().saturating_sub(line_units)],
        );
        let before_cursor: String = line.chars().take(cursor).collect();
        let cursor_cols = cursor_columns(&format!("{prompt}{before_cursor}"));
        let mut full = force_line_return(content, WIDTH);
        if prompt_length.is_multiple_of(WIDTH) {
            full.push('\n');
        }
        out.push_str(&full);

        let up = prompt_length / WIDTH;
        if up > 0 {
            out.push_str(&format!("\x1b[{up}A"));
        }
        out.push_str(&format!("\x1b[{}D", string_width(last_line(&full))));
        if cursor_cols > 0 {
            out.push_str(&format!("\x1b[{cursor_cols}C"));
        }
        self.extra_lines = up;
        self.height = full.split('\n').count();
        out
    }
}

fn erase_lines(count: usize) -> String {
    let mut out = String::new();
    for index in 0..count {
        out.push_str("\x1b[2K");
        if index + 1 < count {
            out.push_str("\x1b[1A");
        }
    }
    if count > 0 {
        out.push_str("\x1b[G");
    }
    out
}

fn last_line(content: &str) -> &str {
    content.rsplit('\n').next().unwrap_or_default()
}

fn char_width(c: char) -> usize {
    let code = c as u32;
    if code < 0x20 || (0x7f..0xa0).contains(&code) {
        return 0;
    }
    if (0x300..=0x36f).contains(&code) || (0x200b..=0x200f).contains(&code) || code == 0xfe0f {
        return 0;
    }
    let wide = (0x1100..=0x115f).contains(&code)
        || (0x2e80..=0x303e).contains(&code)
        || (0x3041..=0x33ff).contains(&code)
        || (0x3400..=0x4dbf).contains(&code)
        || (0x4e00..=0x9fff).contains(&code)
        || (0xa000..=0xa4cf).contains(&code)
        || (0xac00..=0xd7a3).contains(&code)
        || (0xf900..=0xfaff).contains(&code)
        || (0xfe30..=0xfe4f).contains(&code)
        || (0xff00..=0xff60).contains(&code)
        || (0xffe0..=0xffe6).contains(&code)
        || (0x1f300..=0x1f64f).contains(&code)
        || (0x1f900..=0x1f9ff).contains(&code)
        || (0x20000..=0x3fffd).contains(&code);
    if wide { 2 } else { 1 }
}

pub fn string_width(text: &str) -> usize {
    text.chars().map(char_width).sum()
}

fn cursor_columns(text: &str) -> usize {
    let mut offset = 0;
    for c in text.chars() {
        if c == '\t' {
            offset += TAB_SIZE - (offset % TAB_SIZE);
            continue;
        }
        offset += char_width(c);
    }
    offset
}

fn force_line_return(content: &str, width: usize) -> String {
    content
        .split('\n')
        .map(|line| wrap_hard(line, width))
        .collect::<Vec<_>>()
        .join("\n")
}

fn wrap_word(rows: &mut Vec<String>, word: &str, columns: usize) {
    let characters: Vec<char> = word.chars().collect();
    let mut visible = rows.last().map(|row| string_width(row)).unwrap_or(0);
    for (index, c) in characters.iter().enumerate() {
        let length = char_width(*c);
        if visible + length <= columns {
            if let Some(row) = rows.last_mut() {
                row.push(*c);
            }
        } else {
            rows.push(c.to_string());
            visible = 0;
        }
        visible += length;
        if visible == columns && index + 1 < characters.len() {
            rows.push(String::new());
            visible = 0;
        }
    }
    if visible == 0
        && rows.len() > 1
        && rows.last().is_some_and(|row| !row.is_empty())
        && let Some(last) = rows.pop()
        && let Some(previous) = rows.last_mut()
    {
        previous.push_str(&last);
    }
}

fn wrap_hard(line: &str, columns: usize) -> String {
    let mut rows = vec![String::new()];
    for (index, word) in line.split(' ').enumerate() {
        let word_length = string_width(word);
        let mut row_length = rows.last().map(|row| string_width(row)).unwrap_or(0);
        if index != 0 {
            if row_length >= columns {
                rows.push(String::new());
                row_length = 0;
            }
            if let Some(row) = rows.last_mut() {
                row.push(' ');
            }
            row_length += 1;
        }
        if word_length > columns {
            let remaining = columns.saturating_sub(row_length);
            let breaks_this_line =
                1 + (word_length.saturating_sub(remaining).saturating_sub(1)) / columns;
            let breaks_next_line = (word_length - 1) / columns;
            if breaks_next_line < breaks_this_line {
                rows.push(String::new());
            }
            wrap_word(&mut rows, word, columns);
            continue;
        }
        if row_length + word_length > columns && row_length > 0 && word_length > 0 {
            rows.push(String::new());
        }
        if let Some(row) = rows.last_mut() {
            row.push_str(word);
        }
    }
    rows.join("\n")
}

pub struct Prompter {
    input: Input,
    tty: bool,
    extra_lines: usize,
}

enum Outcome {
    Line(String),
    Closed(String),
}

impl Prompter {
    pub fn new() -> Self {
        Self {
            input: Input::default(),
            tty: std::io::stdin().is_terminal(),
            extra_lines: 0,
        }
    }

    fn write(text: &str) -> Result<(), PromptError> {
        let mut stdout = std::io::stdout().lock();
        stdout.write_all(text.as_bytes())?;
        stdout.flush()?;
        Ok(())
    }

    async fn read_line(
        &mut self,
        screen: &mut Screen,
        pending: &dyn Fn(&str) -> String,
    ) -> Result<Outcome, PromptError> {
        let mut chars: Vec<char> = Vec::new();
        let mut cursor = 0;
        loop {
            let Some(key) = self.input.next_key().await? else {
                return Ok(Outcome::Closed(chars.into_iter().collect()));
            };
            match key {
                Key::Submit => return Ok(Outcome::Line(chars.into_iter().collect())),
                Key::Interrupt => {
                    Self::write("\n")?;
                    std::process::exit(130);
                }
                Key::EndOfTransmission if chars.is_empty() => {
                    return Ok(Outcome::Closed(String::new()));
                }
                Key::EndOfTransmission | Key::Delete => {
                    if cursor < chars.len() {
                        chars.remove(cursor);
                    }
                }
                Key::Other => {}
                Key::Backspace => {
                    if cursor > 0 {
                        cursor -= 1;
                        chars.remove(cursor);
                    }
                }
                Key::Left => cursor = cursor.saturating_sub(1),
                Key::Right => cursor = (cursor + 1).min(chars.len()),
                Key::Home => cursor = 0,
                Key::End => cursor = chars.len(),
                Key::KillToEnd => chars.truncate(cursor),
                Key::KillToStart => {
                    chars.drain(..cursor);
                    cursor = 0;
                }
                Key::Char(c) => {
                    chars.insert(cursor, c);
                    cursor += 1;
                }
            }
            if !self.tty {
                let line: String = chars.iter().collect();
                Self::write(&screen.render_at(&pending(&line), &line, cursor))?;
            }
        }
    }

    fn finish(&mut self, screen: &mut Screen, content: &str) -> Result<(), PromptError> {
        let mut out = String::new();
        if self.tty {
            out.push_str("\x1b[1A");
        }
        out.push_str(&screen.render(content));
        out.push('\n');
        self.extra_lines = screen.extra_lines;
        Self::write(&out)
    }

    pub fn release(&mut self) -> Result<(), PromptError> {
        let extra = std::mem::take(&mut self.extra_lines);
        if extra > 0 {
            Self::write(&format!("\x1b[{extra}B"))?;
        }
        Ok(())
    }

    pub async fn input<T: Display>(
        &mut self,
        message: &str,
        filter: impl FnOnce(String) -> T,
    ) -> Result<T, PromptError> {
        let question = format!("? {message} ");
        let mut screen = Screen::default();
        self.extra_lines = 0;
        Self::write(&screen.render(&question))?;
        let pending = |line: &str| format!("{question}{line}");
        match self.read_line(&mut screen, &pending).await? {
            Outcome::Line(line) => {
                let value = filter(line);
                self.finish(&mut screen, &format!("{question}{value}"))?;
                Ok(value)
            }
            Outcome::Closed(line) if line.is_empty() => Err(PromptError::Closed),
            Outcome::Closed(line) => {
                let value = filter(line);
                self.finish(&mut screen, &format!("{question}{value}"))?;
                Err(PromptError::Closed)
            }
        }
    }

    pub async fn confirm(&mut self, message: &str, default: bool) -> Result<bool, PromptError> {
        let question = format!("? {message} ");
        let hint = if default { "(Y/n) " } else { "(y/N) " };
        let initial = format!("{question}{hint}");
        let mut screen = Screen::default();
        self.extra_lines = 0;
        Self::write(&screen.render(&initial))?;
        let pending = |line: &str| format!("{initial}{line}");
        let (line, closed) = match self.read_line(&mut screen, &pending).await? {
            Outcome::Line(line) => (line, false),
            Outcome::Closed(line) if line.is_empty() => return Err(PromptError::Closed),
            Outcome::Closed(line) => (line, true),
        };
        let value = parse_confirm(&line, default);
        let answer = if value { "Yes" } else { "No" };
        self.finish(&mut screen, &format!("{question}{answer}"))?;
        if closed {
            return Err(PromptError::Closed);
        }
        Ok(value)
    }
}

pub fn parse_confirm(input: &str, default: bool) -> bool {
    if input.is_empty() {
        return default;
    }
    let lower = input.to_lowercase();
    lower.starts_with('y')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_like_inquirer() {
        let mut screen = Screen::default();
        let question = "? Please enter the user email:  ";
        assert_eq!(
            screen.render(question),
            "? Please enter the user email:  \x1b[32D\x1b[32C"
        );
        assert_eq!(
            screen.render(&format!("{question}a")),
            "\x1b[2K\x1b[G? Please enter the user email:  a\x1b[33D\x1b[33C"
        );
    }

    #[test]
    fn wraps_long_lines() {
        let line = format!("? Please enter the user email:  {}", "a".repeat(60));
        let wrapped = force_line_return(&line, 80);
        assert_eq!(
            wrapped,
            format!("? Please enter the user email:  \n{}", "a".repeat(60))
        );
    }

    #[test]
    fn confirm_matches_inquirer_filter() {
        assert!(parse_confirm("", true));
        assert!(!parse_confirm("", false));
        assert!(parse_confirm("Yes", false));
        assert!(parse_confirm("yolo", false));
        assert!(!parse_confirm("n", true));
        assert!(!parse_confirm("sure", true));
    }
}
