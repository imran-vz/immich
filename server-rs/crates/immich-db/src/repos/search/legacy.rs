use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::params::{Params, literal};
use super::{AssetQuery, tokenize_for_search};
use crate::repos::fragments::{self, FaceOptions};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VisibilityOption {
    NotLocked,
    Is(&'static str),
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct AssetSearchOptions {
    pub id: Option<Uuid>,
    pub checksum: Option<Vec<u8>>,
    pub library_id: Option<Uuid>,
    pub user_ids: Option<Vec<Uuid>>,
    pub viewing_user_id: Option<Uuid>,
    pub is_encoded: Option<bool>,
    pub is_favorite: Option<bool>,
    pub is_motion: Option<bool>,
    pub is_offline: Option<bool>,
    pub is_not_in_album: Option<bool>,
    pub asset_type: Option<&'static str>,
    pub visibility: Option<VisibilityOption>,
    pub with_deleted: bool,
    pub with_exif: bool,
    pub with_stacked: Option<bool>,
    pub with_people: bool,
    pub created_before: Option<DateTime<Utc>>,
    pub created_after: Option<DateTime<Utc>>,
    pub taken_before: Option<DateTime<Utc>>,
    pub taken_after: Option<DateTime<Utc>>,
    pub trashed_before: Option<DateTime<Utc>>,
    pub trashed_after: Option<DateTime<Utc>>,
    pub updated_before: Option<DateTime<Utc>>,
    pub updated_after: Option<DateTime<Utc>>,
    pub encoded_video_path: Option<String>,
    pub original_file_name: Option<String>,
    pub original_path: Option<String>,
    pub city: Option<Option<String>>,
    pub state: Option<Option<String>>,
    pub country: Option<Option<String>>,
    pub make: Option<Option<String>>,
    pub model: Option<Option<String>>,
    pub lens_model: Option<Option<String>>,
    pub rating: Option<Option<i64>>,
    pub description: Option<String>,
    pub person_ids: Option<Vec<Uuid>>,
    pub tag_ids: Option<Option<Vec<Uuid>>>,
    pub album_ids: Option<Vec<Uuid>>,
    pub ocr: Option<String>,
}

fn non_empty(value: Option<&String>) -> Option<&String> {
    value.filter(|text| !text.is_empty())
}

fn count(ids: &[Uuid]) -> i64 {
    i64::try_from(ids.len()).unwrap_or(i64::MAX)
}

fn exif_condition<T>(
    query: &mut AssetQuery,
    column: &str,
    value: Option<&Option<T>>,
    bind: impl FnOnce(&mut Params, &T) -> String,
) {
    let Some(value) = value else {
        return;
    };
    query.join(fragments::EXIF_INNER_JOIN);
    match value {
        None => query
            .wheres
            .push(format!(r#""asset_exif"."{column}" is null"#)),
        Some(value) => {
            let value = bind(&mut query.params, value);
            query
                .wheres
                .push(format!(r#""asset_exif"."{column}" = {value}"#));
        }
    }
}

fn date_condition(
    query: &mut AssetQuery,
    column: &str,
    operator: &str,
    value: Option<DateTime<Utc>>,
) {
    if let Some(value) = value {
        let value = query.params.bind(value);
        query
            .wheres
            .push(format!(r#""asset"."{column}" {operator} {value}"#));
    }
}

pub fn search_asset_builder(options: &AssetSearchOptions) -> AssetQuery {
    let with_deleted = options.with_deleted
        || options.trashed_after.is_some()
        || options.trashed_before.is_some()
        || options.is_offline == Some(true);
    let mut query = AssetQuery::default();

    match &options.visibility {
        Some(VisibilityOption::NotLocked) => query
            .wheres
            .push(r#""asset"."visibility" != 'locked'"#.to_owned()),
        Some(VisibilityOption::Is(value)) => query
            .wheres
            .push(format!(r#""asset"."visibility" = {}"#, literal(value))),
        None => {}
    }
    if let Some(viewer) = options.viewing_user_id {
        let viewer = query.params.bind(viewer);
        query.wheres.push(format!(
            r#"("asset"."visibility" != 'locked' or "asset"."ownerId" = {viewer})"#
        ));
    }
    if let Some(album_ids) = options.album_ids.as_ref().filter(|ids| !ids.is_empty()) {
        let ids = query.params.bind(album_ids.clone());
        let total = query.params.bind(count(album_ids));
        query.join(fragments::in_albums(&ids, &total));
    }
    match &options.tag_ids {
        Some(Some(tag_ids)) if !tag_ids.is_empty() => {
            let ids = query.params.bind(tag_ids.clone());
            let total = query.params.bind(count(tag_ids));
            query.join(fragments::has_tags(&ids, &total));
        }
        Some(None) => query.wheres.push(
            r#"not exists (select from "tag_asset" where "assetId" = "asset"."id")"#.to_owned(),
        ),
        _ => {}
    }
    if let Some(person_ids) = options.person_ids.as_ref().filter(|ids| !ids.is_empty()) {
        let ids = query.params.bind(person_ids.clone());
        let total = query.params.bind(count(person_ids));
        query.join(fragments::has_people(&ids, &total));
    }
    date_condition(&mut query, "createdAt", "<=", options.created_before);
    date_condition(&mut query, "createdAt", ">=", options.created_after);
    date_condition(&mut query, "updatedAt", "<=", options.updated_before);
    date_condition(&mut query, "updatedAt", ">=", options.updated_after);
    date_condition(&mut query, "deletedAt", "<=", options.trashed_before);
    date_condition(&mut query, "deletedAt", ">=", options.trashed_after);
    date_condition(&mut query, "fileCreatedAt", "<=", options.taken_before);
    date_condition(&mut query, "fileCreatedAt", ">=", options.taken_after);

    let text = |params: &mut Params, value: &String| params.bind(value.clone());
    exif_condition(&mut query, "city", options.city.as_ref(), text);
    exif_condition(&mut query, "state", options.state.as_ref(), text);
    exif_condition(&mut query, "country", options.country.as_ref(), text);
    exif_condition(&mut query, "make", options.make.as_ref(), text);
    exif_condition(&mut query, "model", options.model.as_ref(), text);
    exif_condition(&mut query, "lensModel", options.lens_model.as_ref(), text);
    exif_condition(
        &mut query,
        "rating",
        options.rating.as_ref(),
        |params, value: &i64| params.bind(*value),
    );

    if let Some(checksum) = &options.checksum {
        let checksum = query.params.bind(checksum.clone());
        query
            .wheres
            .push(format!(r#""asset"."checksum" = {checksum}"#));
    }
    if let Some(id) = options.id {
        let id = query.params.bind(id);
        query.wheres.push(format!(r#""asset"."id" = {id}::uuid"#));
    }
    if let Some(library_id) = options.library_id {
        let library_id = query.params.bind(library_id);
        query
            .wheres
            .push(format!(r#""asset"."libraryId" = {library_id}::uuid"#));
    }
    if let Some(user_ids) = &options.user_ids {
        let ids = query.params.bind(user_ids.clone());
        query
            .wheres
            .push(format!(r#""asset"."ownerId" = any({ids}::uuid[])"#));
    }
    if let Some(path) = non_empty(options.encoded_video_path.as_ref()) {
        query.join(
            r#"inner join "asset_file" on "asset"."id" = "asset_file"."assetId" and "asset_file"."type" = 'encoded_video' and "asset_file"."isEdited" = false"#,
        );
        let path = query.params.bind(path.clone());
        query
            .wheres
            .push(format!(r#""asset_file"."path" = {path}"#));
    }
    if let Some(path) = non_empty(options.original_path.as_ref()) {
        let path = query.params.bind(path.clone());
        query.wheres.push(format!(
            r#"f_unaccent(asset."originalPath") collate "default" ilike '%' || f_unaccent({path}) || '%'"#
        ));
    }
    if let Some(name) = non_empty(options.original_file_name.as_ref()) {
        let name = query.params.bind(name.clone());
        query.wheres.push(format!(
            r#"f_unaccent(asset."originalFileName") ilike '%' || f_unaccent({name}) || '%'"#
        ));
    }
    if let Some(description) = non_empty(options.description.as_ref()) {
        query.join(fragments::EXIF_INNER_JOIN);
        let description = query.params.bind(description.clone());
        query.wheres.push(format!(
            r#"f_unaccent(asset_exif.description) ilike '%' || f_unaccent({description}) || '%'"#
        ));
    }
    if let Some(ocr) = non_empty(options.ocr.as_ref()) {
        query.join(r#"inner join "ocr_search" on "asset"."id" = "ocr_search"."assetId""#);
        let tokens = query.params.bind(tokenize_for_search(ocr).join(" "));
        query.wheres.push(format!(
            r#"f_unaccent(ocr_search.text) %>> f_unaccent({tokens})"#
        ));
    }
    if let Some(asset_type) = options.asset_type {
        query
            .wheres
            .push(format!(r#""asset"."type" = {}"#, literal(asset_type)));
    }
    if let Some(value) = options.is_favorite {
        let value = query.params.bind(value);
        query
            .wheres
            .push(format!(r#""asset"."isFavorite" = {value}"#));
    }
    if let Some(value) = options.is_offline {
        let value = query.params.bind(value);
        query
            .wheres
            .push(format!(r#""asset"."isOffline" = {value}"#));
    }
    if let Some(encoded) = options.is_encoded {
        let exists = r#"exists (select from "asset_file" where "assetId" = "asset"."id" and "type" = 'encoded_video')"#;
        query.wheres.push(if encoded {
            exists.to_owned()
        } else {
            format!("not {exists}")
        });
    }
    match options.is_motion {
        Some(true) => query
            .wheres
            .push(r#""asset"."livePhotoVideoId" is not null"#.to_owned()),
        Some(false) => query
            .wheres
            .push(r#""asset"."livePhotoVideoId" is null"#.to_owned()),
        None => {}
    }
    let has_album_filter = options
        .album_ids
        .as_ref()
        .is_some_and(|ids| !ids.is_empty());
    if options.is_not_in_album == Some(true) && !has_album_filter {
        query.wheres.push(
            r#"not exists (select from "album_asset" where "assetId" = "asset"."id")"#.to_owned(),
        );
    }
    if options.with_stacked == Some(false) {
        query.wheres.push(r#""asset"."stackId" is null"#.to_owned());
    }
    if options.with_exif {
        query.join(fragments::EXIF_INNER_JOIN);
        query.selects.push(fragments::exif_inner_select());
    }
    if options.with_people {
        let viewer = options
            .viewing_user_id
            .map(|viewer| query.params.bind(viewer));
        query.selects.push(fragments::faces_and_people(
            viewer.as_deref(),
            FaceOptions::default(),
        ));
    }
    if !with_deleted {
        query
            .wheres
            .push(r#""asset"."deletedAt" is null"#.to_owned());
    }
    query
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deduplicates_exif_join() {
        let options = AssetSearchOptions {
            city: Some(Some("Paris".to_owned())),
            make: Some(None),
            with_exif: true,
            ..AssetSearchOptions::default()
        };
        let query = search_asset_builder(&options);
        assert_eq!(query.joins, vec![fragments::EXIF_INNER_JOIN.to_owned()]);
        assert!(
            query
                .wheres
                .contains(&r#""asset_exif"."make" is null"#.to_owned())
        );
        assert!(
            query
                .wheres
                .contains(&r#""asset"."deletedAt" is null"#.to_owned())
        );
    }

    #[test]
    fn trashed_filters_include_deleted() {
        let options = AssetSearchOptions {
            trashed_after: Some(Utc::now()),
            ..AssetSearchOptions::default()
        };
        let query = search_asset_builder(&options);
        assert!(
            !query
                .wheres
                .iter()
                .any(|w| w.contains("deletedAt\" is null"))
        );
    }

    #[test]
    fn null_tags_means_untagged() {
        let options = AssetSearchOptions {
            tag_ids: Some(None),
            ..AssetSearchOptions::default()
        };
        let query = search_asset_builder(&options);
        assert!(query.wheres[0].starts_with("not exists"));
    }

    #[test]
    fn not_in_album_ignored_with_albums() {
        let options = AssetSearchOptions {
            is_not_in_album: Some(true),
            album_ids: Some(vec![Uuid::nil()]),
            ..AssetSearchOptions::default()
        };
        let query = search_asset_builder(&options);
        assert!(!query.wheres.iter().any(|w| w.contains("album_asset")));
        assert_eq!(query.joins.len(), 1);
    }
}
