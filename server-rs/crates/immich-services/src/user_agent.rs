use std::sync::LazyLock;

use http::HeaderMap;
use immich_openapi::zod::js_regex_source;
use regex::Regex;
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UserAgentDetails {
    pub device_type: String,
    pub device_os: String,
    pub app_version: Option<String>,
}

#[derive(Deserialize)]
struct RawRule {
    capture: Option<usize>,
    fixed: Option<String>,
    replace: Option<(String, String)>,
    test: Option<(String, String, String)>,
    map: Option<Vec<(String, Vec<String>)>>,
    otherwise: Option<String>,
}

#[derive(Deserialize)]
struct RawGroup {
    patterns: Vec<String>,
    value: Option<RawRule>,
}

#[derive(Deserialize)]
struct RawTables {
    browser: Vec<RawGroup>,
    os: Vec<RawGroup>,
    device: Vec<RawGroup>,
}

enum ValueRule {
    Fixed(String),
    Capture(usize),
    Replace(usize, Regex, String),
    Test(usize, Regex, String, String),
    Map(usize, Vec<(String, Vec<String>)>, Option<String>),
}

struct Group {
    regexes: Vec<fancy_regex::Regex>,
    value: Option<ValueRule>,
}

struct Tables {
    browser: Vec<Group>,
    os: Vec<Group>,
    device: Vec<Group>,
}

fn compile(pattern: &str) -> Result<fancy_regex::Regex, fancy_regex::Error> {
    fancy_regex::Regex::new(&js_regex_source(pattern))
}

fn value_rule(raw: RawRule) -> Option<ValueRule> {
    if let Some(fixed) = raw.fixed {
        return Some(ValueRule::Fixed(fixed));
    }
    let index = raw.capture?;
    if let Some((pattern, replacement)) = raw.replace {
        return Some(ValueRule::Replace(
            index,
            Regex::new(&pattern).ok()?,
            replacement,
        ));
    }
    if let Some((pattern, if_true, if_false)) = raw.test {
        return Some(ValueRule::Test(
            index,
            Regex::new(&pattern).ok()?,
            if_true,
            if_false,
        ));
    }
    if let Some(map) = raw.map {
        return Some(ValueRule::Map(index, map, raw.otherwise));
    }
    Some(ValueRule::Capture(index))
}

fn groups(raw: Vec<RawGroup>) -> Vec<Group> {
    raw.into_iter()
        .map(|group| Group {
            regexes: group
                .patterns
                .iter()
                .filter_map(|pattern| compile(pattern).ok())
                .collect(),
            value: group.value.and_then(value_rule),
        })
        .collect()
}

static TABLES: LazyLock<Tables> = LazyLock::new(|| {
    let raw: RawTables =
        serde_json::from_str(include_str!("user_agent_regexes.json")).unwrap_or(RawTables {
            browser: Vec::new(),
            os: Vec::new(),
            device: Vec::new(),
        });
    Tables {
        browser: groups(raw.browser),
        os: groups(raw.os),
        device: groups(raw.device),
    }
});

fn str_mapper(text: &str, map: &[(String, Vec<String>)], otherwise: Option<&String>) -> String {
    let lower = text.to_lowercase();
    for (key, values) in map {
        if values.iter().any(|value| value.to_lowercase() == lower) {
            return key.clone();
        }
    }
    otherwise.cloned().unwrap_or_else(|| text.to_owned())
}

fn apply(rule: &ValueRule, captures: &fancy_regex::Captures<'_, str>) -> Option<String> {
    let captured = |index: usize| {
        captures
            .get(index)
            .map(|value| value.as_str())
            .filter(|value| !value.is_empty())
    };
    match rule {
        ValueRule::Fixed(value) => Some(value.clone()),
        ValueRule::Capture(index) => captured(*index).map(str::to_owned),
        ValueRule::Replace(index, regex, replacement) => captured(*index)
            .map(|value| regex.replacen(value, 1, replacement.as_str()).into_owned()),
        ValueRule::Test(index, regex, if_true, if_false) => captured(*index).map(|value| {
            if regex.is_match(value) {
                if_true.clone()
            } else {
                if_false.clone()
            }
        }),
        ValueRule::Map(index, map, otherwise) => {
            captured(*index).map(|value| str_mapper(value, map, otherwise.as_ref()))
        }
    }
    .filter(|value| !value.is_empty())
}

fn first_match(groups: &[Group], user_agent: &str) -> Option<String> {
    if user_agent.is_empty() {
        return None;
    }
    for group in groups {
        for regex in &group.regexes {
            if let Ok(Some(captures)) = regex.captures(user_agent) {
                return group.value.as_ref().and_then(|rule| apply(rule, &captures));
            }
        }
    }
    None
}

