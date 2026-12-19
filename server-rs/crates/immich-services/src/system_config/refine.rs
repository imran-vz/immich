use std::collections::HashSet;
use std::sync::LazyLock;

use immich_openapi::zod::{custom_issue, url_like};
use immich_openapi::{IssueCode, ValidationIssue};
use regex::Regex;
use serde_json::Value;
use url::Url;

use super::cron::cron_issue_message;
use super::fields::{CONFIG_FIELDS, Extra, get_path};

static DOMAIN: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^([a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?\.)+[a-zA-Z]{2,63}$").ok()
});

pub const PASSKEY_DOMAIN_LISTED: &str =
    "The passkey domain is always allowed and must not be listed as an additional domain";

fn at(path: &[String], tail: &[String]) -> Vec<String> {
    path.iter().chain(tail).cloned().collect()
}

fn invalid_url(path: &[String]) -> ValidationIssue {
    let mut issue = ValidationIssue::new(IssueCode::InvalidFormat, path.to_vec(), "Invalid URL");
    issue.format = Some("url".to_owned());
    issue
}

fn is_domain(hostname: &str) -> bool {
    (1..=253).contains(&hostname.len())
        && DOMAIN
            .as_ref()
            .is_some_and(|regex| regex.is_match(hostname))
}

fn strip_tab_and_newline(text: &str) -> String {
    text.chars()
        .filter(|c| !matches!(c, '\t' | '\n' | '\r'))
        .collect()
}

fn parse_url(text: &str) -> Option<Url> {
    Url::parse(&strip_tab_and_newline(text.trim())).ok()
}

fn origin(text: &str) -> Option<String> {
    parse_url(text).map(|url| url.origin().ascii_serialization())
}

fn https_domain_issues(text: &str, label: &str, path: &[String]) -> Vec<ValidationIssue> {
    let mut issues = Vec::new();
    let Some(url) = parse_url(text) else {
        issues.push(invalid_url(path));
        return issues;
    };
    if !url.host_str().is_some_and(is_domain) {
        issues.push(invalid_url(path));
    }
    if url.scheme() != "https" {
        issues.push(invalid_url(path));
    }
    if url.as_str() != format!("{}/", url.origin().ascii_serialization()) {
        issues.push(custom_issue(
            path,
            format!("{label} must not include a path, query, or fragment"),
        ));
    }
    issues
}

pub fn field_issues(extra: Extra, value: &Value, path: &[String]) -> Vec<ValidationIssue> {
    match (extra, value) {
        (Extra::Cron, Value::String(text)) => cron_issue_message(text)
            .map(|message| vec![custom_issue(path, message)])
            .unwrap_or_default(),
        (Extra::EmptyOrUrl(message), Value::String(text)) => {
            if text.is_empty() || url_like(text) {
                Vec::new()
            } else {
                vec![custom_issue(path, message)]
            }
        }
        (Extra::HttpsDomain(label), Value::String(text)) => https_domain_issues(text, label, path),
        (Extra::HttpsDomains(label), Value::Array(items)) => {
            let mut issues = Vec::new();
            for (index, item) in items.iter().enumerate() {
                if let Value::String(text) = item {
                    issues.extend(https_domain_issues(
                        text,
                        label,
                        &at(path, &[index.to_string()]),
                    ));
                }
            }
            let origins: Option<Vec<String>> = items
                .iter()
                .map(|item| item.as_str().and_then(origin))
                .collect();
            if let Some(origins) = origins {
                let unique: HashSet<&String> = origins.iter().collect();
                if unique.len() != origins.len() {
                    issues.push(custom_issue(path, "Duplicate domain"));
                }
            }
            issues
        }
        _ => Vec::new(),
    }
}

fn passkey_issues(config: &Value) -> Vec<ValidationIssue> {
    let domain = get_path(config, "passkey.domain")
        .and_then(Value::as_str)
        .and_then(origin);
    let Some(domain) = domain else {
        return Vec::new();
    };
    let listed = get_path(config, "passkey.additionalDomains")
        .and_then(Value::as_array)
        .is_some_and(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .filter_map(origin)
                .any(|candidate| candidate == domain)
        });
    if listed {
        vec![custom_issue(&["passkey".to_owned()], PASSKEY_DOMAIN_LISTED)]
    } else {
        Vec::new()
    }
}

pub fn uncovered_issues(config: &Value) -> Vec<ValidationIssue> {
    let mut issues = Vec::new();
    for spec in CONFIG_FIELDS {
        let covered = match spec.extra {
            Extra::Cron | Extra::HttpsDomain(_) | Extra::HttpsDomains(_) => false,
            Extra::EmptyOrUrl(_) => spec.key != "server.externalDomain",
            Extra::None => true,
        };
        if covered {
            continue;
        }
        if let Some(value) = get_path(config, spec.key) {
            let path: Vec<String> = spec.key.split('.').map(str::to_owned).collect();
            issues.extend(field_issues(spec.extra, value, &path));
        }
    }
    issues.extend(passkey_issues(config));
    issues
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn messages(issues: &[ValidationIssue]) -> Vec<String> {
        issues
            .iter()
            .map(|issue| format!("{}: {}", issue.path.join("."), issue.message))
            .collect()
    }

    #[test]
    fn passkey_rules() {
        let config = json!({
            "passkey": {
                "enabled": true,
                "domain": "https://immich.example",
                "additionalDomains": ["https://immich.example", "http://other.example/path", "https://a.example", "https://a.example/"]
            }
        });
        assert_eq!(
            messages(&uncovered_issues(&config)),
            vec![
                "passkey.additionalDomains.1: Invalid URL".to_owned(),
                "passkey.additionalDomains.1: Additional domain must not include a path, query, or fragment".to_owned(),
                "passkey.additionalDomains: Duplicate domain".to_owned(),
                format!("passkey: {PASSKEY_DOMAIN_LISTED}"),
            ]
        );
    }

    #[test]
    fn cron_and_external_domain() {
        let config = json!({
            "library": { "scan": { "cronExpression": "foo" } },
            "server": { "externalDomain": "example.com" }
        });
        assert_eq!(
            messages(&uncovered_issues(&config)),
            vec![
                "library.scan.cronExpression: Invalid cron expression. Unknown alias: foo"
                    .to_owned(),
                "server.externalDomain: External domain must be an empty string or a valid URL"
                    .to_owned(),
            ]
        );
    }
}
