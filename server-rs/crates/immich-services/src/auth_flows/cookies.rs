use chrono::{DateTime, Duration, Utc};
use immich_core::enums::ImmichCookie;

const DEFAULT_MAX_AGE: Duration = Duration::days(400);
const SHORT_MAX_AGE: Duration = Duration::days(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CookieOptions {
    max_age: Duration,
    http_only: bool,
}

fn cookie_options(cookie: ImmichCookie) -> CookieOptions {
    match cookie {
        ImmichCookie::MaintenanceToken | ImmichCookie::SharedLinkToken => CookieOptions {
            max_age: SHORT_MAX_AGE,
            http_only: true,
        },
        ImmichCookie::IsAuthenticated => CookieOptions {
            max_age: DEFAULT_MAX_AGE,
            http_only: false,
        },
        ImmichCookie::AccessToken
        | ImmichCookie::AuthType
        | ImmichCookie::OAuthState
        | ImmichCookie::OAuthCodeVerifier => CookieOptions {
            max_age: DEFAULT_MAX_AGE,
            http_only: true,
        },
    }
}

pub fn encode_uri_component(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric()
            || matches!(
                byte,
                b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')'
            )
        {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

fn utc_string(date: DateTime<Utc>) -> String {
    date.format("%a, %d %b %Y %H:%M:%S GMT").to_string()
}

pub fn set_cookie(
    cookie: ImmichCookie,
    value: &str,
    is_secure: bool,
    now: DateTime<Utc>,
) -> String {
    let options = cookie_options(cookie);
    let mut out = format!(
        "{}={}; Max-Age={}; Path=/; Expires={}",
        cookie.as_str(),
        encode_uri_component(value),
        options.max_age.num_seconds(),
        utc_string(now + options.max_age),
    );
    if options.http_only {
        out.push_str("; HttpOnly");
    }
    if is_secure {
        out.push_str("; Secure");
    }
    out.push_str("; SameSite=Lax");
    out
}

pub fn respond_with_cookie(
    values: &[(ImmichCookie, Option<&str>)],
    is_secure: bool,
    now: DateTime<Utc>,
) -> Vec<String> {
    values
        .iter()
        .filter_map(|(cookie, value)| value.map(|value| set_cookie(*cookie, value, is_secure, now)))
        .collect()
}

pub fn clear_cookie(cookie: ImmichCookie) -> String {
    format!(
        "{}=; Path=/; Expires=Thu, 01 Jan 1970 00:00:00 GMT",
        cookie.as_str()
    )
}

pub fn respond_without_cookie(cookies: &[ImmichCookie]) -> Vec<String> {
    cookies.iter().copied().map(clear_cookie).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn now() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 18, 20, 31, 36)
            .single()
            .unwrap_or_default()
    }

    #[test]
    fn login_cookies_match_express() {
        let cookies = respond_with_cookie(
            &[
                (ImmichCookie::AccessToken, Some("abc")),
                (ImmichCookie::AuthType, Some("password")),
                (ImmichCookie::IsAuthenticated, Some("true")),
            ],
            false,
            now(),
        );
        assert_eq!(
            cookies,
            vec![
                "immich_access_token=abc; Max-Age=34560000; Path=/; Expires=Sat, 22 Jan 2028 20:31:36 GMT; HttpOnly; SameSite=Lax",
                "immich_auth_type=password; Max-Age=34560000; Path=/; Expires=Sat, 22 Jan 2028 20:31:36 GMT; HttpOnly; SameSite=Lax",
                "immich_is_authenticated=true; Max-Age=34560000; Path=/; Expires=Sat, 22 Jan 2028 20:31:36 GMT; SameSite=Lax",
            ]
        );
    }

    #[test]
    fn secure_and_short_lived() {
        assert_eq!(
            set_cookie(ImmichCookie::SharedLinkToken, "a b/c", true, now()),
            "immich_shared_link_token=a%20b%2Fc; Max-Age=86400; Path=/; Expires=Sat, 19 Dec 2026 20:31:36 GMT; HttpOnly; Secure; SameSite=Lax"
        );
        assert!(respond_with_cookie(&[(ImmichCookie::AuthType, None)], false, now()).is_empty());
    }

    #[test]
    fn cleared_cookies() {
        assert_eq!(
            respond_without_cookie(&[ImmichCookie::AccessToken]),
            vec!["immich_access_token=; Path=/; Expires=Thu, 01 Jan 1970 00:00:00 GMT"]
        );
    }
}
