use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::postgres::{PgTypeInfo, PgValueRef};
use sqlx::types::Json;
use sqlx::{AssertSqlSafe, PgExecutor, Postgres, QueryBuilder};
use uuid::Uuid;

use super::fragments::{self, FaceOptions};

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PgText(pub String);

impl PgText {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for PgText {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl sqlx::Type<Postgres> for PgText {
    fn type_info() -> PgTypeInfo {
        PgTypeInfo::with_name("text")
    }

    fn compatible(_ty: &PgTypeInfo) -> bool {
        true
    }
}

impl<'r> sqlx::Decode<'r, Postgres> for PgText {
    fn decode(value: PgValueRef<'r>) -> Result<Self, sqlx::error::BoxDynError> {
        Ok(Self(value.as_str()?.to_owned()))
    }
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct AssetRow {
    pub id: Uuid,
    #[sqlx(rename = "ownerId")]
    pub owner_id: Uuid,
    #[sqlx(rename = "type")]
    pub asset_type: PgText,
    #[sqlx(rename = "originalPath")]
    pub original_path: String,
    #[sqlx(rename = "fileCreatedAt")]
    pub file_created_at: DateTime<Utc>,
    #[sqlx(rename = "fileModifiedAt")]
    pub file_modified_at: DateTime<Utc>,
    #[sqlx(rename = "isFavorite")]
    pub is_favorite: bool,
    pub duration: Option<i32>,
    pub checksum: Vec<u8>,
    #[sqlx(rename = "livePhotoVideoId")]
    pub live_photo_video_id: Option<Uuid>,
    #[sqlx(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
    #[sqlx(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    #[sqlx(rename = "originalFileName")]
    pub original_file_name: String,
    pub thumbhash: Option<Vec<u8>>,
    #[sqlx(rename = "isOffline")]
    pub is_offline: bool,
    #[sqlx(rename = "libraryId")]
    pub library_id: Option<Uuid>,
    #[sqlx(rename = "isExternal")]
    pub is_external: bool,
    #[sqlx(rename = "deletedAt")]
    pub deleted_at: Option<DateTime<Utc>>,
    #[sqlx(rename = "localDateTime")]
    pub local_date_time: DateTime<Utc>,
    #[sqlx(rename = "stackId")]
    pub stack_id: Option<Uuid>,
    #[sqlx(rename = "duplicateId")]
    pub duplicate_id: Option<Uuid>,
    pub status: PgText,
    #[sqlx(rename = "updateId")]
    pub update_id: Uuid,
    pub visibility: PgText,
    pub width: Option<i32>,
    pub height: Option<i32>,
    #[sqlx(rename = "isEdited")]
    pub is_edited: bool,
    #[sqlx(rename = "checksumAlgorithm")]
    pub checksum_algorithm: PgText,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ExifJson {
    pub asset_id: Option<Uuid>,
    pub make: Option<String>,
    pub model: Option<String>,
    pub exif_image_width: Option<i64>,
    pub exif_image_height: Option<i64>,
    pub file_size_in_byte: Option<i64>,
    pub orientation: Option<String>,
    pub date_time_original: Option<String>,
    pub modify_date: Option<String>,
    pub lens_model: Option<String>,
    #[serde(rename = "fNumber")]
    pub f_number: Option<f64>,
    pub focal_length: Option<f64>,
    pub iso: Option<i64>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub country: Option<String>,
    pub description: Option<String>,
    pub fps: Option<f64>,
    pub exposure_time: Option<String>,
    #[serde(rename = "livePhotoCID")]
    pub live_photo_cid: Option<String>,
    pub time_zone: Option<String>,
    pub projection_type: Option<String>,
    pub profile_description: Option<String>,
    pub colorspace: Option<String>,
    pub bits_per_sample: Option<i64>,
    pub auto_stack_id: Option<String>,
    pub rating: Option<i64>,
    pub updated_at: Option<String>,
    pub update_id: Option<Uuid>,
    pub locked_properties: Option<Vec<String>>,
    pub tags: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PersonJson {
    pub person_group_id: Uuid,
    pub owner_id: Uuid,
    pub name: String,
    pub thumbnail_path: String,
    pub is_hidden: bool,
    pub birth_date: Option<String>,
    pub face_asset_id: Option<Uuid>,
    pub is_favorite: bool,
    pub color: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub update_id: Option<Uuid>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FaceJson {
    pub id: Uuid,
    pub asset_id: Uuid,
    pub person_group_id: Option<Uuid>,
    pub image_width: i64,
    pub image_height: i64,
    #[serde(rename = "boundingBoxX1")]
    pub bounding_box_x1: i64,
    #[serde(rename = "boundingBoxY1")]
    pub bounding_box_y1: i64,
    #[serde(rename = "boundingBoxX2")]
    pub bounding_box_x2: i64,
    #[serde(rename = "boundingBoxY2")]
    pub bounding_box_y2: i64,
    pub source_type: String,
    pub deleted_at: Option<String>,
    pub updated_at: Option<String>,
    pub is_visible: bool,
    pub owner_id: Option<Uuid>,
    pub asset_visibility: Option<String>,
    pub asset_deleted_at: Option<String>,
    pub person: Option<PersonJson>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct UserJson {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub avatar_color: Option<String>,
    pub profile_image_path: String,
    pub profile_changed_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TagJson {
    pub id: Uuid,
    pub value: String,
    pub created_at: String,
    pub updated_at: String,
    pub color: Option<String>,
    pub parent_id: Option<Uuid>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct StackJson {
    pub id: Uuid,
    pub primary_asset_id: Uuid,
    pub owner_id: Option<Uuid>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub asset_count: Option<i64>,
    pub assets: Option<Vec<Value>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AssetFileJson {
    pub id: Uuid,
    pub path: String,
    #[serde(rename = "type")]
    pub file_type: String,
    pub is_edited: bool,
    pub is_progressive: Option<bool>,
    pub is_transparent: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EditJson {
    pub action: String,
    pub parameters: Value,
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct AssetWithRelations {
    #[sqlx(flatten)]
    pub asset: AssetRow,
    #[sqlx(rename = "exifInfo", default)]
    pub exif_info: Option<Json<ExifJson>>,
    #[sqlx(default)]
    pub faces: Option<Json<Vec<FaceJson>>>,
    #[sqlx(default)]
    pub owner: Option<Json<UserJson>>,
    #[sqlx(default)]
    pub stack: Option<Json<StackJson>>,
    #[sqlx(default)]
    pub tags: Option<Json<Vec<TagJson>>>,
    #[sqlx(default)]
    pub files: Option<Json<Vec<AssetFileJson>>>,
    #[sqlx(default)]
    pub edits: Option<Json<Vec<EditJson>>>,
    #[sqlx(default)]
    pub library: Option<Json<Value>>,
}

impl AssetWithRelations {
    pub fn exif(&self) -> Option<&ExifJson> {
        self.exif_info.as_ref().map(|json| &json.0)
    }

    pub fn faces(&self) -> Option<&[FaceJson]> {
        self.faces.as_ref().map(|json| json.0.as_slice())
    }

    pub fn tags(&self) -> Option<&[TagJson]> {
        self.tags.as_ref().map(|json| json.0.as_slice())
    }

    pub fn files(&self) -> &[AssetFileJson] {
        self.files.as_ref().map_or(&[], |json| json.0.as_slice())
    }

    pub fn edits(&self) -> &[EditJson] {
        self.edits.as_ref().map_or(&[], |json| json.0.as_slice())
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FacesRelation {
    pub person: bool,
    pub viewing_user_id: Option<Uuid>,
    pub with_hidden: bool,
    pub with_deleted_face: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StackRelation {
    pub assets: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GetByIdsRelations {
    pub exif_info: bool,
    pub faces: Option<FacesRelation>,
    pub files: bool,
    pub library: bool,
    pub owner: bool,
    pub smart_search: bool,
    pub stack: Option<StackRelation>,
    pub tags: bool,
    pub edits: bool,
}

impl GetByIdsRelations {
    pub fn for_asset_response(viewing_user_id: Uuid) -> Self {
        Self {
            exif_info: true,
            owner: true,
            faces: Some(FacesRelation {
                person: true,
                viewing_user_id: Some(viewing_user_id),
                ..FacesRelation::default()
            }),
            stack: Some(StackRelation { assets: true }),
            edits: true,
            tags: true,
            ..Self::default()
        }
    }
}

fn faces_select(relation: FacesRelation, viewing_user_param: &str) -> String {
    let options = FaceOptions {
        with_hidden: relation.with_hidden,
        with_deleted_face: relation.with_deleted_face,
    };
    if relation.person {
        let param = relation.viewing_user_id.map(|_| viewing_user_param);
        fragments::faces_and_people(param, options)
    } else {
        fragments::faces(options)
    }
}

fn relations_sql(relations: &GetByIdsRelations, viewing_user_param: &str) -> (String, String) {
    let mut selects = vec![r#""asset".*"#.to_owned()];
    let mut joins = Vec::new();
    if relations.exif_info {
        joins.push(fragments::EXIF_JOIN.to_owned());
        selects.push(fragments::EXIF_SELECT.to_owned());
    }
    if let Some(faces) = relations.faces {
        selects.push(faces_select(faces, viewing_user_param));
    }
    if relations.library {
        selects.push(fragments::library());
    }
    if relations.owner {
        selects.push(fragments::owner());
    }
    if relations.smart_search {
        joins.push(fragments::SMART_SEARCH_JOIN.to_owned());
        selects.push(fragments::SMART_SEARCH_SELECT.to_owned());
    }
    if let Some(stack) = relations.stack {
        if stack.assets {
            joins.push(fragments::STACK_WITH_ASSETS_JOIN.to_owned());
            selects.push(fragments::STACK_WITH_ASSETS_SELECT.to_owned());
        } else {
            joins.push(fragments::STACK_JOIN.to_owned());
            selects.push(fragments::STACK_SELECT.to_owned());
        }
    }
    if relations.files {
        selects.push(fragments::files(None));
    }
    if relations.tags {
        selects.push(fragments::tags());
    }
    if relations.edits {
        selects.push(fragments::edits());
    }
    (selects.join(",\n  "), joins.join("\n  "))
}

pub async fn get_by_id(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    relations: &GetByIdsRelations,
) -> Result<Option<AssetWithRelations>, sqlx::Error> {
    let (selects, joins) = relations_sql(relations, "$2");
    let sql = format!(
        "select\n  {selects}\nfrom\n  \"asset\"\n  {joins}\nwhere\n  \"asset\".\"id\" = $1::uuid\nlimit\n  1"
    );
    let viewing_user = relations.faces.and_then(|faces| {
        if faces.person {
            faces.viewing_user_id
        } else {
            None
        }
    });
    let query = sqlx::query_as(AssertSqlSafe(sql)).bind(id);
    let query = match viewing_user {
        Some(user_id) => query.bind(user_id),
        None => query,
    };
    query.fetch_optional(executor).await
}

pub async fn get_by_ids(
    executor: impl PgExecutor<'_>,
    ids: &[Uuid],
) -> Result<Vec<AssetRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select
  "asset".*
from
  "asset"
where
  "asset"."id" = any ($1::uuid[])"#,
    )
    .bind(ids)
    .fetch_all(executor)
    .await
}

pub async fn get_by_ids_with_all_relations_but_stacks(
    executor: impl PgExecutor<'_>,
    ids: &[Uuid],
    viewing_user_id: Option<Uuid>,
) -> Result<Vec<AssetWithRelations>, sqlx::Error> {
    let faces = fragments::faces_and_people(viewing_user_id.map(|_| "$2"), FaceOptions::default());
    let tags = fragments::tags();
    let exif_select = fragments::EXIF_SELECT;
    let exif_join = fragments::EXIF_JOIN;
    let sql = format!(
        "select\n  \"asset\".*,\n  {faces},\n  {tags},\n  {exif_select}\nfrom\n  \"asset\"\n  {exif_join}\nwhere\n  \"asset\".\"id\" = any ($1::uuid[])"
    );
    let query = sqlx::query_as(AssertSqlSafe(sql)).bind(ids);
    let query = match viewing_user_id {
        Some(user_id) => query.bind(user_id),
        None => query,
    };
    query.fetch_all(executor).await
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct AssetUpdate {
    pub is_favorite: Option<bool>,
    pub visibility: Option<String>,
    pub live_photo_video_id: Option<Option<Uuid>>,
    pub stack_id: Option<Option<Uuid>>,
    pub duplicate_id: Option<Option<String>>,
    pub deleted_at: Option<Option<DateTime<Utc>>>,
    pub status: Option<String>,
    pub is_offline: Option<bool>,
    pub original_path: Option<String>,
    pub thumbhash: Option<Option<Vec<u8>>>,
    pub width: Option<Option<i32>>,
    pub height: Option<Option<i32>>,
    pub is_edited: Option<bool>,
}

impl AssetUpdate {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

fn push_asset_set(builder: &mut QueryBuilder<Postgres>, update: &AssetUpdate) {
    let mut first = true;
    let mut sep = |builder: &mut QueryBuilder<Postgres>, column: &str| {
        if !first {
            builder.push(",");
        }
        first = false;
        builder.push(format!("\n  \"{column}\" = "));
    };
    if let Some(value) = update.is_favorite {
        sep(builder, "isFavorite");
        builder.push_bind(value);
    }
    if let Some(value) = &update.visibility {
        sep(builder, "visibility");
        builder.push_bind(value.clone());
        builder.push("::asset_visibility_enum");
    }
    if let Some(value) = update.live_photo_video_id {
        sep(builder, "livePhotoVideoId");
        builder.push_bind(value);
    }
    if let Some(value) = update.stack_id {
        sep(builder, "stackId");
        builder.push_bind(value);
    }
    if let Some(value) = &update.duplicate_id {
        sep(builder, "duplicateId");
        builder.push_bind(value.clone());
        builder.push("::uuid");
    }
    if let Some(value) = update.deleted_at {
        sep(builder, "deletedAt");
        builder.push_bind(value);
    }
    if let Some(value) = &update.status {
        sep(builder, "status");
        builder.push_bind(value.clone());
        builder.push("::assets_status_enum");
    }
    if let Some(value) = update.is_offline {
        sep(builder, "isOffline");
        builder.push_bind(value);
    }
    if let Some(value) = &update.original_path {
        sep(builder, "originalPath");
        builder.push_bind(value.clone());
    }
    if let Some(value) = &update.thumbhash {
        sep(builder, "thumbhash");
        builder.push_bind(value.clone());
    }
    if let Some(value) = update.width {
        sep(builder, "width");
        builder.push_bind(value);
    }
    if let Some(value) = update.height {
        sep(builder, "height");
        builder.push_bind(value);
    }
    if let Some(value) = update.is_edited {
        sep(builder, "isEdited");
        builder.push_bind(value);
    }
}

pub async fn update_all(
    executor: impl PgExecutor<'_>,
    ids: &[Uuid],
    update: &AssetUpdate,
) -> Result<(), sqlx::Error> {
    if ids.is_empty() || update.is_empty() {
        return Ok(());
    }
    let mut builder = QueryBuilder::new("update \"asset\"\nset");
    push_asset_set(&mut builder, update);
    builder.push("\nwhere\n  \"id\" = any (");
    builder.push_bind(ids.to_vec());
    builder.push("::uuid[])");
    builder.build().execute(executor).await?;
    Ok(())
}

pub async fn update(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    update: &AssetUpdate,
) -> Result<Option<AssetWithRelations>, sqlx::Error> {
    let relations = GetByIdsRelations {
        exif_info: true,
        faces: Some(FacesRelation::default()),
        edits: true,
        ..GetByIdsRelations::default()
    };
    if update.is_empty() {
        return get_by_id(executor, id, &relations).await;
    }
    let mut builder = QueryBuilder::new("with\n  \"asset\" as (\n    update \"asset\"\n    set");
    push_asset_set(&mut builder, update);
    builder.push("\n    where\n      \"id\" = ");
    builder.push_bind(id);
    builder.push("::uuid\n    returning\n      *\n  )\n");
    let faces = fragments::faces(FaceOptions::default());
    let edits = fragments::edits();
    builder.push(format!(
        "select\n  \"asset\".*,\n  {},\n  {faces},\n  {edits}\nfrom\n  \"asset\"\n  {}",
        fragments::EXIF_SELECT,
        fragments::EXIF_JOIN
    ));
    builder
        .build_query_as::<AssetWithRelations>()
        .fetch_optional(executor)
        .await
}

pub async fn remove(executor: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(r#"delete from "asset" where "id" = $1::uuid"#)
        .bind(id)
        .execute(executor)
        .await?;
    Ok(())
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExifUpdate {
    pub description: Option<String>,
    pub date_time_original: Option<String>,
    pub time_zone: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub rating: Option<Option<i64>>,
}

impl ExifUpdate {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    pub fn lockable_columns(&self) -> Vec<String> {
        let mut columns = Vec::new();
        if self.description.is_some() {
            columns.push("description".to_owned());
        }
        if self.date_time_original.is_some() {
            columns.push("dateTimeOriginal".to_owned());
        }
        if self.latitude.is_some() {
            columns.push("latitude".to_owned());
        }
        if self.longitude.is_some() {
            columns.push("longitude".to_owned());
        }
        if self.rating.is_some() {
            columns.push("rating".to_owned());
        }
        if self.time_zone.is_some() {
            columns.push("timeZone".to_owned());
        }
        columns
    }
}

fn exif_columns(update: &ExifUpdate) -> Vec<&'static str> {
    let mut columns = Vec::new();
    if update.description.is_some() {
        columns.push("description");
    }
    if update.date_time_original.is_some() {
        columns.push("dateTimeOriginal");
    }
    if update.time_zone.is_some() {
        columns.push("timeZone");
    }
    if update.latitude.is_some() {
        columns.push("latitude");
    }
    if update.longitude.is_some() {
        columns.push("longitude");
    }
    if update.rating.is_some() {
        columns.push("rating");
    }
    columns
}

fn push_exif_value(builder: &mut QueryBuilder<Postgres>, update: &ExifUpdate, column: &str) {
    match column {
        "description" => {
            builder.push_bind(update.description.clone());
        }
        "dateTimeOriginal" => {
            builder.push_bind(update.date_time_original.clone());
            builder.push("::timestamptz");
        }
        "timeZone" => {
            builder.push_bind(update.time_zone.clone());
        }
        "latitude" => {
            builder.push_bind(update.latitude);
        }
        "longitude" => {
            builder.push_bind(update.longitude);
        }
        "rating" => {
            builder.push_bind(
                update
                    .rating
                    .flatten()
                    .and_then(|value| i32::try_from(value).ok()),
            );
        }
        _ => {}
    }
}

pub async fn upsert_exif_append_locked(
    executor: impl PgExecutor<'_>,
    asset_id: Uuid,
    update: &ExifUpdate,
) -> Result<(), sqlx::Error> {
    let columns = exif_columns(update);
    let locked = update.lockable_columns();
    let mut builder = QueryBuilder::new("insert into\n  \"asset_exif\" (\"assetId\"");
    for column in &columns {
        builder.push(format!(", \"{column}\""));
    }
    builder.push(", \"lockedProperties\")\nvalues\n  (");
    builder.push_bind(asset_id);
    for column in &columns {
        builder.push(", ");
        push_exif_value(&mut builder, update, column);
    }
    builder.push(", ");
    builder.push_bind(locked.clone());
    builder.push("::varchar[])\non conflict (\"assetId\") do update\nset");
    for column in &columns {
        builder.push(format!("\n  \"{column}\" = \"excluded\".\"{column}\","));
    }
    builder.push("\n  \"lockedProperties\" = nullif(\n    array(\n      select distinct\n        unnest(\"asset_exif\".\"lockedProperties\" || ");
    builder.push_bind(locked);
    builder.push("::varchar[])\n    ),\n    '{}'\n  )");
    builder.build().execute(executor).await?;
    Ok(())
}

pub async fn update_all_exif(
    executor: impl PgExecutor<'_>,
    ids: &[Uuid],
    update: &ExifUpdate,
    locked_columns: &[String],
) -> Result<(), sqlx::Error> {
    if ids.is_empty() {
        return Ok(());
    }
    let columns = exif_columns(update);
    let mut builder = QueryBuilder::new("update \"asset_exif\"\nset");
    for column in &columns {
        builder.push(format!("\n  \"{column}\" = "));
        push_exif_value(&mut builder, update, column);
        builder.push(",");
    }
    builder.push("\n  \"lockedProperties\" = nullif(\n    array(\n      select distinct\n        unnest(\"asset_exif\".\"lockedProperties\" || ");
    builder.push_bind(locked_columns.to_vec());
    builder.push("::varchar[])\n    ),\n    '{}'\n  )\nwhere\n  \"assetId\" = any (");
    builder.push_bind(ids.to_vec());
    builder.push("::uuid[])");
    builder.build().execute(executor).await?;
    Ok(())
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct DateTimeOriginalRow {
    #[sqlx(rename = "assetId")]
    pub asset_id: Uuid,
    #[sqlx(rename = "dateTimeOriginal")]
    pub date_time_original: Option<DateTime<Utc>>,
    #[sqlx(rename = "timeZone")]
    pub time_zone: Option<String>,
}

pub async fn update_date_time_original(
    executor: impl PgExecutor<'_>,
    ids: &[Uuid],
    delta_minutes: Option<i64>,
    time_zone: Option<&str>,
) -> Result<Vec<DateTimeOriginalRow>, sqlx::Error> {
    let mut builder = QueryBuilder::new(
        "update \"asset_exif\"\nset\n  \"dateTimeOriginal\" = \"dateTimeOriginal\" + ",
    );
    builder.push_bind(format!("{} minute", delta_minutes.unwrap_or(0)));
    builder.push("::interval,");
    if let Some(time_zone) = time_zone {
        builder.push("\n  \"timeZone\" = ");
        builder.push_bind(time_zone.to_owned());
        builder.push(",");
    }
    builder.push("\n  \"lockedProperties\" = nullif(\n    array(\n      select distinct\n        unnest(\"asset_exif\".\"lockedProperties\" || ");
    builder.push_bind(vec!["dateTimeOriginal".to_owned(), "timeZone".to_owned()]);
    builder.push("::varchar[])\n    ),\n    '{}'\n  )\nwhere\n  \"assetId\" = any (");
    builder.push_bind(ids.to_vec());
    builder.push("::uuid[])\nreturning\n  \"assetId\",\n  \"dateTimeOriginal\",\n  \"timeZone\"");
    builder
        .build_query_as::<DateTimeOriginalRow>()
        .fetch_all(executor)
        .await
}

pub async fn unlock_properties(
    executor: impl PgExecutor<'_>,
    asset_id: Uuid,
    properties: &[String],
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"update "asset_exif"
set
  "lockedProperties" = nullif(
    array(
      select distinct
        property
      from
        unnest("asset_exif"."lockedProperties") property
      where
        not property = any ($1::varchar[])
    ),
    '{}'
  )
where
  "assetId" = $2"#,
    )
    .bind(properties)
    .bind(asset_id)
    .execute(executor)
    .await?;
    Ok(())
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct AssetMetadataRow {
    pub key: String,
    pub value: Json<Value>,
    #[sqlx(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct AssetMetadataBulkRow {
    #[sqlx(rename = "assetId")]
    pub asset_id: Uuid,
    pub key: String,
    pub value: Json<Value>,
    #[sqlx(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
}

pub async fn get_metadata(
    executor: impl PgExecutor<'_>,
    asset_id: Uuid,
) -> Result<Vec<AssetMetadataRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select
  "key",
  "value",
  "updatedAt"
from
  "asset_metadata"
where
  "assetId" = $1"#,
    )
    .bind(asset_id)
    .fetch_all(executor)
    .await
}

pub async fn get_metadata_by_key(
    executor: impl PgExecutor<'_>,
    asset_id: Uuid,
    key: &str,
) -> Result<Option<AssetMetadataRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select
  "key",
  "value",
  "updatedAt"
from
  "asset_metadata"
where
  "assetId" = $1
  and "key" = $2"#,
    )
    .bind(asset_id)
    .bind(key)
    .fetch_optional(executor)
    .await
}

pub async fn upsert_metadata(
    executor: impl PgExecutor<'_>,
    asset_id: Uuid,
    items: &[(String, Value)],
) -> Result<Vec<AssetMetadataRow>, sqlx::Error> {
    if items.is_empty() {
        return Ok(Vec::new());
    }
    let mut builder =
        QueryBuilder::new(r#"insert into "asset_metadata" ("assetId", "key", "value") values "#);
    let mut separated = builder.separated(", ");
    for (key, value) in items {
        separated.push("(");
        separated.push_bind_unseparated(asset_id);
        separated.push_unseparated(", ");
        separated.push_bind_unseparated(key.clone());
        separated.push_unseparated(", ");
        separated.push_bind_unseparated(Json(value.clone()));
        separated.push_unseparated("::jsonb)");
    }
    builder.push(r#" on conflict ("assetId", "key") do update set "key" = "excluded"."key", "value" = "excluded"."value" returning "key", "value", "updatedAt""#);
    builder
        .build_query_as::<AssetMetadataRow>()
        .fetch_all(executor)
        .await
}

pub async fn upsert_bulk_metadata(
    executor: impl PgExecutor<'_>,
    items: &[(Uuid, String, Value)],
) -> Result<Vec<AssetMetadataBulkRow>, sqlx::Error> {
    let mut builder =
        QueryBuilder::new(r#"insert into "asset_metadata" ("assetId", "key", "value") values "#);
    let mut separated = builder.separated(", ");
    for (asset_id, key, value) in items {
        separated.push("(");
        separated.push_bind_unseparated(*asset_id);
        separated.push_unseparated(", ");
        separated.push_bind_unseparated(key.clone());
        separated.push_unseparated(", ");
        separated.push_bind_unseparated(Json(value.clone()));
        separated.push_unseparated("::jsonb)");
    }
    builder.push(r#" on conflict ("assetId", "key") do update set "key" = "excluded"."key", "value" = "excluded"."value" returning "assetId", "key", "value", "updatedAt""#);
    builder
        .build_query_as::<AssetMetadataBulkRow>()
        .fetch_all(executor)
        .await
}

pub async fn delete_metadata_by_key(
    executor: impl PgExecutor<'_>,
    asset_id: Uuid,
    key: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"delete from "asset_metadata"
where
  "assetId" = $1
  and "key" = $2"#,
    )
    .bind(asset_id)
    .bind(key)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn delete_bulk_metadata(
    pool: &sqlx::PgPool,
    items: &[(Uuid, String)],
) -> Result<(), sqlx::Error> {
    if items.is_empty() {
        return Ok(());
    }
    let mut tx = pool.begin().await?;
    for (asset_id, key) in items {
        delete_metadata_by_key(&mut *tx, *asset_id, key).await?;
    }
    tx.commit().await
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, sqlx::FromRow)]
pub struct AssetStats {
    #[sqlx(rename = "AUDIO")]
    pub audio: i64,
    #[sqlx(rename = "IMAGE")]
    pub image: i64,
    #[sqlx(rename = "VIDEO")]
    pub video: i64,
    #[sqlx(rename = "OTHER")]
    pub other: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AssetStatsOptions {
    pub is_favorite: Option<bool>,
    pub is_trashed: Option<bool>,
    pub visibility: Option<String>,
}

pub async fn get_statistics(
    executor: impl PgExecutor<'_>,
    owner_id: Uuid,
    options: &AssetStatsOptions,
) -> Result<AssetStats, sqlx::Error> {
    let mut builder = QueryBuilder::new(
        r#"select
  count(*) filter (where "type" = 'AUDIO') as "AUDIO",
  count(*) filter (where "type" = 'IMAGE') as "IMAGE",
  count(*) filter (where "type" = 'VIDEO') as "VIDEO",
  count(*) filter (where "type" = 'OTHER') as "OTHER"
from
  "asset"
where
  "ownerId" = "#,
    );
    builder.push_bind(owner_id);
    builder.push("::uuid");
    match &options.visibility {
        None => {
            builder.push(format!("\n  and {}", fragments::DEFAULT_VISIBILITY));
        }
        Some(visibility) => {
            builder.push("\n  and \"asset\".\"visibility\" = ");
            builder.push_bind(visibility.clone());
            builder.push("::asset_visibility_enum");
        }
    }
    if let Some(is_favorite) = options.is_favorite {
        builder.push("\n  and \"isFavorite\" = ");
        builder.push_bind(is_favorite);
    }
    let is_trashed = options.is_trashed.unwrap_or(false);
    if is_trashed {
        builder.push("\n  and \"asset\".\"status\" != 'deleted'");
    }
    builder.push(if is_trashed {
        "\n  and \"deletedAt\" is not null"
    } else {
        "\n  and \"deletedAt\" is null"
    });
    builder
        .build_query_as::<AssetStats>()
        .fetch_one(executor)
        .await
}

pub async fn get_live_photo_count(
    executor: impl PgExecutor<'_>,
    motion_id: Uuid,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        r#"select
  count(*) as "count"
from
  "asset"
where
  "livePhotoVideoId" = $1::uuid"#,
    )
    .bind(motion_id)
    .fetch_one(executor)
    .await
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct AssetForCopyRow {
    pub id: Uuid,
    #[sqlx(rename = "stackId")]
    pub stack_id: Option<Uuid>,
    #[sqlx(rename = "originalPath")]
    pub original_path: String,
    #[sqlx(rename = "isFavorite")]
    pub is_favorite: bool,
    pub files: Json<Vec<AssetFileJson>>,
}

pub async fn get_for_copy(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<AssetForCopyRow>, sqlx::Error> {
    let files = fragments::files(None);
    sqlx::query_as(AssertSqlSafe(format!(
        "select\n  \"id\",\n  \"stackId\",\n  \"originalPath\",\n  \"isFavorite\",\n  {files}\nfrom\n  \"asset\"\nwhere\n  \"id\" = $1::uuid\nlimit\n  1"
    )))
    .bind(id)
    .fetch_optional(executor)
    .await
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct AssetForOcrRow {
    pub edits: Json<Vec<EditJson>>,
    #[sqlx(rename = "exifImageWidth")]
    pub exif_image_width: Option<i32>,
    #[sqlx(rename = "exifImageHeight")]
    pub exif_image_height: Option<i32>,
    pub orientation: Option<String>,
}

pub async fn get_for_ocr(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<AssetForOcrRow>, sqlx::Error> {
    let edits = fragments::edits();
    sqlx::query_as(AssertSqlSafe(format!(
        "select\n  {edits},\n  \"asset_exif\".\"exifImageWidth\",\n  \"asset_exif\".\"exifImageHeight\",\n  \"asset_exif\".\"orientation\"\nfrom\n  \"asset\"\n  inner join \"asset_exif\" on \"asset_exif\".\"assetId\" = \"asset\".\"id\"\nwhere\n  \"asset\".\"id\" = $1"
    )))
    .bind(id)
    .fetch_optional(executor)
    .await
}

pub async fn get_for_faces(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<AssetForOcrRow, sqlx::Error> {
    let edits = fragments::edits();
    sqlx::query_as(AssertSqlSafe(format!(
        "select\n  \"asset_exif\".\"exifImageHeight\",\n  \"asset_exif\".\"exifImageWidth\",\n  \"asset_exif\".\"orientation\",\n  {edits}\nfrom\n  \"asset\"\n  inner join \"asset_exif\" on \"asset_exif\".\"assetId\" = \"asset\".\"id\"\nwhere\n  \"asset\".\"id\" = $1"
    )))
    .bind(id)
    .fetch_one(executor)
    .await
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct AssetForEditRow {
    #[sqlx(rename = "type")]
    pub asset_type: PgText,
    #[sqlx(rename = "livePhotoVideoId")]
    pub live_photo_video_id: Option<Uuid>,
    #[sqlx(rename = "originalPath")]
    pub original_path: String,
    #[sqlx(rename = "originalFileName")]
    pub original_file_name: String,
    #[sqlx(rename = "exifImageWidth")]
    pub exif_image_width: Option<i32>,
    #[sqlx(rename = "exifImageHeight")]
    pub exif_image_height: Option<i32>,
    pub orientation: Option<String>,
    #[sqlx(rename = "projectionType")]
    pub projection_type: Option<String>,
}

pub async fn get_for_edit(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<AssetForEditRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select
  "asset"."type",
  "asset"."livePhotoVideoId",
  "asset"."originalPath",
  "asset"."originalFileName",
  "asset_exif"."exifImageWidth",
  "asset_exif"."exifImageHeight",
  "asset_exif"."orientation",
  "asset_exif"."projectionType"
from
  "asset"
  inner join "asset_exif" on "asset_exif"."assetId" = "asset"."id"
where
  "asset"."id" = $1"#,
    )
    .bind(id)
    .fetch_optional(executor)
    .await
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct AssetForOriginalRow {
    pub id: Uuid,
    #[sqlx(rename = "originalFileName")]
    pub original_file_name: String,
    #[sqlx(rename = "editedPath", default)]
    pub edited_path: Option<String>,
    #[sqlx(rename = "originalPath")]
    pub original_path: String,
}

pub async fn get_for_originals(
    executor: impl PgExecutor<'_>,
    ids: &[Uuid],
    is_edited: bool,
) -> Result<Vec<AssetForOriginalRow>, sqlx::Error> {
    let sql = if is_edited {
        r#"select
  "asset"."id",
  "originalFileName",
  "asset_file"."path" as "editedPath",
  "originalPath"
from
  "asset"
  left join "asset_file" on "asset"."id" = "asset_file"."assetId"
  and "asset_file"."isEdited" = true
  and "asset_file"."type" = 'fullsize'
where
  "asset"."id" = any ($1::uuid[])"#
    } else {
        r#"select
  "asset"."id",
  "originalFileName",
  "originalPath"
from
  "asset"
where
  "asset"."id" = any ($1::uuid[])"#
    };
    sqlx::query_as(sql).bind(ids).fetch_all(executor).await
}

pub async fn get_for_original(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    is_edited: bool,
) -> Result<AssetForOriginalRow, sqlx::Error> {
    get_for_originals(executor, &[id], is_edited)
        .await?
        .into_iter()
        .next()
        .ok_or(sqlx::Error::RowNotFound)
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct AssetForThumbnailRow {
    #[sqlx(rename = "originalPath")]
    pub original_path: String,
    #[sqlx(rename = "originalFileName")]
    pub original_file_name: String,
    pub path: Option<String>,
}

pub async fn get_for_thumbnail(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    file_type: &str,
    is_edited: bool,
) -> Result<AssetForThumbnailRow, sqlx::Error> {
    let order = if is_edited { "desc" } else { "asc" };
    sqlx::query_as(AssertSqlSafe(format!(
        r#"select
  "asset"."originalPath",
  "asset"."originalFileName",
  "asset_file"."path" as "path"
from
  "asset"
  left join "asset_file" on "asset"."id" = "asset_file"."assetId"
  and "asset_file"."type" = $1
where
  "asset"."id" = $2
order by
  "asset_file"."isEdited" {order}"#
    )))
    .bind(file_type)
    .bind(id)
    .fetch_one(executor)
    .await
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct AssetForVideoRow {
    #[sqlx(rename = "originalPath")]
    pub original_path: String,
    #[sqlx(rename = "encodedVideoPath")]
    pub encoded_video_path: Option<String>,
}

pub async fn get_for_video(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<AssetForVideoRow>, sqlx::Error> {
    let path = fragments::file_path(fragments::FILE_TYPE_ENCODED_VIDEO, false);
    sqlx::query_as(AssertSqlSafe(format!(
        "select\n  \"asset\".\"originalPath\",\n  {path} as \"encodedVideoPath\"\nfrom\n  \"asset\"\nwhere\n  \"asset\".\"id\" = $1\n  and \"asset\".\"type\" = 'VIDEO'"
    )))
    .bind(id)
    .fetch_optional(executor)
    .await
}

pub async fn get_for_update_tags(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Vec<String>, sqlx::Error> {
    let tags: Json<Vec<Value>> = sqlx::query_scalar(
        r#"select
  (
    select
      coalesce(json_agg(agg), '[]')
    from
      (
        select
          "tag"."value"
        from
          "tag"
          inner join "tag_asset" on "tag"."id" = "tag_asset"."tagId"
        where
          "asset"."id" = "tag_asset"."assetId"
      ) as agg
  ) as "tags"
from
  "asset"
where
  "asset"."id" = $1"#,
    )
    .bind(id)
    .fetch_one(executor)
    .await?;
    Ok(tags
        .0
        .iter()
        .filter_map(|tag| tag.get("value").and_then(Value::as_str).map(str::to_owned))
        .collect())
}

pub async fn upsert_file(
    executor: impl PgExecutor<'_>,
    asset_id: Uuid,
    file_type: &str,
    path: &str,
    is_edited: bool,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"insert into "asset_file" ("assetId", "path", "type", "isEdited") values ($1, $2, $3, $4)
on conflict ("assetId", "type", "isEdited") do update
set
  "path" = "excluded"."path""#,
    )
    .bind(asset_id)
    .bind(path)
    .bind(file_type)
    .bind(is_edited)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn delete_file(
    executor: impl PgExecutor<'_>,
    asset_id: Uuid,
    file_type: &str,
    edited: Option<bool>,
) -> Result<(), sqlx::Error> {
    let mut builder = QueryBuilder::new(r#"delete from "asset_file" where "assetId" = "#);
    builder.push_bind(asset_id);
    builder.push(r#"::uuid and "type" = "#);
    builder.push_bind(file_type.to_owned());
    if let Some(edited) = edited {
        builder.push(r#" and "isEdited" = "#);
        builder.push_bind(edited);
    }
    builder.build().execute(executor).await?;
    Ok(())
}

pub async fn delete_files(executor: impl PgExecutor<'_>, ids: &[Uuid]) -> Result<(), sqlx::Error> {
    if ids.is_empty() {
        return Ok(());
    }
    sqlx::query(r#"delete from "asset_file" where "id" = any ($1::uuid[])"#)
        .bind(ids)
        .execute(executor)
        .await?;
    Ok(())
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct AssetOcrRow {
    pub id: Uuid,
    #[sqlx(rename = "assetId")]
    pub asset_id: Uuid,
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
    pub x3: f32,
    pub y3: f32,
    pub x4: f32,
    pub y4: f32,
    #[sqlx(rename = "boxScore")]
    pub box_score: f32,
    #[sqlx(rename = "textScore")]
    pub text_score: f32,
    pub text: String,
    #[sqlx(rename = "isVisible")]
    pub is_visible: bool,
    #[sqlx(rename = "updateId")]
    pub update_id: Uuid,
    #[sqlx(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
}

pub async fn get_ocr_by_asset_id(
    executor: impl PgExecutor<'_>,
    asset_id: Uuid,
    is_visible: Option<bool>,
) -> Result<Vec<AssetOcrRow>, sqlx::Error> {
    let mut builder = QueryBuilder::new(
        r#"select "asset_ocr".* from "asset_ocr" where "asset_ocr"."assetId" = "#,
    );
    builder.push_bind(asset_id);
    if let Some(is_visible) = is_visible {
        builder.push(r#" and "asset_ocr"."isVisible" = "#);
        builder.push_bind(is_visible);
    }
    builder
        .build_query_as::<AssetOcrRow>()
        .fetch_all(executor)
        .await
}

pub async fn remove_assets_from_all_albums(
    executor: impl PgExecutor<'_>,
    asset_ids: &[Uuid],
) -> Result<(), sqlx::Error> {
    sqlx::query(r#"delete from "album_asset" where "album_asset"."assetId" = any ($1::uuid[])"#)
        .bind(asset_ids)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn copy_albums(
    executor: impl PgExecutor<'_>,
    source_asset_id: Uuid,
    target_asset_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"insert into "album_asset" ("albumId", "assetId")
select "album_asset"."albumId", $1::uuid as "assetId" from "album_asset" where "album_asset"."assetId" = $2
on conflict do nothing"#,
    )
    .bind(target_asset_id)
    .bind(source_asset_id)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn copy_shared_links(
    executor: impl PgExecutor<'_>,
    source_asset_id: Uuid,
    target_asset_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"insert into "shared_link_asset" ("assetId", "sharedLinkId")
select $1::uuid as "assetId", "shared_link_asset"."sharedLinkId" from "shared_link_asset" where "shared_link_asset"."assetId" = $2
on conflict do nothing"#,
    )
    .bind(target_asset_id)
    .bind(source_asset_id)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn merge_stacks(
    executor: impl PgExecutor<'_>,
    source_stack_id: Uuid,
    target_stack_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(r#"update "asset" set "stackId" = $1 where "asset"."stackId" = $2"#)
        .bind(target_stack_id)
        .bind(source_stack_id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn delete_stack(
    executor: impl PgExecutor<'_>,
    stack_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(r#"delete from "stack" where "id" = $1::uuid"#)
        .bind(stack_id)
        .execute(executor)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exif_json_parses_postgres_to_json() {
        let json = r#"{"assetId":"5f9d2a0e-4c9e-4c46-a3b6-8a8e5e6a1c11","make":"Canon","model":null,"exifImageWidth":4000,"fileSizeInByte":123456,"dateTimeOriginal":"2016-09-22T21:10:29.06+00:00","fNumber":2.8,"livePhotoCID":"abc","lockedProperties":["description"],"rating":-1}"#;
        let exif: ExifJson = serde_json::from_str(json).expect("valid test fixture");
        assert_eq!(exif.make.as_deref(), Some("Canon"));
        assert_eq!(exif.exif_image_width, Some(4000));
        assert_eq!(exif.file_size_in_byte, Some(123_456));
        assert_eq!(
            exif.date_time_original.as_deref(),
            Some("2016-09-22T21:10:29.06+00:00")
        );
        assert_eq!(exif.f_number, Some(2.8));
        assert_eq!(exif.live_photo_cid.as_deref(), Some("abc"));
        assert_eq!(exif.rating, Some(-1));
    }

    #[test]
    fn relations_sql_includes_requested_fragments() {
        let user = Uuid::nil();
        let (selects, joins) = relations_sql(&GetByIdsRelations::for_asset_response(user), "$2");
        assert!(selects.contains(r#"as "exifInfo""#));
        assert!(selects.contains(r#"as "faces""#));
        assert!(selects.contains(r#"as "owner""#));
        assert!(selects.contains(r#"as "stack""#));
        assert!(selects.contains(r#"as "tags""#));
        assert!(selects.contains(r#"as "edits""#));
        assert!(selects.contains(r#""person"."ownerId" = $2"#));
        assert!(joins.contains("stacked_assets"));
        let (selects, joins) = relations_sql(&GetByIdsRelations::default(), "$2");
        assert_eq!(selects, r#""asset".*"#);
        assert!(joins.is_empty());
    }

    #[test]
    fn exif_lockable_columns_follow_node_order() {
        let update = ExifUpdate {
            rating: Some(None),
            latitude: Some(1.0),
            longitude: Some(2.0),
            description: Some(String::new()),
            date_time_original: Some("x".to_owned()),
            time_zone: Some("UTC".to_owned()),
        };
        assert_eq!(
            update.lockable_columns(),
            vec![
                "description",
                "dateTimeOriginal",
                "latitude",
                "longitude",
                "rating",
                "timeZone"
            ]
        );
    }
}
