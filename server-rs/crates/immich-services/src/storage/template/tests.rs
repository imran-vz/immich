use super::*;

#[test]
fn escape_matches_handlebars_js() {
    assert_eq!(
        escape_expression("a&b<c>\"d'e`f=g"),
        "a&amp;b&lt;c&gt;&quot;d&#x27;e&#x60;f&#x3D;g"
    );
}

#[test]
fn example_preview() {
    assert_eq!(
        render_example_in("{{y}}/{{y}}-{{MM}}-{{dd}}/{{filename}}", &chrono::Utc).as_deref(),
        Ok("2022/2022-02-03/IMAGE_56437")
    );
    assert_eq!(
        render_example_in(
            "{{#if album}}{{album-startDate-y}}/{{album}}{{else}}{{y}}/Other/{{MM}}{{/if}}/{{filename}}",
            &chrono::Utc
        )
        .as_deref(),
        Ok("2021/Album Name/IMAGE_56437")
    );
    assert!(render_example_in("{{nope}}", &chrono::Utc).is_err());
    assert!(render_example_in("{{y", &chrono::Utc).is_err());
}

mod golden {
    use std::collections::{HashMap, HashSet};

    use chrono::{DateTime, Utc};
    use chrono_tz::Tz;
    use serde::Deserialize;
    use serde_json::Value;

    use super::super::*;
    use crate::storage::StorageCore;

    const GOLDEN: &str = include_str!("../golden/template.json");

