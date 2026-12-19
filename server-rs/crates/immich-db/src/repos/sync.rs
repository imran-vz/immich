use chrono::{DateTime, NaiveDate, Utc};
use futures::stream::BoxStream;
use sqlx::postgres::PgRow;
use sqlx::{AssertSqlSafe, Column, FromRow, PgConnection, Row, TypeInfo, ValueRef};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq)]
pub enum SyncCell {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Text(String),
    Bytes(Vec<u8>),
    Timestamp(DateTime<Utc>),
    Date(NaiveDate),
    Json(serde_json::Value),
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct SyncRow {
    pub columns: Vec<(String, SyncCell)>,
}

impl SyncRow {
    pub fn take(&mut self, name: &str) -> Option<SyncCell> {
        let index = self.columns.iter().position(|(key, _)| key == name)?;
        Some(self.columns.remove(index).1)
    }

    pub fn get(&self, name: &str) -> Option<&SyncCell> {
        self.columns
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value)
    }

    pub fn take_text(&mut self, name: &str) -> String {
        match self.take(name) {
            Some(SyncCell::Text(value)) => value,
            _ => String::new(),
        }
    }
}

fn float4_to_f64(value: f32) -> f64 {
    crate::float4::to_f64(value)
}

fn decode_cell(row: &PgRow, index: usize) -> Result<SyncCell, sqlx::Error> {
    if row.try_get_raw(index)?.is_null() {
        return Ok(SyncCell::Null);
    }
    let type_name = row.column(index).type_info().name().to_owned();
    let cell = match type_name.as_str() {
        "UUID" => SyncCell::Text(row.try_get::<Uuid, _>(index)?.to_string()),
        "TIMESTAMPTZ" => SyncCell::Timestamp(row.try_get::<DateTime<Utc>, _>(index)?),
        "TIMESTAMP" => {
            SyncCell::Timestamp(row.try_get::<chrono::NaiveDateTime, _>(index)?.and_utc())
        }
        "DATE" => SyncCell::Date(row.try_get::<NaiveDate, _>(index)?),
        "BOOL" => SyncCell::Bool(row.try_get::<bool, _>(index)?),
        "INT2" => SyncCell::Int(i64::from(row.try_get::<i16, _>(index)?)),
        "INT4" => SyncCell::Int(i64::from(row.try_get::<i32, _>(index)?)),
        "INT8" => SyncCell::Int(row.try_get::<i64, _>(index)?),
        "FLOAT4" => SyncCell::Float(float4_to_f64(row.try_get::<f32, _>(index)?)),
        "FLOAT8" => SyncCell::Float(row.try_get::<f64, _>(index)?),
        "JSON" | "JSONB" => SyncCell::Json(row.try_get::<serde_json::Value, _>(index)?),
        "BYTEA" => SyncCell::Bytes(row.try_get::<Vec<u8>, _>(index)?),
        _ => SyncCell::Text(row.try_get_unchecked::<String, _>(index)?),
    };
    Ok(cell)
}

impl FromRow<'_, PgRow> for SyncRow {
    fn from_row(row: &PgRow) -> Result<Self, sqlx::Error> {
        let mut columns = Vec::with_capacity(row.len());
        for (index, column) in row.columns().iter().enumerate() {
            columns.push((column.name().to_owned(), decode_cell(row, index)?));
        }
        Ok(Self { columns })
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SyncQueryOptions<'a> {
    pub now_id: Uuid,
    pub user_id: Uuid,
    pub ack: Option<&'a str>,
}

#[derive(Debug, Clone, Copy)]
pub struct SyncBackfillOptions<'a> {
    pub now_id: Uuid,
    pub after_update_id: Option<&'a str>,
    pub before_update_id: &'a str,
}

#[derive(Debug, Clone, Copy)]
pub struct SyncCreatedAfterOptions<'a> {
    pub now_id: Uuid,
    pub user_id: Uuid,
    pub after_create_id: Option<&'a str>,
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct CreatedAfterRow {
    pub id: Uuid,
    #[sqlx(rename = "createId")]
    pub create_id: Uuid,
}

enum Bind {
    Uuid(Uuid),
    Text(String),
}

#[derive(Default)]
struct Sql {
    text: String,
    binds: Vec<Bind>,
}

impl Sql {
    fn uuid(&mut self, value: Uuid) -> String {
        self.binds.push(Bind::Uuid(value));
        format!("${}", self.binds.len())
    }

    fn text_uuid(&mut self, value: &str) -> String {
        self.binds.push(Bind::Text(value.to_owned()));
        format!("${}::uuid", self.binds.len())
    }

    fn stream<'a>(self, conn: &'a mut PgConnection) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
        let mut query = sqlx::query_as::<_, SyncRow>(AssertSqlSafe(self.text));
        for bind in self.binds {
            query = match bind {
                Bind::Uuid(value) => query.bind(value),
                Bind::Text(value) => query.bind(value),
            };
        }
        query.fetch(conn)
    }
}

const SYNC_ASSET_LEADING: &str = r#""asset"."id",
  "asset"."ownerId",
  "asset"."originalFileName",
  "asset"."thumbhash",
  "asset"."checksum",
  "asset"."fileCreatedAt",
  "asset"."fileModifiedAt","#;

