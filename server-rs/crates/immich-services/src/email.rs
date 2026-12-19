pub mod html_dom;
pub mod plain_text;
pub mod smtp;

use std::sync::LazyLock;

use immich_core::error::{ApiError, ApiResult};
use minijinja::{AutoEscape, Environment, context};

pub use smtp::{SendEmailOptions, SendEmailResponse, SmtpOptions};

const PREVIEW_MAX_LENGTH: usize = 200;
const PREVIEW_WHITESPACE: &str = "\u{a0}\u{200c}\u{200b}\u{200d}\u{feff}";
const FONT_STYLE: &str = "\n    @font-face {\n      font-family: 'Overpass';\n      font-style: normal;\n      font-weight: 100 900;\n      mso-font-alt: 'sans-serif';\n      src: url(https://fonts.gstatic.com/s/overpass/v13/qFdH35WCmI96Ajtm81GrU9vyww.woff2) format('woff2');\n    }\n\n    * {\n      font-family: 'Overpass', sans-serif;\n    }\n  ";

const TEMPLATES: &[(&str, &str)] = &[
    ("layout.html", include_str!("email/templates/layout.html")),
    (
        "components.html",
        include_str!("email/templates/components.html"),
    ),
    ("test.html", include_str!("email/templates/test.html")),
    ("welcome.html", include_str!("email/templates/welcome.html")),
    (
        "album-invite.html",
        include_str!("email/templates/album-invite.html"),
    ),
    (
        "album-update.html",
        include_str!("email/templates/album-update.html"),
    ),
];

fn join_lines(source: &str) -> String {
    source
        .trim_end_matches('\n')
        .split('\n')
        .enumerate()
        .map(|(index, line)| if index == 0 { line } else { line.trim_start() })
        .collect()
}

static ENVIRONMENT: LazyLock<Result<Environment<'static>, minijinja::Error>> =
    LazyLock::new(|| {
        let mut env = Environment::new();
        env.set_auto_escape_callback(|_| AutoEscape::None);
        for (name, source) in TEMPLATES {
            env.add_template_owned(*name, join_lines(source))?;
        }
        Ok(env)
    });

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EmailTemplate {
    Test {
        base_url: String,
        display_name: String,
    },
    Welcome {
        base_url: String,
        display_name: String,
        username: String,
        password: Option<String>,
    },
    AlbumInvite {
        base_url: String,
        album_id: String,
        album_name: String,
        sender_name: String,
        recipient_name: String,
        cid: Option<String>,
    },
    AlbumUpdate {
        base_url: String,
        album_id: String,
        album_name: String,
        recipient_name: String,
        cid: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderedEmail {
    pub html: String,
    pub text: String,
}

pub fn react_escape(value: &str) -> String {
    escape_with(value, "&#x27;")
}

pub fn lodash_escape(value: &str) -> String {
    escape_with(value, "&#39;")
}

fn escape_with(value: &str, apostrophe: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for c in value.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str(apostrophe),
            other => out.push(other),
        }
    }
    out
}

