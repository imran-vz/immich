use serde_json::Value;

use super::*;

fn field(data: &Value, key: &str) -> String {
    data.get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

fn optional(data: &Value, key: &str) -> Option<String> {
    data.get(key).and_then(Value::as_str).map(str::to_owned)
}

fn template_for(request: &Value) -> Option<EmailTemplate> {
    let data = request.get("data")?;
    let base_url = field(data, "baseUrl");
    Some(match request.get("template")?.as_str()? {
        "test" => EmailTemplate::Test {
            base_url,
            display_name: field(data, "displayName"),
        },
        "welcome" => EmailTemplate::Welcome {
            base_url,
            display_name: field(data, "displayName"),
            username: field(data, "username"),
            password: optional(data, "password"),
        },
        "album-invite" => EmailTemplate::AlbumInvite {
            base_url,
            album_id: field(data, "albumId"),
            album_name: field(data, "albumName"),
            sender_name: field(data, "senderName"),
            recipient_name: field(data, "recipientName"),
            cid: optional(data, "cid"),
        },
        "album-update" => EmailTemplate::AlbumUpdate {
            base_url,
            album_id: field(data, "albumId"),
            album_name: field(data, "albumName"),
            recipient_name: field(data, "recipientName"),
            cid: optional(data, "cid"),
        },
        _ => return None,
    })
}

fn first_difference(left: &str, right: &str) -> String {
    let index = left
        .char_indices()
        .zip(right.chars())
        .find(|((_, a), b)| a != b)
        .map_or(left.len().min(right.len()), |((index, _), _)| index);
    let start = index.saturating_sub(80);
    let start = (0..=start)
        .rev()
        .find(|i| left.is_char_boundary(*i) && right.is_char_boundary(*i))
        .unwrap_or(0);
    let end_left = (index + 80..=left.len())
        .find(|i| left.is_char_boundary(*i))
        .unwrap_or(left.len());
    let end_right = (index + 80..=right.len())
        .find(|i| right.is_char_boundary(*i))
        .unwrap_or(right.len());
    format!(
        "at byte {index}\n rust: {:?}\n node: {:?}",
        &left[start..end_left.min(left.len())],
        &right[start..end_right.min(right.len())]
    )
}

#[test]
fn templates_match_react_email_output() {
    let fixtures: Value =
        serde_json::from_str(include_str!("testdata/node-render.json")).unwrap_or(Value::Null);
    let cases = fixtures.as_object().cloned().unwrap_or_default();
    assert!(cases.len() >= 20);
    let mut failures = Vec::new();
    for (name, case) in cases {
        let request = &case["request"];
        let Some(template) = template_for(request) else {
            failures.push(format!("{name}: unknown template"));
            continue;
        };
        let custom = request["customTemplate"].as_str().unwrap_or_default();
        let rendered = match template.render(custom) {
            Ok(rendered) => rendered,
            Err(error) => {
                failures.push(format!("{name}: {error}"));
                continue;
            }
        };
        let html = case["html"].as_str().unwrap_or_default();
        let text = case["text"].as_str().unwrap_or_default();
        if rendered.html != html {
            failures.push(format!(
                "{name} html {}",
                first_difference(&rendered.html, html)
            ));
        }
        if rendered.text != text {
            failures.push(format!(
                "{name} text {}",
                first_difference(&rendered.text, text)
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn replaces_template_tags_like_node() {
    let variables = [("a", Some("x<y")), ("b", None), ("c", Some(""))];
    assert_eq!(
        replace_template_tags("{a} {b} {c} {{a}} {a\n} {}", &variables, true),
        "x&lt;y {b} {c} {{a}} {a\n} {}"
    );
    assert_eq!(template_preview("<b>{a}</b>", &variables), "x");
}