    const KNOWN_DIVERGENT: &[&str] = &[
        "{{../y}}",
        "{{y}}}",
        "{{this}}",
        "{{^album}}none{{/album}}/{{filename}}",
    ];

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Golden {
        media_location: String,
        templates: Vec<String>,
        metas: Vec<Value>,
        cases: Vec<Case>,
        expected: HashMap<String, HashMap<String, Option<String>>>,
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Case {
        id: u64,
        kind: String,
        template: usize,
        #[serde(default)]
        meta: Vec<usize>,
        asset: Option<GoldenAsset>,
        still: Option<GoldenAsset>,
        filename: Option<String>,
        storage_label: Option<String>,
        album: Option<GoldenAlbum>,
        #[serde(default)]
        existing: Vec<String>,
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct GoldenAsset {
        id: String,
        owner_id: String,
        #[serde(rename = "type")]
        asset_type: String,
        original_path: String,
        file_created_at: DateTime<Utc>,
        make: Option<String>,
        model: Option<String>,
        lens_model: Option<String>,
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct GoldenAlbum {
        name: String,
        start_date: Option<DateTime<Utc>>,
        end_date: Option<DateTime<Utc>>,
    }

    impl GoldenAsset {
        fn as_template(&self) -> TemplateAsset<'_> {
            TemplateAsset {
                id: &self.id,
                owner_id: &self.owner_id,
                asset_type: &self.asset_type,
                original_path: &self.original_path,
                file_created_at: self.file_created_at,
                make: self.make.as_deref(),
                model: self.model.as_deref(),
                lens_model: self.lens_model.as_deref(),
            }
        }
    }

    fn text(golden: &Golden, case: &Case, index: usize) -> Option<String> {
        let value = golden.metas.get(*case.meta.get(index)?)?;
        value.as_str().map(str::to_owned)
    }

    fn date(golden: &Golden, case: &Case, index: usize) -> Option<DateTime<Utc>> {
        text(golden, case, index)?.parse().ok()
    }

    fn render_case(golden: &Golden, case: &Case, zone: &Tz) -> Option<String> {
        let template = StorageTemplate::compile(&golden.templates[case.template]);
        let id = text(golden, case, 0).unwrap_or_default();
        let asset_type = text(golden, case, 1).unwrap_or_default();
        let filename = text(golden, case, 3).unwrap_or_default();
        let extension = text(golden, case, 4).unwrap_or_default();
        let album_name = text(golden, case, 5);
        let make = text(golden, case, 8);
        let model = text(golden, case, 9);
        let lens_model = text(golden, case, 10);
        let metadata = RenderMetadata {
            asset_id: &id,
            is_image: asset_type == "IMAGE",
            file_created_at: date(golden, case, 2)?.with_timezone(zone),
            filename: &filename,
            extension: &extension,
            album_name: album_name.as_deref(),
            album_start_date: date(golden, case, 6).map(|date| date.with_timezone(zone)),
            album_end_date: date(golden, case, 7).map(|date| date.with_timezone(zone)),
            make: make.as_deref(),
            model: model.as_deref(),
            lens_model: lens_model.as_deref(),
        };
        template.render(&metadata).ok()
    }

    async fn path_case(golden: &Golden, case: &Case, zone: &Tz) -> Option<String> {
        let template = StorageTemplate::compile(&golden.templates[case.template]);
        let core = StorageCore::new(&golden.media_location);
        let asset = case.asset.as_ref()?.as_template();
        let still = case.still.as_ref().map(GoldenAsset::as_template);
        let mut album = AlbumInfo::default();
        if template.needs_album
            && let Some(source) = &case.album
        {
            album.name = Some(source.name.clone()).filter(|name| !name.is_empty());
            if template.needs_album_metadata {
                album.start_date = source.start_date;
                album.end_date = source.end_date;
            }
        }
        let input = TemplateInput {
            asset: &asset,
            still_photo: still.as_ref().unwrap_or(&asset),
            storage_label: case.storage_label.as_deref(),
            filename: case.filename.as_deref().unwrap_or_default(),
            album: &album,
        };
        let existing: HashSet<String> = case.existing.iter().cloned().collect();
        Some(match plan_template_path(&core, &template, &input, zone) {
            Ok(TemplateTarget::Candidate {
                full_path,
                extension,
            }) => {
                resolve_destination(&full_path, &extension, |path| {
                    let found = existing.contains(&path);
                    async move { found }
                })
                .await
            }
            Ok(TemplateTarget::Keep) | Err(_) => asset.original_path.to_owned(),
        })
    }

    #[tokio::test]
    async fn matches_node_corpus() {
        let Ok(golden) = serde_json::from_str::<Golden>(GOLDEN) else {
            panic!("golden corpus does not parse");
        };
        let base = &golden.expected["UTC"];
        let mut failures = Vec::new();
        let mut checked = 0usize;
        for (zone_name, overrides) in &golden.expected {
            let Ok(zone) = zone_name.parse::<Tz>() else {
                panic!("unknown zone {zone_name}");
            };
            for case in &golden.cases {
                if KNOWN_DIVERGENT.contains(&golden.templates[case.template].as_str()) {
                    continue;
                }
                let key = case.id.to_string();
                let expected = if zone_name == "UTC" {
                    base.get(&key)
                } else {
                    overrides.get(&key).or_else(|| base.get(&key))
                };
                let Some(expected) = expected else {
                    continue;
                };
                let actual = match case.kind.as_str() {
                    "example" => render_example_in(&golden.templates[case.template], &zone).ok(),
                    "render" => render_case(&golden, case, &zone),
                    _ => path_case(&golden, case, &zone).await,
                };
                checked += 1;
                if &actual != expected {
                    failures.push(format!(
                        "[{zone_name}] #{} {} {:?}: node={expected:?} rust={actual:?}",
                        case.id, case.kind, golden.templates[case.template]
                    ));
                }
            }
        }
        assert!(checked > 10_000, "only {checked} cases checked");
        let mut by_template: std::collections::BTreeMap<String, (usize, String)> =
            std::collections::BTreeMap::new();
        for failure in &failures {
            let key = failure
                .split_once(' ')
                .map(|(_, rest)| rest.split_once(' ').map_or(rest, |(_, r)| r))
                .unwrap_or_default()
                .split(": node=")
                .next()
                .unwrap_or_default()
                .to_owned();
            let entry = by_template.entry(key).or_insert((0, failure.clone()));
            entry.0 += 1;
        }
        assert!(
            failures.is_empty(),
            "{} of {checked} mismatches:\n{}",
            failures.len(),
            by_template
                .values()
                .map(|(count, example)| format!("{count}x {example}"))
                .collect::<Vec<_>>()
                .join("\n")
        );
    }
}
