use std::fmt::Write as _;

pub const VISIBILITY_ARCHIVE: &str = "archive";
pub const VISIBILITY_TIMELINE: &str = "timeline";
pub const VISIBILITY_HIDDEN: &str = "hidden";
pub const VISIBILITY_LOCKED: &str = "locked";

pub const STATUS_ACTIVE: &str = "active";
pub const STATUS_TRASHED: &str = "trashed";
pub const STATUS_DELETED: &str = "deleted";

pub const FILE_TYPE_ENCODED_VIDEO: &str = "encoded_video";
pub const FILE_TYPE_FULLSIZE: &str = "fullsize";
pub const FILE_TYPE_PREVIEW: &str = "preview";
pub const FILE_TYPE_THUMBNAIL: &str = "thumbnail";
pub const FILE_TYPE_SIDECAR: &str = "sidecar";

pub const DEFAULT_VISIBILITY: &str = r#""asset"."visibility" in ('archive', 'timeline')"#;

pub const EXIF_JOIN: &str = r#"left join "asset_exif" on "asset"."id" = "asset_exif"."assetId""#;

pub const EXIF_SELECT: &str = r#"to_json("asset_exif") as "exifInfo""#;

pub const EXIF_INNER_JOIN: &str =
    r#"inner join "asset_exif" on "asset"."id" = "asset_exif"."assetId""#;

pub const EXIF_COLUMNS: &str = r#""asset_exif"."assetId",
          "asset_exif"."autoStackId",
          "asset_exif"."bitsPerSample",
          "asset_exif"."city",
          "asset_exif"."colorspace",
          "asset_exif"."country",
          "asset_exif"."dateTimeOriginal",
          "asset_exif"."description",
          "asset_exif"."exifImageHeight",
          "asset_exif"."exifImageWidth",
          "asset_exif"."exposureTime",
          "asset_exif"."fileSizeInByte",
          "asset_exif"."fNumber",
          "asset_exif"."focalLength",
          "asset_exif"."fps",
          "asset_exif"."iso",
          "asset_exif"."latitude",
          "asset_exif"."lensModel",
          "asset_exif"."livePhotoCID",
          "asset_exif"."longitude",
          "asset_exif"."make",
          "asset_exif"."model",
          "asset_exif"."modifyDate",
          "asset_exif"."orientation",
          "asset_exif"."profileDescription",
          "asset_exif"."projectionType",
          "asset_exif"."rating",
          "asset_exif"."state",
          "asset_exif"."tags",
          "asset_exif"."timeZone""#;

pub fn exif_inner_select() -> String {
    format!(
        r#"(
    select
      to_json(obj)
    from
      (
        select
          {EXIF_COLUMNS}
        from
          "asset_exif"
        where
          "asset_exif"."assetId" = "asset"."id"
      ) as obj
  ) as "exifInfo""#
    )
}

pub const ASSET_FILE_COLUMNS: &str = r#""asset_file"."id",
          "asset_file"."path",
          "asset_file"."type",
          "asset_file"."isEdited""#;

pub const ASSET_FILE_THUMBNAIL_COLUMNS: &str = r#""asset_file"."id",
          "asset_file"."path",
          "asset_file"."type",
          "asset_file"."isEdited",
          "asset_file"."isProgressive",
          "asset_file"."isTransparent""#;

pub const USER_COLUMNS: &str = r#""user"."id",
          "user"."name",
          "user"."email",
          "user"."avatarColor",
          "user"."profileImagePath",
          "user"."profileChangedAt""#;

pub const TAG_COLUMNS: &str = r#""tag"."id",
          "tag"."value",
          "tag"."createdAt",
          "tag"."updatedAt",
          "tag"."color",
          "tag"."parentId""#;

pub fn json_array_from(subquery: &str, alias: &str) -> String {
    format!(
        r#"(
    select
      coalesce(json_agg(agg), '[]')
    from
      (
        {subquery}
      ) as agg
  ) as "{alias}""#
    )
}

pub fn json_object_from(subquery: &str, alias: &str) -> String {
    format!(
        r#"(
    select
      to_json(obj)
    from
      (
        {subquery}
      ) as obj
  ) as "{alias}""#
    )
}

#[derive(Debug, Clone, Copy, Default)]
pub struct FaceOptions {
    pub with_hidden: bool,
    pub with_deleted_face: bool,
}

fn face_filters(options: FaceOptions, visible_operator: &str) -> String {
    let mut filters = String::new();
    if !options.with_deleted_face {
        filters.push_str(
            r#"
          and "asset_face"."deletedAt" is null"#,
        );
    }
    if !options.with_hidden {
        let _ = write!(
            filters,
            r#"
          and "asset_face"."isVisible" {visible_operator} true"#
        );
    }
    filters
}