const SYNC_ASSET: &str = r#""asset"."id",
  "asset"."ownerId",
  "asset"."originalFileName",
  "asset"."thumbhash",
  "asset"."checksum",
  "asset"."fileCreatedAt",
  "asset"."fileModifiedAt",
  "asset"."createdAt",
  "asset"."localDateTime",
  "asset"."type",
  "asset"."deletedAt",
  "asset"."isFavorite",
  "asset"."visibility",
  "asset"."duration",
  "asset"."livePhotoVideoId",
  "asset"."stackId",
  "asset"."libraryId",
  "asset"."width",
  "asset"."height",
  "asset"."isEdited""#;

const SYNC_ALBUM_ASSET_TAIL: &str = r#"
  "asset"."createdAt",
  "asset"."localDateTime",
  "asset"."type",
  "asset"."deletedAt",
  "asset"."visibility",
  "asset"."duration",
  "asset"."livePhotoVideoId",
  "asset"."stackId",
  "asset"."libraryId",
  "asset"."width",
  "asset"."height",
  "asset"."isEdited""#;

const SYNC_PARTNER_ASSET_TAIL: &str = r#"
  "asset"."localDateTime",
  "asset"."createdAt",
  "asset"."type",
  "asset"."deletedAt",
  "asset"."visibility",
  "asset"."duration",
  "asset"."livePhotoVideoId",
  "asset"."stackId",
  "asset"."libraryId",
  "asset"."width",
  "asset"."height",
  "asset"."isEdited""#;

const SYNC_ASSET_EXIF: &str = r#""asset_exif"."assetId",
  "asset_exif"."description",
  "asset_exif"."exifImageWidth",
  "asset_exif"."exifImageHeight",
  "asset_exif"."fileSizeInByte",
  "asset_exif"."orientation",
  "asset_exif"."dateTimeOriginal",
  "asset_exif"."modifyDate",
  "asset_exif"."timeZone",
  "asset_exif"."latitude",
  "asset_exif"."longitude",
  "asset_exif"."projectionType",
  "asset_exif"."city",
  "asset_exif"."state",
  "asset_exif"."country",
  "asset_exif"."make",
  "asset_exif"."model",
  "asset_exif"."lensModel",
  "asset_exif"."fNumber",
  "asset_exif"."focalLength",
  "asset_exif"."iso",
  "asset_exif"."exposureTime",
  "asset_exif"."profileDescription",
  "asset_exif"."rating",
  "asset_exif"."fps""#;

const SYNC_ALBUM_USER: &str = r#""album_user"."albumId" as "albumId",
  "album_user"."userId" as "userId",
  "album_user"."role""#;

const SYNC_STACK: &str = r#""stack"."id",
  "stack"."createdAt",
  "stack"."updatedAt",
  "stack"."primaryAssetId",
  "stack"."ownerId""#;

const SYNC_USER: &str = r#""id",
  "name",
  "email",
  "avatarColor",
  "deletedAt",
  "updateId",
  "profileImagePath",
  "profileChangedAt""#;

const SYNC_ASSET_FACE: &str = r#""asset_face"."id",
  "asset_face"."assetId",
  "asset_face"."personGroupId" as "personId",
  "asset_face"."imageWidth",
  "asset_face"."imageHeight",
  "asset_face"."boundingBoxX1",
  "asset_face"."boundingBoxY1",
  "asset_face"."boundingBoxX2",
  "asset_face"."boundingBoxY2",
  "asset_face"."sourceType",
  "asset_face"."isVisible",
  "asset_face"."deletedAt""#;

const SYNC_ASSET_OCR: &str = r#""asset_ocr"."id",
  "asset_ocr"."assetId",
  "asset_ocr"."x1",
  "asset_ocr"."y1",
  "asset_ocr"."x2",
  "asset_ocr"."y2",
  "asset_ocr"."x3",
  "asset_ocr"."y3",
  "asset_ocr"."x4",
  "asset_ocr"."y4",
  "asset_ocr"."text",
  "asset_ocr"."boxScore",
  "asset_ocr"."textScore",
  "asset_ocr"."updateId",
  "asset_ocr"."isVisible""#;

const SYNC_ASSET_EDIT: &str = r#""asset_edit"."id",
  "asset_edit"."assetId",
  "asset_edit"."sequence",
  "asset_edit"."action",
  "asset_edit"."parameters",
  "asset_edit"."updateId""#;

fn album_asset_columns() -> String {
    format!("{SYNC_ASSET_LEADING}{SYNC_ALBUM_ASSET_TAIL}")
}

fn partner_asset_columns() -> String {
    format!("{SYNC_ASSET_LEADING}{SYNC_PARTNER_ASSET_TAIL}")
}

fn is_favorite_case(sql: &mut Sql, user_id: Uuid) -> String {
    let user = sql.uuid(user_id);
    format!(
        r#"case
    when "asset"."ownerId" = {user} then "asset"."isFavorite"
    else false
  end as "isFavorite""#
    )
}

struct Base<'a> {
    table: &'a str,
    column: &'a str,
}