fn is_line_terminator(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

pub fn replace_template_tags(
    template: &str,
    variables: &[(&str, Option<&str>)],
    escape_html: bool,
) -> String {
    let chars: Vec<char> = template.chars().collect();
    let mut out = String::with_capacity(template.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '{'
            && let Some(offset) = chars[i + 1..]
                .iter()
                .position(|&c| c == '}' || is_line_terminator(c))
            && chars[i + 1 + offset] == '}'
        {
            let end = i + 1 + offset;
            let key: String = chars[i + 1..end].iter().collect();
            let value = variables
                .iter()
                .find(|(name, _)| *name == key)
                .and_then(|(_, value)| *value)
                .filter(|value| !value.is_empty());
            match value {
                Some(value) if escape_html => out.push_str(&lodash_escape(value)),
                Some(value) => out.push_str(value),
                None => {
                    out.push('{');
                    out.push_str(&key);
                    out.push('}');
                }
            }
            i = end + 1;
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn strip_tags(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('<') {
        match rest[start..].find('>') {
            Some(end) => {
                out.push_str(&rest[..start]);
                rest = &rest[start + end + 1..];
            }
            None => break,
        }
    }
    out.push_str(rest);
    out
}

pub fn template_preview(template: &str, variables: &[(&str, Option<&str>)]) -> String {
    let mut text = replace_template_tags(template, variables, false);
    loop {
        let next = strip_tags(&text);
        if next == text {
            return text;
        }
        text = next;
    }
}

fn truncate_utf16(text: &str, max: usize) -> (String, usize) {
    let mut out = String::new();
    let mut length = 0;
    for c in text.chars() {
        let width = c.len_utf16();
        if length + width > max {
            if length < max {
                out.push('\u{fffd}');
                length = max;
            }
            break;
        }
        out.push(c);
        length += width;
    }
    (out, length)
}

impl EmailTemplate {
    fn name(&self) -> &'static str {
        match self {
            EmailTemplate::Test { .. } => "test.html",
            EmailTemplate::Welcome { .. } => "welcome.html",
            EmailTemplate::AlbumInvite { .. } => "album-invite.html",
            EmailTemplate::AlbumUpdate { .. } => "album-update.html",
        }
    }

    fn default_preview(&self) -> &'static str {
        match self {
            EmailTemplate::Test { .. } => "This is a test email from Immich.",
            EmailTemplate::Welcome { .. } => "You have been invited to a new Immich instance.",
            EmailTemplate::AlbumInvite { .. } => "You have been added to a shared album.",
            EmailTemplate::AlbumUpdate { .. } => "New media has been added to a shared album.",
        }
    }

    fn variables(&self) -> Vec<(&str, Option<&str>)> {
        match self {
            EmailTemplate::Test { .. } => Vec::new(),
            EmailTemplate::Welcome {
                base_url,
                display_name,
                username,
                password,
            } => vec![
                ("displayName", Some(display_name.as_str())),
                ("username", Some(username.as_str())),
                ("password", password.as_deref()),
                ("baseUrl", Some(base_url.as_str())),
            ],
            EmailTemplate::AlbumInvite {
                base_url,
                album_id,
                album_name,
                sender_name,
                recipient_name,
                ..
            } => vec![
                ("albumName", Some(album_name.as_str())),
                ("recipientName", Some(recipient_name.as_str())),
                ("senderName", Some(sender_name.as_str())),
                ("albumId", Some(album_id.as_str())),
                ("baseUrl", Some(base_url.as_str())),
            ],
            EmailTemplate::AlbumUpdate {
                base_url,
                album_id,
                album_name,
                recipient_name,
                ..
            } => vec![
                ("albumName", Some(album_name.as_str())),
                ("recipientName", Some(recipient_name.as_str())),
                ("albumId", Some(album_id.as_str())),
                ("baseUrl", Some(base_url.as_str())),
            ],
        }
    }

    fn content_context(&self, custom_html: Option<String>) -> minijinja::Value {
        let e = |value: &str| react_escape(value);
        let album_url =
            |base_url: &str, album_id: &str| e(&format!("{base_url}/albums/{album_id}"));
        match self {
            EmailTemplate::Test {
                base_url,
                display_name,
            } => context! { base_url => e(base_url), display_name => e(display_name) },
            EmailTemplate::Welcome {
                base_url,
                display_name,
                username,
                password,
            } => context! {
                custom_html,
                base_url => e(base_url),
                display_name => e(display_name),
                username => e(username),
                password => password.as_deref().map(e).unwrap_or_default(),
            },
            EmailTemplate::AlbumInvite {
                base_url,
                album_id,
                album_name,
                sender_name,
                recipient_name,
                cid,
            } => context! {
                custom_html,
                album_url => album_url(base_url, album_id),
                album_name => e(album_name),
                sender_name => e(sender_name),
                recipient_name => e(recipient_name),
                cid => cid.as_deref().map(e).unwrap_or_default(),
            },
            EmailTemplate::AlbumUpdate {
                base_url,
                album_id,
                album_name,
                recipient_name,
                cid,
            } => context! {
                custom_html,
                album_url => album_url(base_url, album_id),
                album_name => e(album_name),
                recipient_name => e(recipient_name),
                cid => cid.as_deref().map(e).unwrap_or_default(),
            },
        }
    }

    pub fn render(&self, custom_template: &str) -> ApiResult<RenderedEmail> {
        let env = ENVIRONMENT
            .as_ref()
            .map_err(|error| ApiError::internal(anyhow::anyhow!("{error}")))?;
        let uses_custom =
            !custom_template.is_empty() && !matches!(self, EmailTemplate::Test { .. });
        let variables = self.variables();
        let (custom_html, preview) = if uses_custom {
            (
                Some(replace_template_tags(custom_template, &variables, true)),
                template_preview(custom_template, &variables),
            )
        } else {
            (None, self.default_preview().to_owned())
        };
        let content = env
            .get_template(self.name())
            .and_then(|template| template.render(self.content_context(custom_html)))
            .map_err(ApiError::internal)?;
        let (preview, length) = truncate_utf16(&preview, PREVIEW_MAX_LENGTH);
        let preview_padding = PREVIEW_WHITESPACE.repeat(PREVIEW_MAX_LENGTH.saturating_sub(length));
        let html = env
            .get_template("layout.html")
            .and_then(|template| {
                template.render(context! {
                    preview => react_escape(&preview),
                    preview_padding,
                    has_button => !matches!(self, EmailTemplate::Test { .. }),
                    font_style => FONT_STYLE,
                    content,
                })
            })
            .map_err(ApiError::internal)?;
        let text = plain_text::html_to_text(&html);
        Ok(RenderedEmail { html, text })
    }
}

#[cfg(test)]
mod tests;