pub fn faces(options: FaceOptions) -> String {
    let filters = face_filters(options, "=");
    json_array_from(
        &format!(
            r#"select
          "asset_face".*
        from
          "asset_face"
        where
          "asset_face"."assetId" = "asset"."id"{filters}"#
        ),
        "faces",
    )
}

pub fn faces_and_people(viewing_user_param: Option<&str>, options: FaceOptions) -> String {
    let owner = match viewing_user_param {
        Some(param) => format!(r#""person"."ownerId" = {param}"#),
        None => r#""person"."ownerId" = "asset"."ownerId""#.to_owned(),
    };
    let filters = face_filters(options, "is");
    json_array_from(
        &format!(
            r#"select
          "asset_face".*,
          "person" as "person"
        from
          "asset_face"
          left join lateral (
            select
              "person".*
            from
              "person"
            where
              "person"."personGroupId" = "asset_face"."personGroupId"
              and {owner}
          ) as "person" on true
        where
          "asset_face"."assetId" = "asset"."id"{filters}"#
        ),
        "faces",
    )
}

pub fn files(file_type: Option<&str>) -> String {
    let filter = file_type
        .map(|value| {
            format!(
                "\n          and \"asset_file\".\"type\" = '{}'",
                escape_literal(value)
            )
        })
        .unwrap_or_default();
    json_array_from(
        &format!(
            r#"select
          {ASSET_FILE_COLUMNS}
        from
          "asset_file"
        where
          "asset_file"."assetId" = "asset"."id"{filter}"#
        ),
        "files",
    )
}

pub fn file_path(file_type: &str, is_edited: bool) -> String {
    format!(
        r#"(
    select
      "asset_file"."path"
    from
      "asset_file"
    where
      "asset_file"."assetId" = "asset"."id"
      and "asset_file"."type" = '{}'
      and "asset_file"."isEdited" = {is_edited}
  )"#,
        escape_literal(file_type)
    )
}

pub fn owner() -> String {
    json_object_from(
        &format!(
            r#"select
          {USER_COLUMNS}
        from
          "user"
        where
          "user"."id" = "asset"."ownerId""#
        ),
        "owner",
    )
}

pub fn library() -> String {
    json_object_from(
        r#"select
          "library".*
        from
          "library"
        where
          "library"."id" = "asset"."libraryId""#,
        "library",
    )
}

pub fn tags() -> String {
    json_array_from(
        &format!(
            r#"select
          {TAG_COLUMNS}
        from
          "tag"
          inner join "tag_asset" on "tag"."id" = "tag_asset"."tagId"
        where
          "asset"."id" = "tag_asset"."assetId""#
        ),
        "tags",
    )
}

pub fn edits() -> String {
    json_array_from(
        r#"select
          "asset_edit"."action",
          "asset_edit"."parameters"
        from
          "asset_edit"
        where
          "asset_edit"."assetId" = "asset"."id"
        order by
          "asset_edit"."sequence" asc"#,
        "edits",
    )
}

pub const SMART_SEARCH_JOIN: &str =
    r#"left join "smart_search" on "asset"."id" = "smart_search"."assetId""#;

pub const SMART_SEARCH_SELECT: &str = r#"(
    select
      to_json(obj)
    from
      (
        select
          "smart_search".*
      ) as obj
  ) as "smartSearch""#;

pub const STACK_JOIN: &str = r#"left join "stack" on "stack"."id" = "asset"."stackId""#;

pub const STACK_SELECT: &str = r#"to_json("stack") as "stack""#;

pub const STACK_WITH_ASSETS_JOIN: &str = r#"left join "stack" on "stack"."id" = "asset"."stackId"
  left join lateral (
    select
      "stack".*,
      array_agg(to_json(stacked) ORDER BY stacked."fileCreatedAt" ASC) as "assets"
    from
      "asset" as "stacked"
    where
      "stacked"."stackId" = "stack"."id"
      and "stacked"."id" != "stack"."primaryAssetId"
      and "stacked"."deletedAt" is null
      and "stacked"."visibility" = 'timeline'
    group by
      "stack"."id"
  ) as "stacked_assets" on "stack"."id" is not null"#;

pub const STACK_WITH_ASSETS_SELECT: &str = r#"to_json("stacked_assets") as "stack""#;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TruncateSize {
    Day,
    #[default]
    Month,
}

pub fn truncated_date(order_by_created_at: bool, size: TruncateSize) -> String {
    let size = match size {
        TruncateSize::Day => "DAY",
        TruncateSize::Month => "MONTH",
    };
    let column = if order_by_created_at {
        r#""asset"."createdAt""#
    } else {
        r#""localDateTime""#
    };
    format!("date_trunc('{size}', {column} AT TIME ZONE 'UTC') AT TIME ZONE 'UTC'")
}