fn audit_where(sql: &mut Sql, table: &str, options: &SyncQueryOptions<'_>) -> String {
    let now = sql.uuid(options.now_id);
    let mut text = format!(r#""{table}"."id" < {now}"#);
    if let Some(ack) = options.ack {
        let ack = sql.text_uuid(ack);
        text.push_str(&format!(
            r#"
  and "{table}"."id" > {ack}"#
        ));
    }
    text
}

fn upsert_where(sql: &mut Sql, base: &Base<'_>, options: &SyncQueryOptions<'_>) -> String {
    let Base { table, column } = base;
    let now = sql.uuid(options.now_id);
    let mut text = format!(r#""{table}"."{column}" < {now}"#);
    if let Some(ack) = options.ack {
        let ack = sql.text_uuid(ack);
        text.push_str(&format!(
            r#"
  and "{table}"."{column}" > {ack}"#
        ));
    }
    text
}

fn backfill_where(sql: &mut Sql, table: &str, options: &SyncBackfillOptions<'_>) -> String {
    let now = sql.uuid(options.now_id);
    let before = sql.text_uuid(options.before_update_id);
    let mut text = format!(
        r#""{table}"."updateId" < {now}
  and "{table}"."updateId" <= {before}"#
    );
    if let Some(after) = options.after_update_id.filter(|value| !value.is_empty()) {
        let after = sql.text_uuid(after);
        text.push_str(&format!(
            r#"
  and "{table}"."updateId" > {after}"#
        ));
    }
    text
}

fn finish(mut sql: Sql, text: String) -> Sql {
    sql.text = text;
    sql
}

fn simple_audit(
    table: &str,
    select: &str,
    options: &SyncQueryOptions<'_>,
    user_column: &str,
) -> Sql {
    let mut sql = Sql::default();
    let filter = audit_where(&mut sql, table, options);
    let user = sql.uuid(options.user_id);
    let text = format!(
        r#"select
  {select}
from
  "{table}" as "{table}"
where
  {filter}
  and "{user_column}" = {user}
order by
  "{table}"."id" asc"#
    );
    finish(sql, text)
}

pub async fn album_get_created_after(
    conn: &mut PgConnection,
    options: SyncCreatedAfterOptions<'_>,
) -> Result<Vec<CreatedAfterRow>, sqlx::Error> {
    let mut sql = Sql::default();
    let user = sql.uuid(options.user_id);
    let mut filter = format!(r#""userId" = {user}"#);
    if let Some(after) = options.after_create_id.filter(|value| !value.is_empty()) {
        let after = sql.text_uuid(after);
        filter.push_str(&format!(
            r#"
  and "createId" >= {after}"#
        ));
    }
    let now = sql.uuid(options.now_id);
    sql.text = format!(
        r#"select
  "albumId" as "id",
  "createId"
from
  "album_user"
where
  {filter}
  and "createId" < {now}
order by
  "createId" asc"#
    );
    fetch_created_after(conn, sql).await
}

pub async fn partner_get_created_after(
    conn: &mut PgConnection,
    options: SyncCreatedAfterOptions<'_>,
) -> Result<Vec<CreatedAfterRow>, sqlx::Error> {
    let mut sql = Sql::default();
    let user = sql.uuid(options.user_id);
    let mut filter = format!(r#""sharedWithId" = {user}"#);
    if let Some(after) = options.after_create_id.filter(|value| !value.is_empty()) {
        let after = sql.text_uuid(after);
        filter.push_str(&format!(
            r#"
  and "createId" >= {after}"#
        ));
    }
    let now = sql.uuid(options.now_id);
    sql.text = format!(
        r#"select
  "sharedById" as "id",
  "createId"
from
  "partner"
where
  {filter}
  and "createId" < {now}
order by
  "partner"."createId" asc"#
    );
    fetch_created_after(conn, sql).await
}

async fn fetch_created_after(
    conn: &mut PgConnection,
    sql: Sql,
) -> Result<Vec<CreatedAfterRow>, sqlx::Error> {
    let mut query = sqlx::query_as::<_, CreatedAfterRow>(AssertSqlSafe(sql.text));
    for bind in sql.binds {
        query = match bind {
            Bind::Uuid(value) => query.bind(value),
            Bind::Text(value) => query.bind(value),
        };
    }
    query.fetch_all(conn).await
}

pub fn album_get_deletes<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    simple_audit(
        "album_audit",
        r#""id",
  "albumId""#,
        &options,
        "userId",
    )
    .stream(conn)
}

pub fn album_get_upserts<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let user = sql.uuid(options.user_id);
    let filter = upsert_where(
        &mut sql,
        &Base {
            table: "album",
            column: "updateId",
        },
        &options,
    );
    let text = format!(
        r#"select
  "album"."id",
  "album"."albumName" as "name",
  "album"."description",
  "album"."createdAt",
  "album"."updatedAt",
  "album"."albumThumbnailAssetId" as "thumbnailAssetId",
  "album"."isActivityEnabled",
  "album"."isPinned",
  "album"."order",
  "album"."updateId"
from
  "album" as "album"
  inner join "album_user" as "album_users" on "album_users"."albumId" = "album"."id"
  and "album_users"."userId" = {user}
where
  {filter}
order by
  "album"."updateId" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn album_asset_get_backfill<'a>(
    conn: &'a mut PgConnection,
    options: SyncBackfillOptions<'_>,
    album_id: Uuid,
    user_id: Uuid,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let favorite = is_favorite_case(&mut sql, user_id);
    let filter = backfill_where(&mut sql, "album_asset", &options);
    let album = sql.uuid(album_id);
    let columns = album_asset_columns();
    let text = format!(
        r#"select
  {columns},
  {favorite},
  "album_asset"."updateId"
from
  "album_asset" as "album_asset"
  inner join "asset" on "asset"."id" = "album_asset"."assetId"
where
  {filter}
  and "album_asset"."albumId" = {album}
order by
  "album_asset"."updateId" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn album_asset_get_updates<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
    album_to_asset_update_id: &str,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let favorite = is_favorite_case(&mut sql, options.user_id);
    let filter = upsert_where(
        &mut sql,
        &Base {
            table: "asset",
            column: "updateId",
        },
        &options,
    );
    let upto = sql.text_uuid(album_to_asset_update_id);
    let user = sql.uuid(options.user_id);
    let columns = album_asset_columns();
    let text = format!(
        r#"select
  {columns},
  {favorite},
  "asset"."updateId"
from
  "asset" as "asset"
  inner join "album_asset" on "album_asset"."assetId" = "asset"."id"
  inner join "album_user" on "album_user"."albumId" = "album_asset"."albumId"
where
  {filter}
  and "album_asset"."updateId" <= {upto}
  and "album_user"."userId" = {user}
order by
  "asset"."updateId" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn album_asset_get_creates<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let favorite = is_favorite_case(&mut sql, options.user_id);
    let filter = upsert_where(
        &mut sql,
        &Base {
            table: "album_asset",
            column: "updateId",
        },
        &options,
    );
    let user = sql.uuid(options.user_id);
    let columns = album_asset_columns();
    let text = format!(
        r#"select
  "album_asset"."updateId",
  {columns},
  {favorite}
from
  "album_asset" as "album_asset"
  inner join "asset" on "asset"."id" = "album_asset"."assetId"
  inner join "album_user" on "album_user"."albumId" = "album_asset"."albumId"
where
  {filter}
  and "album_user"."userId" = {user}
order by
  "album_asset"."updateId" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn album_asset_exif_get_backfill<'a>(
    conn: &'a mut PgConnection,
    options: SyncBackfillOptions<'_>,
    album_id: Uuid,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = backfill_where(&mut sql, "album_asset", &options);
    let album = sql.uuid(album_id);
    let text = format!(
        r#"select
  {SYNC_ASSET_EXIF},
  "album_asset"."updateId"
from
  "album_asset" as "album_asset"
  inner join "asset_exif" on "asset_exif"."assetId" = "album_asset"."assetId"
where
  {filter}
  and "album_asset"."albumId" = {album}
order by
  "album_asset"."updateId" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn album_asset_exif_get_updates<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
    album_to_asset_update_id: &str,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = upsert_where(
        &mut sql,
        &Base {
            table: "asset_exif",
            column: "updateId",
        },
        &options,
    );
    let upto = sql.text_uuid(album_to_asset_update_id);
    let user = sql.uuid(options.user_id);
    let text = format!(
        r#"select
  {SYNC_ASSET_EXIF},
  "asset_exif"."updateId"
from
  "asset_exif" as "asset_exif"
  inner join "album_asset" on "album_asset"."assetId" = "asset_exif"."assetId"
  inner join "album_user" on "album_user"."albumId" = "album_asset"."albumId"
where
  {filter}
  and "album_asset"."updateId" <= {upto}
  and "album_user"."userId" = {user}
order by
  "asset_exif"."updateId" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn album_asset_exif_get_creates<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = upsert_where(
        &mut sql,
        &Base {
            table: "album_asset",
            column: "updateId",
        },
        &options,
    );
    let user = sql.uuid(options.user_id);
    let text = format!(
        r#"select
  "album_asset"."updateId",
  {SYNC_ASSET_EXIF}
from
  "album_asset" as "album_asset"
  inner join "asset_exif" on "asset_exif"."assetId" = "album_asset"."assetId"
  inner join "album" on "album"."id" = "album_asset"."albumId"
  left join "album_user" on "album_user"."albumId" = "album_asset"."albumId"
where
  {filter}
  and "album_user"."userId" = {user}
order by
  "album_asset"."updateId" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn album_to_asset_get_backfill<'a>(
    conn: &'a mut PgConnection,
    options: SyncBackfillOptions<'_>,
    album_id: Uuid,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = backfill_where(&mut sql, "album_asset", &options);
    let album = sql.uuid(album_id);
    let text = format!(
        r#"select
  "album_asset"."assetId" as "assetId",
  "album_asset"."albumId" as "albumId",
  "album_asset"."updateId"
from
  "album_asset" as "album_asset"
where
  {filter}
  and "album_asset"."albumId" = {album}
order by
  "album_asset"."updateId" asc"#
    );
    finish(sql, text).stream(conn)
}

fn album_member_audit(table: &str, select: &str, options: &SyncQueryOptions<'_>) -> Sql {
    let mut sql = Sql::default();
    let filter = audit_where(&mut sql, table, options);
    let user = sql.uuid(options.user_id);
    let text = format!(
        r#"select
  {select}
from
  "{table}" as "{table}"
where
  {filter}
  and "albumId" in (
    select
      "album_user"."albumId" as "id"
    from
      "album_user"
    where
      "album_user"."userId" = {user}
  )
order by
  "{table}"."id" asc"#
    );
    finish(sql, text)
}

pub fn album_to_asset_get_deletes<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    album_member_audit(
        "album_asset_audit",
        r#""id",
  "assetId",
  "albumId""#,
        &options,
    )
    .stream(conn)
}

pub fn album_to_asset_get_upserts<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = upsert_where(
        &mut sql,
        &Base {
            table: "album_asset",
            column: "updateId",
        },
        &options,
    );
    let user = sql.uuid(options.user_id);
    let text = format!(
        r#"select
  "album_asset"."assetId" as "assetId",
  "album_asset"."albumId" as "albumId",
  "album_asset"."updateId"
from
  "album_asset" as "album_asset"
  inner join "album_user" on "album_user"."albumId" = "album_asset"."albumId"
where
  {filter}
  and "album_user"."userId" = {user}
order by
  "album_asset"."updateId" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn album_user_get_backfill<'a>(
    conn: &'a mut PgConnection,
    options: SyncBackfillOptions<'_>,
    album_id: Uuid,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = backfill_where(&mut sql, "album_user", &options);
    let album = sql.uuid(album_id);
    let text = format!(
        r#"select
  {SYNC_ALBUM_USER},
  "album_user"."updateId"
from
  "album_user" as "album_user"
where
  {filter}
  and "albumId" = {album}
order by
  "album_user"."updateId" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn album_user_get_deletes<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    album_member_audit(
        "album_user_audit",
        r#""id",
  "userId",
  "albumId""#,
        &options,
    )
    .stream(conn)
}

pub fn album_user_get_upserts<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = upsert_where(
        &mut sql,
        &Base {
            table: "album_user",
            column: "updateId",
        },
        &options,
    );
    let user = sql.uuid(options.user_id);
    let text = format!(
        r#"select
  {SYNC_ALBUM_USER},
  "album_user"."updateId"
from
  "album_user" as "album_user"
where
  {filter}
  and "album_user"."albumId" in (
    select
      "albumUsers"."albumId" as "id"
    from
      "album_user" as "albumUsers"
    where
      "albumUsers"."userId" = {user}
  )
order by
  "album_user"."updateId" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn asset_get_deletes<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    simple_audit(
        "asset_audit",
        r#""id",
  "assetId""#,
        &options,
        "ownerId",
    )
    .stream(conn)
}

pub fn asset_get_upserts<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = upsert_where(
        &mut sql,
        &Base {
            table: "asset",
            column: "updateId",
        },
        &options,
    );
    let user = sql.uuid(options.user_id);
    let text = format!(
        r#"select
  {SYNC_ASSET},
  "asset"."updateId"
from
  "asset" as "asset"
where
  {filter}
  and "ownerId" = {user}
order by
  "asset"."updateId" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn auth_user_get_upserts<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = upsert_where(
        &mut sql,
        &Base {
            table: "user",
            column: "updateId",
        },
        &options,
    );
    let user = sql.uuid(options.user_id);
    let text = format!(
        r#"select
  {SYNC_USER},
  "isAdmin",
  "pinCode",
  "oauthId",
  "storageLabel",
  "quotaSizeInBytes",
  "quotaUsageInBytes"
from
  "user" as "user"
where
  {filter}
  and "id" = {user}
order by
  "user"."updateId" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn person_get_deletes<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    simple_audit(
        "person_audit",
        r#""id",
  "personGroupId" as "personId""#,
        &options,
        "ownerId",
    )
    .stream(conn)
}

pub fn person_get_upserts<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = upsert_where(
        &mut sql,
        &Base {
            table: "person",
            column: "updateId",
        },
        &options,
    );
    let user = sql.uuid(options.user_id);
    let text = format!(
        r#"select
  "personGroupId" as "id",
  "createdAt",
  "updatedAt",
  "ownerId",
  "name",
  "birthDate",
  "isHidden",
  "isFavorite",
  "color",
  "updateId",
  "faceAssetId"
from
  "person" as "person"
where
  {filter}
  and "ownerId" = {user}
order by
  "person"."updateId" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn asset_face_get_deletes_v2<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = audit_where(&mut sql, "asset_face_audit", &options);
    let user = sql.uuid(options.user_id);
    let text = format!(
        r#"select
  "asset_face_audit"."id",
  "assetFaceId"
from
  "asset_face_audit" as "asset_face_audit"
  left join "asset" on "asset"."id" = "asset_face_audit"."assetId"
where
  {filter}
  and "asset"."ownerId" = {user}
order by
  "asset_face_audit"."id" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn asset_face_get_deletes_v3<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = audit_where(&mut sql, "asset_face_audit", &options);
    let user = sql.uuid(options.user_id);
    let text = format!(
        r#"select
  "asset_face_audit"."id",
  "assetFaceId"
from
  "asset_face_audit" as "asset_face_audit"
  inner join "asset" on "asset"."id" = "asset_face_audit"."assetId"
  inner join "user" as "owner" on "owner"."id" = "asset"."ownerId"
where
  {filter}
  and "owner"."clusterGroupId" = (
    select
      "user"."clusterGroupId"
    from
      "user"
    where
      "user"."id" = {user}
  )
order by
  "asset_face_audit"."id" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn asset_face_get_upserts_v2<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = upsert_where(
        &mut sql,
        &Base {
            table: "asset_face",
            column: "updateId",
        },
        &options,
    );
    let user = sql.uuid(options.user_id);
    let text = format!(
        r#"select
  {SYNC_ASSET_FACE},
  "asset_face"."updateId"
from
  "asset_face" as "asset_face"
  left join "asset" on "asset"."id" = "asset_face"."assetId"
where
  {filter}
  and "asset"."ownerId" = {user}
order by
  "asset_face"."updateId" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn asset_face_get_upserts_v3<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = upsert_where(
        &mut sql,
        &Base {
            table: "asset_face",
            column: "updateId",
        },
        &options,
    );
    let user = sql.uuid(options.user_id);
    let text = format!(
        r#"select
  {SYNC_ASSET_FACE},
  "asset_face"."updateId"
from
  "asset_face" as "asset_face"
  inner join "asset" on "asset"."id" = "asset_face"."assetId"
  inner join "user" as "owner" on "owner"."id" = "asset"."ownerId"
where
  {filter}
  and "owner"."clusterGroupId" = (
    select
      "user"."clusterGroupId"
    from
      "user"
    where
      "user"."id" = {user}
  )
order by
  "asset_face"."updateId" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn asset_exif_get_upserts<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = upsert_where(
        &mut sql,
        &Base {
            table: "asset_exif",
            column: "updateId",
        },
        &options,
    );
    let user = sql.uuid(options.user_id);
    let text = format!(
        r#"select
  {SYNC_ASSET_EXIF},
  "asset_exif"."updateId"
from
  "asset_exif" as "asset_exif"
where
  {filter}
  and "assetId" in (
    select
      "id"
    from
      "asset"
    where
      "ownerId" = {user}
  )
order by
  "asset_exif"."updateId" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn asset_edit_get_deletes<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = audit_where(&mut sql, "asset_edit_audit", &options);
    let user = sql.uuid(options.user_id);
    let text = format!(
        r#"select
  "asset_edit_audit"."id",
  "editId"
from
  "asset_edit_audit" as "asset_edit_audit"
  inner join "asset" on "asset"."id" = "asset_edit_audit"."assetId"
where
  {filter}
  and "asset"."ownerId" = {user}
order by
  "asset_edit_audit"."id" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn asset_edit_get_upserts<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = upsert_where(
        &mut sql,
        &Base {
            table: "asset_edit",
            column: "updateId",
        },
        &options,
    );
    let user = sql.uuid(options.user_id);
    let text = format!(
        r#"select
  {SYNC_ASSET_EDIT}
from
  "asset_edit" as "asset_edit"
  inner join "asset" on "asset"."id" = "asset_edit"."assetId"
where
  {filter}
  and "asset"."ownerId" = {user}
order by
  "asset_edit"."updateId" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn memory_get_deletes<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    simple_audit(
        "memory_audit",
        r#""id",
  "memoryId""#,
        &options,
        "userId",
    )
    .stream(conn)
}

pub fn memory_get_upserts<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = upsert_where(
        &mut sql,
        &Base {
            table: "memory",
            column: "updateId",
        },
        &options,
    );
    let user = sql.uuid(options.user_id);
    let text = format!(
        r#"select
  "id",
  "createdAt",
  "updatedAt",
  "deletedAt",
  "ownerId",
  "type",
  "data",
  "isSaved",
  "memoryAt",
  "seenAt",
  "showAt",
  "hideAt",
  "updateId"
from
  "memory" as "memory"
where
  {filter}
  and "ownerId" = {user}
order by
  "memory"."updateId" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn memory_to_asset_get_deletes<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = audit_where(&mut sql, "memory_asset_audit", &options);
    let user = sql.uuid(options.user_id);
    let text = format!(
        r#"select
  "id",
  "memoryId",
  "assetId"
from
  "memory_asset_audit" as "memory_asset_audit"
where
  {filter}
  and "memoryId" in (
    select
      "id"
    from
      "memory"
    where
      "ownerId" = {user}
  )
order by
  "memory_asset_audit"."id" asc"#
    );
    finish(sql, text).stream(conn)
}

fn memory_to_asset_upserts(options: &SyncQueryOptions<'_>, on_this_day: bool) -> Sql {
    let mut sql = Sql::default();
    let filter = upsert_where(
        &mut sql,
        &Base {
            table: "memory_asset",
            column: "updateId",
        },
        options,
    );
    let user = sql.uuid(options.user_id);
    let type_filter = if on_this_day {
        "\n      and \"type\" = 'on_this_day'"
    } else {
        ""
    };
    let text = format!(
        r#"select
  "memoriesId" as "memoryId",
  "assetId" as "assetId",
  "updateId"
from
  "memory_asset" as "memory_asset"
where
  {filter}
  and "memoriesId" in (
    select
      "id"
    from
      "memory"
    where
      "ownerId" = {user}{type_filter}
  )
order by
  "memory_asset"."updateId" asc"#
    );
    finish(sql, text)
}

pub fn memory_to_asset_get_upserts_v1<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    memory_to_asset_upserts(&options, true).stream(conn)
}

pub fn memory_to_asset_get_upserts<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    memory_to_asset_upserts(&options, false).stream(conn)
}

pub fn partner_get_deletes<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = audit_where(&mut sql, "partner_audit", &options);
    let by = sql.uuid(options.user_id);
    let with = sql.uuid(options.user_id);
    let text = format!(
        r#"select
  "id",
  "sharedById",
  "sharedWithId"
from
  "partner_audit" as "partner_audit"
where
  {filter}
  and (
    "sharedById" = {by}
    or "sharedWithId" = {with}
  )
order by
  "partner_audit"."id" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn partner_get_upserts<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = upsert_where(
        &mut sql,
        &Base {
            table: "partner",
            column: "updateId",
        },
        &options,
    );
    let by = sql.uuid(options.user_id);
    let with = sql.uuid(options.user_id);
    let text = format!(
        r#"select
  "sharedById",
  "sharedWithId",
  "inTimeline",
  "updateId"
from
  "partner" as "partner"
where
  {filter}
  and (
    "sharedById" = {by}
    or "sharedWithId" = {with}
  )
order by
  "partner"."updateId" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn partner_asset_get_backfill<'a>(
    conn: &'a mut PgConnection,
    options: SyncBackfillOptions<'_>,
    partner_id: Uuid,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = backfill_where(&mut sql, "asset", &options);
    let partner = sql.uuid(partner_id);
    let columns = partner_asset_columns();
    let text = format!(
        r#"select
  {columns},
  false as "isFavorite",
  "asset"."updateId"
from
  "asset" as "asset"
where
  {filter}
  and "ownerId" = {partner}
order by
  "asset"."updateId" asc"#
    );
    finish(sql, text).stream(conn)
}

fn partner_owner_filter(sql: &mut Sql, column: &str, user_id: Uuid, indent: &str) -> String {
    let user = sql.uuid(user_id);
    format!(
        r#""{column}" in (
{indent}    select
{indent}      "sharedById"
{indent}    from
{indent}      "partner"
{indent}    where
{indent}      "sharedWithId" = {user}
{indent}  )"#
    )
}

pub fn partner_asset_get_deletes<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = audit_where(&mut sql, "asset_audit", &options);
    let owner = partner_owner_filter(&mut sql, "ownerId", options.user_id, "");
    let text = format!(
        r#"select
  "id",
  "assetId"
from
  "asset_audit" as "asset_audit"
where
  {filter}
  and {owner}
order by
  "asset_audit"."id" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn partner_asset_get_upserts<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = upsert_where(
        &mut sql,
        &Base {
            table: "asset",
            column: "updateId",
        },
        &options,
    );
    let owner = partner_owner_filter(&mut sql, "ownerId", options.user_id, "");
    let columns = partner_asset_columns();
    let text = format!(
        r#"select
  {columns},
  false as "isFavorite",
  "asset"."updateId"
from
  "asset" as "asset"
where
  {filter}
  and {owner}
order by
  "asset"."updateId" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn partner_asset_exif_get_backfill<'a>(
    conn: &'a mut PgConnection,
    options: SyncBackfillOptions<'_>,
    partner_id: Uuid,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = backfill_where(&mut sql, "asset_exif", &options);
    let partner = sql.uuid(partner_id);
    let text = format!(
        r#"select
  {SYNC_ASSET_EXIF},
  "asset_exif"."updateId"
from
  "asset_exif" as "asset_exif"
  inner join "asset" on "asset"."id" = "asset_exif"."assetId"
where
  {filter}
  and "asset"."ownerId" = {partner}
order by
  "asset_exif"."updateId" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn partner_asset_exif_get_upserts<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = upsert_where(
        &mut sql,
        &Base {
            table: "asset_exif",
            column: "updateId",
        },
        &options,
    );
    let owner = partner_owner_filter(&mut sql, "ownerId", options.user_id, "    ");
    let text = format!(
        r#"select
  {SYNC_ASSET_EXIF},
  "asset_exif"."updateId"
from
  "asset_exif" as "asset_exif"
where
  {filter}
  and "assetId" in (
    select
      "id"
    from
      "asset"
    where
      {owner}
  )
order by
  "asset_exif"."updateId" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn stack_get_deletes<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    simple_audit(
        "stack_audit",
        r#""id",
  "stackId""#,
        &options,
        "userId",
    )
    .stream(conn)
}

pub fn stack_get_upserts<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = upsert_where(
        &mut sql,
        &Base {
            table: "stack",
            column: "updateId",
        },
        &options,
    );
    let user = sql.uuid(options.user_id);
    let text = format!(
        r#"select
  {SYNC_STACK},
  "updateId"
from
  "stack" as "stack"
where
  {filter}
  and "ownerId" = {user}
order by
  "stack"."updateId" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn partner_stack_get_deletes<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = audit_where(&mut sql, "stack_audit", &options);
    let owner = partner_owner_filter(&mut sql, "userId", options.user_id, "");
    let text = format!(
        r#"select
  "id",
  "stackId"
from
  "stack_audit" as "stack_audit"
where
  {filter}
  and {owner}
order by
  "stack_audit"."id" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn partner_stack_get_backfill<'a>(
    conn: &'a mut PgConnection,
    options: SyncBackfillOptions<'_>,
    partner_id: Uuid,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = backfill_where(&mut sql, "stack", &options);
    let partner = sql.uuid(partner_id);
    let text = format!(
        r#"select
  {SYNC_STACK},
  "updateId"
from
  "stack" as "stack"
where
  {filter}
  and "ownerId" = {partner}
order by
  "stack"."updateId" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn partner_stack_get_upserts<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = upsert_where(
        &mut sql,
        &Base {
            table: "stack",
            column: "updateId",
        },
        &options,
    );
    let owner = partner_owner_filter(&mut sql, "ownerId", options.user_id, "");
    let text = format!(
        r#"select
  {SYNC_STACK},
  "updateId"
from
  "stack" as "stack"
where
  {filter}
  and {owner}
order by
  "stack"."updateId" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn user_get_deletes<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = audit_where(&mut sql, "user_audit", &options);
    let text = format!(
        r#"select
  "id",
  "userId"
from
  "user_audit" as "user_audit"
where
  {filter}
order by
  "user_audit"."id" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn user_get_upserts<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = upsert_where(
        &mut sql,
        &Base {
            table: "user",
            column: "updateId",
        },
        &options,
    );
    let text = format!(
        r#"select
  {SYNC_USER}
from
  "user" as "user"
where
  {filter}
order by
  "user"."updateId" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn user_metadata_get_deletes<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    simple_audit(
        "user_metadata_audit",
        r#""id",
  "userId",
  "key""#,
        &options,
        "userId",
    )
    .stream(conn)
}

pub fn user_metadata_get_upserts<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = upsert_where(
        &mut sql,
        &Base {
            table: "user_metadata",
            column: "updateId",
        },
        &options,
    );
    let user = sql.uuid(options.user_id);
    let text = format!(
        r#"select
  "userId",
  "key",
  "value",
  "updateId"
from
  "user_metadata" as "user_metadata"
where
  {filter}
  and "userId" = {user}
order by
  "user_metadata"."updateId" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn asset_metadata_get_deletes<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
    user_id: Uuid,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = audit_where(&mut sql, "asset_metadata_audit", &options);
    let user = sql.uuid(user_id);
    let text = format!(
        r#"select
  "asset_metadata_audit"."id",
  "assetId",
  "key"
from
  "asset_metadata_audit" as "asset_metadata_audit"
  left join "asset" on "asset"."id" = "asset_metadata_audit"."assetId"
where
  {filter}
  and "asset"."ownerId" = {user}
order by
  "asset_metadata_audit"."id" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn asset_metadata_get_upserts<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
    user_id: Uuid,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = upsert_where(
        &mut sql,
        &Base {
            table: "asset_metadata",
            column: "updateId",
        },
        &options,
    );
    let user = sql.uuid(user_id);
    let text = format!(
        r#"select
  "assetId",
  "key",
  "value",
  "asset_metadata"."updateId"
from
  "asset_metadata" as "asset_metadata"
  inner join "asset" on "asset"."id" = "asset_metadata"."assetId"
where
  {filter}
  and "asset"."ownerId" = {user}
order by
  "asset_metadata"."updateId" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn asset_ocr_get_deletes<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
    user_id: Uuid,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = audit_where(&mut sql, "asset_ocr_audit", &options);
    let user = sql.uuid(user_id);
    let text = format!(
        r#"select
  "asset_ocr_audit"."id",
  "asset_ocr_audit"."assetId",
  "asset_ocr_audit"."deletedAt"
from
  "asset_ocr_audit" as "asset_ocr_audit"
  left join "asset" on "asset"."id" = "asset_ocr_audit"."assetId"
where
  {filter}
  and "asset"."ownerId" = {user}
order by
  "asset_ocr_audit"."id" asc"#
    );
    finish(sql, text).stream(conn)
}

pub fn asset_ocr_get_upserts<'a>(
    conn: &'a mut PgConnection,
    options: SyncQueryOptions<'_>,
    user_id: Uuid,
) -> BoxStream<'a, Result<SyncRow, sqlx::Error>> {
    let mut sql = Sql::default();
    let filter = upsert_where(
        &mut sql,
        &Base {
            table: "asset_ocr",
            column: "updateId",
        },
        &options,
    );
    let user = sql.uuid(user_id);
    let text = format!(
        r#"select
  {SYNC_ASSET_OCR}
from
  "asset_ocr" as "asset_ocr"
  inner join "asset" on "asset"."id" = "asset_ocr"."assetId"
where
  {filter}
  and "asset"."ownerId" = {user}
order by
  "asset_ocr"."updateId" asc"#
    );
    finish(sql, text).stream(conn)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn float4_uses_shortest_representation() {
        assert_eq!(float4_to_f64(0.1_f32), 0.1_f64);
        assert_eq!(float4_to_f64(0.95_f32), 0.95_f64);
        assert_eq!(float4_to_f64(1.0_f32), 1.0_f64);
    }

    #[test]
    fn upsert_where_adds_ack_clause() {
        let mut sql = Sql::default();
        let options = SyncQueryOptions {
            now_id: Uuid::nil(),
            user_id: Uuid::nil(),
            ack: Some("abc"),
        };
        let text = upsert_where(
            &mut sql,
            &Base {
                table: "asset",
                column: "updateId",
            },
            &options,
        );
        assert_eq!(
            text,
            "\"asset\".\"updateId\" < $1\n  and \"asset\".\"updateId\" > $2::uuid"
        );
        assert_eq!(sql.binds.len(), 2);
    }

    #[test]
    fn backfill_skips_empty_after() {
        let mut sql = Sql::default();
        let options = SyncBackfillOptions {
            now_id: Uuid::nil(),
            after_update_id: Some(""),
            before_update_id: "x",
        };
        let text = backfill_where(&mut sql, "stack", &options);
        assert!(!text.contains('>'));
        assert_eq!(sql.binds.len(), 2);
    }
}
