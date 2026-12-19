use immich_openapi::refine::sanitize_filename;
use serde_json::{Map, Value};

const GIB: i64 = 1024 * 1024 * 1024;
const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Claim<T> {
    Missing,
    Null,
    Value(T),
}

impl<T> Claim<T> {
    pub fn is_missing(&self) -> bool {
        matches!(self, Self::Missing)
    }

    pub fn as_option(&self) -> Option<Option<&T>> {
        match self {
            Self::Missing => None,
            Self::Null => Some(None),
            Self::Value(value) => Some(Some(value)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OAuthProfile {
    pub sub: String,
    pub email: Option<String>,
    pub name: Option<String>,
    pub given_name: Option<String>,
    pub family_name: Option<String>,
    pub preferred_username: Option<String>,
    pub picture: Option<String>,
    pub storage_label: Claim<String>,
    pub quota_bytes: Claim<i64>,
    pub default_quota_bytes: Claim<i64>,
    pub is_admin_role: Option<bool>,
}

impl OAuthProfile {
    pub fn display_name(&self) -> String {
        if let Some(name) = self.name.as_deref().filter(|name| !name.is_empty()) {
            return name.to_owned();
        }
        let full = format!(
            "{} {}",
            self.given_name.as_deref().unwrap_or_default(),
            self.family_name.as_deref().unwrap_or_default()
        );
        let full = full.trim();
        if !full.is_empty() {
            return full.to_owned();
        }
        if let Some(username) = self
            .preferred_username
            .as_deref()
            .filter(|username| !username.is_empty())
        {
            return username.to_owned();
        }
        self.email.clone().unwrap_or_default()
    }

    pub fn initial_quota(&self) -> Option<i64> {
        let claim = if self.quota_bytes.is_missing() {
            &self.default_quota_bytes
        } else {
            &self.quota_bytes
        };
        match claim {
            Claim::Value(value) => Some(*value),
            _ => None,
        }
    }
}

fn js_trim(value: &str) -> &str {
    value.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}')
}

fn trimmed_string(value: Option<&Value>) -> Option<String> {
    value
        .and_then(Value::as_str)
        .map(|text| js_trim(text).to_owned())
}

pub fn js_string_to_number(input: &str) -> f64 {
    let text = js_trim(input);
    if text.is_empty() {
        return 0.0;
    }
    let radix = match text.get(..2) {
        Some("0x" | "0X") => Some(16),
        Some("0o" | "0O") => Some(8),
        Some("0b" | "0B") => Some(2),
        _ => None,
    };
    if let Some(radix) = radix {
        let digits = &text[2..];
        if digits.is_empty() || !digits.chars().all(|c| c.is_digit(radix)) {
            return f64::NAN;
        }
        return digits.chars().fold(0.0, |acc, c| {
            acc * f64::from(radix) + f64::from(c.to_digit(radix).unwrap_or_default())
        });
    }
    let unsigned = text.strip_prefix(['+', '-']).unwrap_or(text);
    if unsigned == "Infinity" {
        return if text.starts_with('-') {
            f64::NEG_INFINITY
        } else {
            f64::INFINITY
        };
    }
    let valid = unsigned
        .chars()
        .all(|c| c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E' | '+' | '-'));
    if !valid || !unsigned.starts_with(|c: char| c.is_ascii_digit() || c == '.') {
        return f64::NAN;
    }
    text.parse::<f64>().unwrap_or(f64::NAN)
}

pub fn js_number(value: &Value) -> f64 {
    match value {
        Value::Null => 0.0,
        Value::Bool(value) => f64::from(u8::from(*value)),
        Value::Number(number) => number.as_f64().unwrap_or(f64::NAN),
        Value::String(text) => js_string_to_number(text),
        Value::Array(items) => match items.as_slice() {
            [] => 0.0,
            [Value::Null] => 0.0,
            [Value::Array(_) | Value::String(_) | Value::Number(_)] => js_number(&items[0]),
            _ => f64::NAN,
        },
        Value::Object(_) => f64::NAN,
    }
}

pub fn parse_quota(value: Option<&Value>) -> Claim<i64> {
    let Some(value) = value else {
        return Claim::Missing;
    };
    if value.is_null() {
        return Claim::Null;
    }
    let number = js_number(value);
    if !number.is_finite()
        || number.fract() != 0.0
        || number.abs() > MAX_SAFE_INTEGER
        || number < -1.0
    {
        return Claim::Missing;
    }
    if number == -1.0 {
        return Claim::Null;
    }
    #[allow(clippy::cast_possible_truncation)]
    let quota = number as i64;
    match quota.checked_mul(GIB) {
        Some(bytes) => Claim::Value(bytes),
        None => Claim::Missing,
    }
}

pub fn parse_storage_label(value: Option<&Value>) -> Claim<String> {
    match value {
        Some(Value::String(label)) if label.is_empty() => Claim::Null,
        Some(Value::String(label)) => Claim::Value(sanitize_filename(label)),
        _ => Claim::Missing,
    }
}

pub fn parse_role(value: Option<&Value>) -> Option<bool> {
    match value? {
        Value::String(role) if role.is_empty() => None,
        Value::String(role) => Some(role == "admin"),
        Value::Array(roles) => {
            let mut is_admin = false;
            for role in roles {
                is_admin |= role.as_str()? == "admin";
            }
            Some(is_admin)
        }
        _ => None,
    }
}

pub struct ClaimNames<'a> {
    pub storage_label: &'a str,
    pub storage_quota: &'a str,
    pub role: &'a str,
    pub default_storage_quota: Option<i64>,
}

pub fn parse_profile(
    raw: &Map<String, Value>,
    names: &ClaimNames<'_>,
) -> Result<OAuthProfile, String> {
    let sub = raw
        .get("sub")
        .and_then(Value::as_str)
        .ok_or("Invalid input: expected string")?
        .to_owned();
    let default_quota = names
        .default_storage_quota
        .map(Value::from)
        .unwrap_or(Value::Null);
    Ok(OAuthProfile {
        sub,
        email: trimmed_string(raw.get("email")).map(|email| email.to_lowercase()),
        name: trimmed_string(raw.get("name")),
        given_name: trimmed_string(raw.get("given_name")),
        family_name: trimmed_string(raw.get("family_name")),
        preferred_username: trimmed_string(raw.get("preferred_username")),
        picture: raw
            .get("picture")
            .and_then(Value::as_str)
            .map(str::to_owned),
        storage_label: parse_storage_label(raw.get(names.storage_label)),
        quota_bytes: parse_quota(raw.get(names.storage_quota)),
        default_quota_bytes: parse_quota(Some(&default_quota)),
        is_admin_role: parse_role(raw.get(names.role)),
    })
}

pub fn resolve_redirect_uri(
    mobile_override_enabled: bool,
    mobile_redirect_uri: &str,
    url: &str,
) -> String {
    if !mobile_override_enabled || mobile_redirect_uri.is_empty() {
        return url.to_owned();
    }
    const PREFIX: &str = "app.immich:";
    const SUFFIX: &str = "oauth-callback";
    let mut search = 0;
    while let Some(found) = url[search..].find(PREFIX) {
        let start = search + found;
        let after_prefix = start + PREFIX.len();
        let slashes = url[after_prefix..]
            .bytes()
            .take_while(|byte| *byte == b'/')
            .count();
        let rest = after_prefix + slashes;
        if slashes > 0 && url[rest..].starts_with(SUFFIX) {
            let end = rest + SUFFIX.len();
            return format!("{}{}{}", &url[..start], mobile_redirect_uri, &url[end..]);
        }
        search = start + 1;
    }
    url.to_owned()
}

pub fn mobile_redirect(url: &str) -> String {
    let query = url.split('?').nth(1).unwrap_or_default();
    format!("app.immich:///oauth-callback?{query}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn names() -> ClaimNames<'static> {
        ClaimNames {
            storage_label: "immich_storage_label",
            storage_quota: "immich_quota",
            role: "immich_role",
            default_storage_quota: None,
        }
    }

    fn profile(raw: Value) -> OAuthProfile {
        parse_profile(raw.as_object().expect("test fixture"), &names()).expect("test fixture")
    }

    #[test]
    fn quota_claims() {
        assert_eq!(parse_quota(Some(&json!("abc"))), Claim::Missing);
        assert_eq!(parse_quota(Some(&json!(-5))), Claim::Missing);
        assert_eq!(parse_quota(Some(&json!(-1))), Claim::Null);
        assert_eq!(parse_quota(Some(&json!(0))), Claim::Value(0));
        assert_eq!(parse_quota(Some(&json!(5))), Claim::Value(5 * GIB));
        assert_eq!(parse_quota(Some(&json!("25"))), Claim::Value(25 * GIB));
        assert_eq!(parse_quota(Some(&json!(" 0x2 "))), Claim::Value(2 * GIB));
        assert_eq!(parse_quota(Some(&json!(1.5))), Claim::Missing);
        assert_eq!(parse_quota(Some(&json!(true))), Claim::Value(GIB));
        assert_eq!(parse_quota(Some(&json!(""))), Claim::Value(0));
        assert_eq!(parse_quota(Some(&json!(null))), Claim::Null);
        assert_eq!(parse_quota(None), Claim::Missing);
        assert_eq!(parse_quota(Some(&json!("inf"))), Claim::Missing);
    }

    #[test]
    fn default_quota_fallback() {
        let mut names = names();
        names.default_storage_quota = Some(1);
        let parsed = parse_profile(
            json!({ "sub": "1", "immich_quota": "abc" })
                .as_object()
                .expect("test fixture"),
            &names,
        )
        .expect("test fixture");
        assert_eq!(parsed.initial_quota(), Some(GIB));
        let parsed = parse_profile(
            json!({ "sub": "1", "immich_quota": -1 })
                .as_object()
                .expect("test fixture"),
            &names,
        )
        .expect("test fixture");
        assert_eq!(parsed.initial_quota(), None);
        let parsed = parse_profile(
            json!({ "sub": "1", "immich_quota": 5 })
                .as_object()
                .expect("test fixture"),
            &names,
        )
        .expect("test fixture");
        assert_eq!(parsed.initial_quota(), Some(5 * GIB));
    }

    #[test]
    fn roles() {
        assert_eq!(parse_role(Some(&json!("admin"))), Some(true));
        assert_eq!(parse_role(Some(&json!("user"))), Some(false));
        assert_eq!(parse_role(Some(&json!(["user", "admin"]))), Some(true));
        assert_eq!(parse_role(Some(&json!([]))), Some(false));
        assert_eq!(parse_role(Some(&json!(""))), None);
        assert_eq!(parse_role(Some(&json!(["admin", 1]))), None);
        assert_eq!(parse_role(Some(&json!(true))), None);
        assert_eq!(parse_role(None), None);
    }

    #[test]
    fn names_and_email() {
        let parsed = profile(
            json!({ "sub": "1", "email": " Foo@Bar.COM ", "given_name": " a ", "family_name": "b" }),
        );
        assert_eq!(parsed.email.as_deref(), Some("foo@bar.com"));
        assert_eq!(parsed.display_name(), "a b");
        let parsed = profile(json!({ "sub": "1", "email": "x@y.z", "preferred_username": "user" }));
        assert_eq!(parsed.display_name(), "user");
        let parsed = profile(json!({ "sub": "1", "email": "x@y.z" }));
        assert_eq!(parsed.display_name(), "x@y.z");
        let parsed = profile(json!({ "sub": "1", "email": 5, "immich_storage_label": "" }));
        assert_eq!(parsed.email, None);
        assert_eq!(parsed.storage_label, Claim::Null);
        assert!(
            parse_profile(
                json!({ "sub": 1 }).as_object().expect("test fixture"),
                &names()
            )
            .is_err()
        );
    }

    #[test]
    fn redirect_override() {
        let target = "https://photos.immich.app/oauth/mobile-redirect";
        for uri in [
            "app.immich:/oauth-callback",
            "app.immich://oauth-callback",
            "app.immich:///oauth-callback",
        ] {
            assert_eq!(resolve_redirect_uri(true, target, uri), target);
            assert_eq!(
                resolve_redirect_uri(true, target, &format!("{uri}?code=1")),
                format!("{target}?code=1")
            );
            assert_eq!(resolve_redirect_uri(false, target, uri), uri);
        }
        assert_eq!(
            resolve_redirect_uri(true, target, "app.immich:oauth-callback"),
            "app.immich:oauth-callback"
        );
        assert_eq!(
            resolve_redirect_uri(true, "", "app.immich:/oauth-callback"),
            "app.immich:/oauth-callback"
        );
    }

    #[test]
    fn mobile_redirects() {
        assert_eq!(
            mobile_redirect("/api/oauth/mobile-redirect?code=abc&state=def"),
            "app.immich:///oauth-callback?code=abc&state=def"
        );
        assert_eq!(
            mobile_redirect("/api/oauth/mobile-redirect"),
            "app.immich:///oauth-callback?"
        );
        assert_eq!(
            mobile_redirect("/x?a=1?b=2"),
            "app.immich:///oauth-callback?a=1"
        );
    }
}