pub fn has_people(person_group_ids_param: &str, count_param: &str) -> String {
    format!(
        r#"inner join (
    select
      "assetId"
    from
      "asset_face"
    where
      "personGroupId" = any({person_group_ids_param}::uuid[])
      and "deletedAt" is null
      and "isVisible" is true
    group by
      "assetId"
    having
      count(distinct "personGroupId") = {count_param}
  ) as "has_people" on "has_people"."assetId" = "asset"."id""#
    )
}

pub fn in_shared_album(user_param: &str, asset_id_ref: &str) -> String {
    format!(
        r#"exists (
    select
      1 as "exists"
    from
      "album_asset"
      inner join "album" on "album"."id" = "album_asset"."albumId"
      and "album"."deletedAt" is null
      inner join "album_user" on "album_user"."albumId" = "album"."id"
      and "album_user"."userId" = {user_param}
    where
      "album_asset"."assetId" = {asset_id_ref}
  )"#
    )
}

pub fn in_albums(album_ids_param: &str, count_param: &str) -> String {
    format!(
        r#"inner join (
    select
      "assetId"
    from
      "album_asset"
    where
      "albumId" = any({album_ids_param}::uuid[])
    group by
      "assetId"
    having
      count(distinct "albumId") = {count_param}
  ) as "has_album" on "has_album"."assetId" = "asset"."id""#
    )
}

pub fn has_tags(tag_ids_param: &str, count_param: &str) -> String {
    format!(
        r#"inner join (
    select
      "assetId"
    from
      "tag_asset"
      inner join "tag_closure" on "tag_asset"."tagId" = "tag_closure"."id_descendant"
    where
      "tag_closure"."id_ancestor" = any({tag_ids_param}::uuid[])
    group by
      "assetId"
    having
      count(distinct "tag_closure"."id_ancestor") >= {count_param}
  ) as "has_tags" on "has_tags"."assetId" = "asset"."id""#
    )
}

pub fn with_tag_id(tag_id_param: &str) -> String {
    format!(
        r#"exists (
    select
    from
      "tag_closure"
      inner join "tag_asset" on "tag_asset"."tagId" = "tag_closure"."id_descendant"
    where
      "tag_asset"."assetId" = "asset"."id"
      and "tag_closure"."id_ancestor" = {tag_id_param}
  )"#
    )
}

pub fn with_coordinates_filter(has_coordinates: bool) -> String {
    let condition = if has_coordinates {
        r#"(
          "asset_exif"."latitude" is not null
          and "asset_exif"."longitude" is not null
        )"#
    } else {
        r#"(
          "asset_exif"."latitude" is null
          or "asset_exif"."longitude" is null
        )"#
    };
    format!(
        r#"exists (
    select
    from
      "asset_exif"
    where
      "asset_exif"."assetId" = "asset"."id"
      and {condition}
  )"#
    )
}

pub const DISTINCT_LOCKED_APPEND: &str = r#"nullif(
    array(
      select distinct
        unnest("asset_exif"."lockedProperties" || {columns})
    ),
    '{}'
  )"#;

pub fn distinct_locked(columns_param: &str) -> String {
    DISTINCT_LOCKED_APPEND.replace("{columns}", columns_param)
}

pub fn escape_literal(value: &str) -> String {
    value.replace('\'', "''")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinct_locked_uses_param() {
        assert!(
            distinct_locked("$3::varchar[]")
                .contains(r#""asset_exif"."lockedProperties" || $3::varchar[]"#)
        );
    }

    #[test]
    fn truncated_date_matches_kysely() {
        assert_eq!(
            truncated_date(false, TruncateSize::Month),
            r#"date_trunc('MONTH', "localDateTime" AT TIME ZONE 'UTC') AT TIME ZONE 'UTC'"#
        );
        assert_eq!(
            truncated_date(true, TruncateSize::Day),
            r#"date_trunc('DAY', "asset"."createdAt" AT TIME ZONE 'UTC') AT TIME ZONE 'UTC'"#
        );
    }

    #[test]
    fn faces_and_people_filters() {
        let sql = faces_and_people(Some("$2"), FaceOptions::default());
        assert!(sql.contains(r#""person"."ownerId" = $2"#));
        assert!(sql.contains(r#""asset_face"."isVisible" is true"#));
        assert!(sql.contains(r#""asset_face"."deletedAt" is null"#));
        let sql = faces_and_people(
            None,
            FaceOptions {
                with_hidden: true,
                with_deleted_face: true,
            },
        );
        assert!(sql.contains(r#""person"."ownerId" = "asset"."ownerId""#));
        assert!(!sql.contains("isVisible"));
    }
}