static APP_VERSION: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^immich-(?:android|ios|unknown)/(?<appVersion>.+)$").ok());

pub fn browser_name(user_agent: &str) -> Option<String> {
    first_match(&TABLES.browser, user_agent)
}

pub fn os_name(user_agent: &str) -> Option<String> {
    first_match(&TABLES.os, user_agent)
}

pub fn device_type(user_agent: &str) -> Option<String> {
    first_match(&TABLES.device, user_agent)
}

pub fn app_version(user_agent: &str) -> Option<String> {
    APP_VERSION
        .as_ref()?
        .captures(user_agent)?
        .name("appVersion")
        .map(|value| value.as_str().to_owned())
}

fn header<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .filter(|value| !value.is_empty())
}

pub fn get_user_agent_details(headers: &HeaderMap) -> UserAgentDetails {
    let user_agent = header(headers, "user-agent").unwrap_or_default();
    let device_type = browser_name(user_agent)
        .or_else(|| device_type(user_agent))
        .or_else(|| header(headers, "devicemodel").map(str::to_owned))
        .unwrap_or_default();
    let device_os = os_name(user_agent)
        .or_else(|| header(headers, "devicetype").map(str::to_owned))
        .unwrap_or_default();
    UserAgentDetails {
        device_type,
        device_os,
        app_version: app_version(user_agent),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_ua_parser_js_samples() {
        let cases = [
            ("curl/8.7.1", None, None),
            (
                "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
                Some("Chrome"),
                Some("macOS"),
            ),
            (
                "Mozilla/5.0 (X11; Linux x86_64; rv:133.0) Gecko/20100101 Firefox/133.0",
                Some("Firefox"),
                Some("Linux"),
            ),
            ("immich-android/1.2.3", None, Some("android")),
            ("Dart/3.5 (dart:io)", None, None),
            (
                "Mozilla/5.0 (iPhone; CPU iPhone OS 17_5 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.5 Mobile/15E148 Safari/604.1",
                Some("Mobile Safari"),
                Some("iOS"),
            ),
            (
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 Edg/131.0.0.0",
                Some("Edge"),
                Some("Windows"),
            ),
            (
                "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Mobile Safari/537.36",
                Some("Mobile Chrome"),
                Some("Android"),
            ),
            ("", None, None),
        ];
        for (user_agent, browser, os) in cases {
            assert_eq!(
                browser_name(user_agent).as_deref(),
                browser,
                "browser {user_agent}"
            );
            assert_eq!(os_name(user_agent).as_deref(), os, "os {user_agent}");
        }
    }

    #[test]
    fn falls_back_to_headers() {
        let mut headers = HeaderMap::new();
        headers.insert(
            "user-agent",
            http::HeaderValue::from_static("immich-ios/1.140.0"),
        );
        headers.insert("devicemodel", http::HeaderValue::from_static("iPhone15,2"));
        headers.insert("devicetype", http::HeaderValue::from_static("iOS"));
        assert_eq!(
            get_user_agent_details(&headers),
            UserAgentDetails {
                device_type: "iPhone15,2".into(),
                device_os: "iOS".into(),
                app_version: Some("1.140.0".into()),
            }
        );
    }

    #[test]
    fn every_ported_regex_compiles() {
        let raw: RawTables =
            serde_json::from_str(include_str!("user_agent_regexes.json")).expect("tables");
        let failures: Vec<String> = [raw.browser, raw.os, raw.device]
            .into_iter()
            .flatten()
            .flat_map(|group| group.patterns)
            .filter_map(|pattern| {
                compile(&pattern)
                    .err()
                    .map(|error| format!("{pattern}: {error}"))
            })
            .collect();
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    #[test]
    fn character_classes_are_ascii_like_javascript() {
        let word = compile(r"^[\w\.]+\d$").expect("pattern");
        assert!(word.is_match("v1.2").expect("match"));
        assert!(!word.is_match("é2").expect("match"));
        assert!(!word.is_match("v٣").expect("match"));
    }

    #[test]
    fn matches_ua_parser_js_corpus() {
        let mut failures = Vec::new();
        for line in include_str!("user_agent_corpus.jsonl").lines() {
            let row: Vec<Option<String>> = serde_json::from_str(line).expect("corpus row");
            let user_agent = row[0].clone().unwrap_or_default();
            let actual = [
                browser_name(&user_agent),
                device_type(&user_agent),
                os_name(&user_agent),
            ];
            if actual[..] != row[1..] {
                failures.push(format!(
                    "{user_agent}\n  node: {:?}\n  rust: {actual:?}",
                    &row[1..]
                ));
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }
}
