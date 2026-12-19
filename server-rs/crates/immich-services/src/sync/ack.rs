#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncAck {
    pub r#type: String,
    pub update_id: Option<String>,
    pub extra_id: Option<String>,
}

pub fn from_ack(ack: &str) -> SyncAck {
    let mut parts = ack.split('|');
    SyncAck {
        r#type: parts.next().unwrap_or_default().to_owned(),
        update_id: parts.next().map(str::to_owned),
        extra_id: parts.next().map(str::to_owned),
    }
}

pub fn to_ack(r#type: &str, update_id: &str, extra_id: Option<&str>) -> String {
    match extra_id {
        Some(extra) => format!("{type}|{update_id}|{extra}"),
        None => format!("{type}|{update_id}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_like_js_split_with_limit() {
        assert_eq!(
            from_ack("AssetV2|a|b|c"),
            SyncAck {
                r#type: "AssetV2".to_owned(),
                update_id: Some("a".to_owned()),
                extra_id: Some("b".to_owned()),
            }
        );
        assert_eq!(
            from_ack("AssetV2"),
            SyncAck {
                r#type: "AssetV2".to_owned(),
                update_id: None,
                extra_id: None,
            }
        );
        assert_eq!(from_ack("").r#type, "");
    }

    #[test]
    fn formats_acks() {
        assert_eq!(to_ack("A", "1", None), "A|1");
        assert_eq!(to_ack("A", "1", Some("complete")), "A|1|complete");
    }
}
