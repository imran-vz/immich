mod filter;
mod legacy;
mod params;

use chrono::{DateTime, NaiveDate, Utc};
use serde_json::Value;
use sqlx::postgres::PgRow;
use sqlx::types::Json;
use sqlx::{AssertSqlSafe, FromRow, PgExecutor, PgPool};
use uuid::Uuid;

use super::asset::AssetWithRelations;
use super::fragments::{self, FaceOptions};

pub use filter::{
    Comparison, FilterBranch, FilterClauses, IdsFilter, PatternFilter, SearchFilter, SearchScope,
    filter_clauses,
};
pub use legacy::{AssetSearchOptions, VisibilityOption, search_asset_builder};
pub use params::Params;

pub const SEARCH_ASSET_COLUMNS: &str = r#""asset"."id",
  "asset"."updateId",
  "asset"."createdAt",
  "asset"."updatedAt",
  "asset"."deletedAt",
  "asset"."status",
  "asset"."checksum",
  "asset"."checksumAlgorithm",
  "asset"."duplicateId",
  "asset"."duration",
  "asset"."fileCreatedAt",
  "asset"."fileModifiedAt",
  "asset"."isExternal",
  "asset"."isFavorite",
  "asset"."isOffline",
  "asset"."isEdited",
  "asset"."visibility",
  "asset"."libraryId",
  "asset"."livePhotoVideoId",
  "asset"."localDateTime",
  "asset"."originalFileName",
  "asset"."originalPath",
  "asset"."ownerId",
  "asset"."stackId",
  "asset"."thumbhash",
  "asset"."type",
  "asset"."width",
  "asset"."height""#;

#[derive(Debug, Default)]
pub struct AssetQuery {
    pub params: Params,
    pub selects: Vec<String>,
    pub joins: Vec<String>,
    pub wheres: Vec<String>,
}

impl AssetQuery {
    pub fn join(&mut self, join: impl Into<String>) {
        let join = join.into();
        if !self.joins.contains(&join) {
            self.joins.push(join);
        }
    }

    pub fn select(&mut self, select: impl Into<String>) {
        let select = select.into();
        if !self.selects.contains(&select) {
            self.selects.push(select);
        }
    }

    fn render(&self, columns: &str, tail: &str) -> String {
        let mut sql = format!("select\n  {columns}");
        for select in &self.selects {
            sql.push_str(",\n  ");
            sql.push_str(select);
        }
        sql.push_str("\nfrom\n  \"asset\"");
        for join in &self.joins {
            sql.push_str("\n  ");
            sql.push_str(join);
        }
        if !self.wheres.is_empty() {
            sql.push_str("\nwhere\n  ");
            sql.push_str(&self.wheres.join("\n  and "));
        }
        if !tail.is_empty() {
            sql.push('\n');
            sql.push_str(tail);
        }
        sql
    }

    fn into_parts(self, columns: &str, tail: &str) -> (String, Params) {
        let sql = self.render(columns, tail);
        (sql, self.params)
    }
}

fn is_cjk(c: u16) -> bool {
    (0x4e00..=0x9fff).contains(&c)
        || (0xac00..=0xd7af).contains(&c)
        || (0x3040..=0x309f).contains(&c)
        || (0x30a0..=0x30ff).contains(&c)
        || (0x3400..=0x4dbf).contains(&c)
}

pub fn tokenize_for_search(text: &str) -> Vec<String> {
    let units: Vec<u16> = text.encode_utf16().collect();
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < units.len() {
        let c = units[i];
        if c <= 32 {
            i += 1;
            continue;
        }
        let start = i;
        if is_cjk(c) {
            while i < units.len() && is_cjk(units[i]) {
                i += 1;
            }
            if i - start == 1 {
                tokens.push(String::from_utf16_lossy(&units[start..i]));
            } else {
                for k in start..i - 1 {
                    tokens.push(String::from_utf16_lossy(&units[k..k + 2]));
                }
            }
        } else {
            while i < units.len() && units[i] > 32 && !is_cjk(units[i]) {
                i += 1;
            }
            tokens.push(String::from_utf16_lossy(&units[start..i]));
        }
    }
    tokens
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct SearchAssetRow {
    #[sqlx(flatten)]
    pub asset: AssetWithRelations,
    #[sqlx(default)]
    pub distance: Option<f64>,
    #[sqlx(rename = "fileSizeInByte", default)]
    pub file_size_in_byte: Option<i64>,
    #[sqlx(default)]
    pub rating: Option<i32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub has_next_page: bool,
}

fn paginate<T>(mut items: Vec<T>, take: i64) -> Page<T> {
    let take = usize::try_from(take).unwrap_or(0);
    let has_next_page = items.len() > take;
    items.truncate(take);
    Page {
        items,
        has_next_page,
    }
}

async fn fetch_all<'e, T>(
    executor: impl PgExecutor<'e>,
    sql: String,
    params: Params,
) -> Result<Vec<T>, sqlx::Error>
where
    T: for<'r> FromRow<'r, PgRow> + Send + Unpin,
{
    let args = params.finish().map_err(sqlx::Error::Encode)?;
    sqlx::query_as_with::<_, T, _>(AssertSqlSafe(sql), args)
        .fetch_all(executor)
        .await
}

async fn fetch_count<'e>(
    executor: impl PgExecutor<'e>,
    sql: String,
    params: Params,
) -> Result<i64, sqlx::Error> {
    let args = params.finish().map_err(sqlx::Error::Encode)?;
    sqlx::query_scalar_with::<_, i64, _>(AssertSqlSafe(sql), args)
        .fetch_one(executor)
        .await
}

const fn direction(descending: bool) -> &'static str {
    if descending { "desc" } else { "asc" }
}

pub async fn search_metadata(
    executor: impl PgExecutor<'_>,
    page: i64,
    size: i64,
    options: &AssetSearchOptions,
    descending: bool,
) -> Result<Page<AssetWithRelations>, sqlx::Error> {
    let mut query = search_asset_builder(options);
    let limit = query.params.bind(size + 1);
    let offset = query.params.bind((page - 1) * size);
    let dir = direction(descending);
    let tail = format!(
        "order by\n  \"asset\".\"fileCreatedAt\" {dir},\n  \"asset\".\"id\" {dir}\nlimit\n  {limit}\noffset\n  {offset}"
    );
    let (sql, params) = query.into_parts(SEARCH_ASSET_COLUMNS, &tail);
    Ok(paginate(fetch_all(executor, sql, params).await?, size))
}

pub async fn search_statistics(
    executor: impl PgExecutor<'_>,
    options: &AssetSearchOptions,
) -> Result<i64, sqlx::Error> {
    let mut query = search_asset_builder(options);
    query.selects.clear();
    let (sql, params) = query.into_parts(r#"count(*) as "total""#, "");
    fetch_count(executor, sql, params).await
}

pub async fn search_random(
    executor: impl PgExecutor<'_>,
    size: i64,
    options: &AssetSearchOptions,
) -> Result<Vec<AssetWithRelations>, sqlx::Error> {
    let mut query = search_asset_builder(options);
    let limit = query.params.bind(size);
    let tail = format!("order by\n  random()\nlimit\n  {limit}");
    let (sql, params) = query.into_parts(SEARCH_ASSET_COLUMNS, &tail);
    fetch_all(executor, sql, params).await
}

pub async fn search_large_assets(
    executor: impl PgExecutor<'_>,
    size: i64,
    options: &AssetSearchOptions,
    min_file_size: Option<i64>,
) -> Result<Vec<AssetWithRelations>, sqlx::Error> {
    let mut query = search_asset_builder(options);
    query.join(fragments::EXIF_INNER_JOIN);
    query.select(fragments::exif_inner_select());
    if options.visibility != Some(VisibilityOption::Is("hidden")) {
        query
            .wheres
            .push(r#""asset"."visibility" != 'hidden'"#.to_owned());
    }
    let min = query.params.bind(min_file_size.unwrap_or(0));
    query
        .wheres
        .push(format!(r#""asset_exif"."fileSizeInByte" > {min}"#));
    let limit = query.params.bind(size);
    let tail = format!("order by\n  \"asset_exif\".\"fileSizeInByte\" desc\nlimit\n  {limit}");
    let (sql, params) = query.into_parts(SEARCH_ASSET_COLUMNS, &tail);
    fetch_all(executor, sql, params).await
}

async fn in_clip_transaction<T>(
    pool: &PgPool,
    sql: String,
    params: Params,
) -> Result<Vec<T>, sqlx::Error>
where
    T: for<'r> FromRow<'r, PgRow> + Send + Unpin,
{
    let mut tx = pool.begin().await?;
    sqlx::query(AssertSqlSafe(format!(
        "set local vchordrq.probes = {}",
        super::smart_search::probes(immich_core::enums::VectorIndex::Clip)
    )))
    .execute(&mut *tx)
    .await?;
    let rows = fetch_all(&mut *tx, sql, params).await?;
    tx.commit().await?;
    Ok(rows)
}

pub async fn search_smart(
    pool: &PgPool,
    page: i64,
    size: i64,
    options: &AssetSearchOptions,
    embedding: &str,
) -> Result<Page<AssetWithRelations>, sqlx::Error> {
    let mut query = search_asset_builder(options);
    query.join(r#"inner join "smart_search" on "asset"."id" = "smart_search"."assetId""#);
    let embedding = query.params.bind(embedding.to_owned());
    let limit = query.params.bind(size + 1);
    let offset = query.params.bind((page - 1) * size);
    let tail = format!(
        "order by\n  smart_search.embedding <=> {embedding}::halfvec\nlimit\n  {limit}\noffset\n  {offset}"
    );
    let (sql, params) = query.into_parts(SEARCH_ASSET_COLUMNS, &tail);
    Ok(paginate(
        in_clip_transaction(pool, sql, params).await?,
        size,
    ))
}

pub async fn get_embedding(
    executor: impl PgExecutor<'_>,
    asset_id: Uuid,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar(r#"select "embedding"::text from "smart_search" where "assetId" = $1"#)
        .bind(asset_id)
        .fetch_optional(executor)
        .await
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct PlaceRow {
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
    #[sqlx(rename = "admin1Name")]
    pub admin1_name: Option<String>,
    #[sqlx(rename = "admin2Name")]
    pub admin2_name: Option<String>,
}

pub async fn search_places(
    executor: impl PgExecutor<'_>,
    place_name: &str,
) -> Result<Vec<PlaceRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select
  *
from
  "geodata_places"
where
  f_unaccent (name) %>> f_unaccent ($1)
  or f_unaccent ("admin2Name") %>> f_unaccent ($2)
  or f_unaccent ("admin1Name") %>> f_unaccent ($3)
  or f_unaccent ("alternateNames") %>> f_unaccent ($4)
order by
  coalesce(f_unaccent (name) <->>> f_unaccent ($5), 0.1) + coalesce(
    f_unaccent ("admin2Name") <->>> f_unaccent ($6),
    0.1
  ) + coalesce(
    f_unaccent ("admin1Name") <->>> f_unaccent ($7),
    0.1
  ) + coalesce(
    f_unaccent ("alternateNames") <->>> f_unaccent ($8),
    0.1
  )
limit
  $9"#,
    )
    .bind(place_name)
    .bind(place_name)
    .bind(place_name)
    .bind(place_name)
    .bind(place_name)
    .bind(place_name)
    .bind(place_name)
    .bind(place_name)
    .bind(20_i64)
    .fetch_all(executor)
    .await
}

pub async fn get_assets_by_city(
    executor: impl PgExecutor<'_>,
    user_ids: &[Uuid],
) -> Result<Vec<AssetWithRelations>, sqlx::Error> {
    let sql = format!(
        r#"with recursive
  "cte" as (
    (
      select
        "city",
        "assetId"
      from
        "asset_exif"
        inner join "asset" on "asset"."id" = "asset_exif"."assetId"
      where
        "asset"."ownerId" = any ($1::uuid[])
        and "asset"."visibility" = 'timeline'
        and "asset"."type" = 'IMAGE'
        and "asset"."deletedAt" is null
      order by
        "city"
      limit
        1
    )
    union all
    (
      select
        "l"."city",
        "l"."assetId"
      from
        "cte"
        inner join lateral (
          select
            "city",
            "assetId"
          from
            "asset_exif"
            inner join "asset" on "asset"."id" = "asset_exif"."assetId"
          where
            "asset"."ownerId" = any ($1::uuid[])
            and "asset"."visibility" = 'timeline'
            and "asset"."type" = 'IMAGE'
            and "asset"."deletedAt" is null
            and "asset_exif"."city" > "cte"."city"
          order by
            "city"
          limit
            1
        ) as "l" on true
    )
  )
select
  {SEARCH_ASSET_COLUMNS},
  to_jsonb("asset_exif") as "exifInfo"
from
  "asset"
  inner join "asset_exif" on "asset"."id" = "asset_exif"."assetId"
  inner join "cte" on "asset"."id" = "cte"."assetId"
order by
  "asset_exif"."city""#
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(user_ids)
        .fetch_all(executor)
        .await
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExifField {
    City,
    State,
    Country,
    Make,
    Model,
    LensModel,
}

impl ExifField {
    pub const fn column(self) -> &'static str {
        match self {
            Self::City => "city",
            Self::State => "state",
            Self::Country => "country",
            Self::Make => "make",
            Self::Model => "model",
            Self::LensModel => "lensModel",
        }
    }
}

pub async fn get_exif_field(
    executor: impl PgExecutor<'_>,
    field: ExifField,
    user_ids: &[Uuid],
    filters: &[(ExifField, &str)],
) -> Result<Vec<String>, sqlx::Error> {
    let column = field.column();
    let mut params = Params::new();
    let ids = params.bind(user_ids.to_vec());
    let empty = params.bind("");
    let mut sql = format!(
        r#"select distinct
  on ("{column}") "{column}"
from
  "asset_exif"
  inner join "asset" on "asset"."id" = "asset_exif"."assetId"
where
  "ownerId" = any ({ids}::uuid[])
  and "visibility" = 'timeline'
  and "deletedAt" is null
  and "{column}" is not null
  and "{column}" != {empty}"#
    );
    for (filter, value) in filters.iter().filter(|(_, value)| !value.is_empty()) {
        let value = params.bind((*value).to_owned());
        sql.push_str(&format!("\n  and \"{}\" = {value}", filter.column()));
    }
    let args = params.finish().map_err(sqlx::Error::Encode)?;
    sqlx::query_scalar_with::<_, String, _>(AssertSqlSafe(sql), args)
        .fetch_all(executor)
        .await
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderField {
    FileCreatedAt,
    LocalDateTime,
    FileSizeInBytes,
    Rating,
}

impl OrderField {
    pub const fn column(self) -> &'static str {
        match self {
            Self::FileCreatedAt => r#""asset"."fileCreatedAt""#,
            Self::LocalDateTime => r#""asset"."localDateTime""#,
            Self::FileSizeInBytes => r#""asset_exif"."fileSizeInByte""#,
            Self::Rating => r#""asset_exif"."rating""#,
        }
    }

    pub const fn is_exif(self) -> bool {
        matches!(self, Self::FileSizeInBytes | Self::Rating)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorValue {
    Date(DateTime<Utc>),
    Number(i64),
    Null,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MetadataCursor {
    pub value: CursorValue,
    pub id: Uuid,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SearchOptionsV3 {
    pub filter: SearchFilter,
    pub with_exif: bool,
    pub with_people: bool,
    pub with_stacked: Option<bool>,
    pub order_field: OrderField,
    pub descending: bool,
}

impl Default for SearchOptionsV3 {
    fn default() -> Self {
        Self {
            filter: SearchFilter::default(),
            with_exif: false,
            with_people: false,
            with_stacked: None,
            order_field: OrderField::FileCreatedAt,
            descending: true,
        }
    }
}

const EXIF_LEFT_JOIN: &str = fragments::EXIF_JOIN;

pub fn search_asset_builder_v3(options: &SearchOptionsV3, scope: &SearchScope) -> AssetQuery {
    let mut query = AssetQuery::default();
    let clauses = filter_clauses(&mut query.params, &options.filter, scope);
    if clauses.needs_exif_join {
        query.join(EXIF_LEFT_JOIN);
    }
    if options.with_exif {
        query.select(fragments::exif_inner_select());
    }
    let mut wheres = clauses.wheres;
    if options.with_people {
        let viewer = scope
            .viewing_user_id
            .map(|viewer| query.params.bind(viewer));
        query.select(fragments::faces_and_people(
            viewer.as_deref(),
            FaceOptions::default(),
        ));
    }
    if options.with_stacked == Some(false) {
        wheres.push(r#""asset"."stackId" is null"#.to_owned());
    }
    query.wheres = wheres;
    query
}

pub async fn search_metadata_v3(
    executor: impl PgExecutor<'_>,
    take: i64,
    cursor: Option<MetadataCursor>,
    options: &SearchOptionsV3,
    scope: &SearchScope,
) -> Result<Page<SearchAssetRow>, sqlx::Error> {
    let mut query = search_asset_builder_v3(options, scope);
    let field = options.order_field;
    let column = field.column();
    let exif = field.is_exif();
    let op = if options.descending { "<" } else { ">" };
    if exif {
        query.join(EXIF_LEFT_JOIN);
        query.select(column);
    }
    if let Some(cursor) = cursor {
        let condition = match cursor.value {
            CursorValue::Null => {
                let id = query.params.bind(cursor.id);
                format!(r#"({column} is null and "asset"."id" {op} {id}::uuid)"#)
            }
            value => {
                let value = match value {
                    CursorValue::Date(date) => query.params.bind(date),
                    CursorValue::Number(number) => query.params.bind(number),
                    CursorValue::Null => String::new(),
                };
                let id = query.params.bind(cursor.id);
                let after = format!(r#"({column}, "asset"."id") {op} ({value}, {id}::uuid)"#);
                if exif {
                    format!("({after} or {column} is null)")
                } else {
                    after
                }
            }
        };
        query.wheres.push(condition);
    }
    let dir = direction(options.descending);
    let nulls = if exif { " nulls last" } else { "" };
    let limit = query.params.bind(take + 1);
    let tail =
        format!("order by\n  {column} {dir}{nulls},\n  \"asset\".\"id\" {dir}\nlimit\n  {limit}");
    let (sql, params) = query.into_parts(SEARCH_ASSET_COLUMNS, &tail);
    Ok(paginate(fetch_all(executor, sql, params).await?, take))
}

pub async fn search_random_v3(
    executor: impl PgExecutor<'_>,
    size: i64,
    options: &SearchOptionsV3,
    scope: &SearchScope,
) -> Result<Vec<AssetWithRelations>, sqlx::Error> {
    let mut query = search_asset_builder_v3(options, scope);
    let limit = query.params.bind(size);
    let tail = format!("order by\n  random()\nlimit\n  {limit}");
    let (sql, params) = query.into_parts(SEARCH_ASSET_COLUMNS, &tail);
    fetch_all(executor, sql, params).await
}

pub async fn search_smart_v3(
    pool: &PgPool,
    take: i64,
    cursor: Option<f64>,
    options: &SearchOptionsV3,
    scope: &SearchScope,
    embedding: &str,
) -> Result<Page<SearchAssetRow>, sqlx::Error> {
    let mut query = search_asset_builder_v3(options, scope);
    let embedding = query.params.bind(embedding.to_owned());
    let distance = format!("smart_search.embedding <=> {embedding}::halfvec");
    query.select(format!(r#"{distance} as "distance""#));
    query.join(r#"inner join "smart_search" on "asset"."id" = "smart_search"."assetId""#);
    if let Some(cursor) = cursor {
        let cursor = query.params.bind(cursor);
        query.wheres.push(format!("{distance} > {cursor}"));
    }
    let limit = query.params.bind(take + 1);
    let tail = format!("order by\n  {distance}\nlimit\n  {limit}");
    let (sql, params) = query.into_parts(SEARCH_ASSET_COLUMNS, &tail);
    Ok(paginate(
        in_clip_transaction(pool, sql, params).await?,
        take,
    ))
}

pub async fn search_statistics_v3(
    executor: impl PgExecutor<'_>,
    options: &SearchOptionsV3,
    scope: &SearchScope,
) -> Result<i64, sqlx::Error> {
    let mut query = search_asset_builder_v3(options, scope);
    query.selects.clear();
    let (sql, params) = query.into_parts(r#"count(*) as "total""#, "");
    fetch_count(executor, sql, params).await
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct ExploreCityRow {
    pub data: Uuid,
    pub value: String,
}

pub async fn get_asset_id_by_city(
    executor: impl PgExecutor<'_>,
    owner_id: Uuid,
    min_assets_per_field: i64,
    max_fields: i64,
) -> Result<Vec<ExploreCityRow>, sqlx::Error> {
    sqlx::query_as(
        r#"with
  "cities" as (
    select
      "city"
    from
      "asset_exif"
    where
      "city" is not null
    group by
      "city"
    having
      count("assetId") >= $1
  )
select distinct
  on ("asset_exif"."city") "assetId" as "data",
  "asset_exif"."city" as "value"
from
  "asset"
  inner join "asset_exif" on "asset"."id" = "asset_exif"."assetId"
  inner join "cities" on "asset_exif"."city" = "cities"."city"
where
  "ownerId" = $2::uuid
  and "visibility" = 'timeline'
  and "type" = 'IMAGE'
  and "deletedAt" is null
limit
  $3"#,
    )
    .bind(min_assets_per_field)
    .bind(owner_id)
    .bind(max_fields)
    .fetch_all(executor)
    .await
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct ExploreRecentRow {
    pub data: Uuid,
    pub value: DateTime<Utc>,
}

pub async fn get_recently_created_asset_ids(
    executor: impl PgExecutor<'_>,
    owner_id: Uuid,
    max_assets: i64,
) -> Result<Vec<ExploreRecentRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select
  "id" as "data",
  "createdAt" as "value"
from
  "asset"
where
  "ownerId" = $1::uuid
  and "asset"."visibility" = 'timeline'
  and "type" = 'IMAGE'
  and "deletedAt" is null
order by
  "value" desc
limit
  $2"#,
    )
    .bind(owner_id)
    .bind(max_assets)
    .fetch_all(executor)
    .await
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct PersonSearchRow {
    #[sqlx(rename = "personGroupId")]
    pub person_group_id: Uuid,
    pub name: String,
    #[sqlx(rename = "birthDate")]
    pub birth_date: Option<NaiveDate>,
    #[sqlx(rename = "thumbnailPath")]
    pub thumbnail_path: String,
    #[sqlx(rename = "isHidden")]
    pub is_hidden: bool,
    #[sqlx(rename = "isFavorite")]
    pub is_favorite: bool,
    pub color: Option<String>,
    #[sqlx(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
    #[sqlx(rename = "otherPeople")]
    pub other_people: Json<Vec<Value>>,
    #[sqlx(rename = "sharedBy")]
    pub shared_by: Json<Vec<Value>>,
    #[sqlx(rename = "sharedWith")]
    pub shared_with: Json<Vec<Value>>,
}

pub async fn get_people_by_name(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
    person_name: &str,
    with_hidden: bool,
) -> Result<Vec<PersonSearchRow>, sqlx::Error> {
    let hidden = if with_hidden {
        ""
    } else {
        "\n  and \"person\".\"isHidden\" = false"
    };
    let sql = format!(
        r#"select
  "person".*,
  (
    select
      coalesce(json_agg(agg), '[]')
    from
      (
        select
          "person_user"."sharedById",
          "person_user"."role",
          "other"."name",
          "other"."birthDate"
        from
          "person" as "other"
          inner join "person_user" on "person_user"."personGroupId" = "other"."personGroupId"
          and "person_user"."sharedById" = "other"."ownerId"
          and "person_user"."sharedWithId" = $1
        where
          "other"."personGroupId" = "person"."personGroupId"
      ) as agg
  ) as "otherPeople",
  (
    select
      coalesce(json_agg(agg), '[]')
    from
      (
        select
          "id",
          "name",
          "email",
          "avatarColor",
          "profileImagePath",
          "profileChangedAt",
          "person_user"."role"
        from
          "person_user"
          inner join "user" on "user"."id" = "person_user"."sharedById"
          and "user"."deletedAt" is null
        where
          "person_user"."personGroupId" = "person"."personGroupId"
          and "person_user"."sharedWithId" = $1
        order by
          "user"."name"
      ) as agg
  ) as "sharedBy",
  (
    select
      coalesce(json_agg(agg), '[]')
    from
      (
        select
          "id",
          "name",
          "email",
          "avatarColor",
          "profileImagePath",
          "profileChangedAt",
          "person_user"."role"
        from
          "person_user"
          inner join "user" on "user"."id" = "person_user"."sharedWithId"
          and "user"."deletedAt" is null
        where
          "person_user"."personGroupId" = "person"."personGroupId"
          and "person_user"."sharedById" = $1
        order by
          "user"."name"
      ) as agg
  ) as "sharedWith"
from
  "person"
where
  "person"."ownerId" = $1
  and f_unaccent ("person"."name") %> (
    select
      f_unaccent ($2)
    where
      set_config('pg_trgm.word_similarity_threshold', '0.5', true) is not null
  ){hidden}
order by
  f_unaccent ("person"."name") <->>> f_unaccent ($2)
limit
  100"#
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(user_id)
        .bind(person_name)
        .fetch_all(executor)
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenizes_latin_and_cjk() {
        assert_eq!(
            tokenize_for_search("  hello   world "),
            vec!["hello", "world"]
        );
        assert_eq!(
            tokenize_for_search("東京タワー"),
            vec!["東京", "京タ", "タワ", "ワー"]
        );
        assert_eq!(tokenize_for_search("a東b"), vec!["a", "東", "b"]);
        assert_eq!(tokenize_for_search("café\tbar"), vec!["café", "bar"]);
        assert!(tokenize_for_search("").is_empty());
    }

    #[test]
    fn paginates() {
        let page = paginate(vec![1, 2, 3], 2);
        assert_eq!(page.items, vec![1, 2]);
        assert!(page.has_next_page);
        let page = paginate(vec![1, 2], 2);
        assert!(!page.has_next_page);
    }

    #[test]
    fn renders_query() {
        let mut query = AssetQuery::default();
        query.join("inner join x");
        query.join("inner join x");
        query.wheres.push("a".to_owned());
        query.wheres.push("b".to_owned());
        assert_eq!(
            query.render("1", "limit 1"),
            "select\n  1\nfrom\n  \"asset\"\n  inner join x\nwhere\n  a\n  and b\nlimit 1"
        );
    }

    #[test]
    fn v3_builder_orders_clauses() {
        let options = SearchOptionsV3 {
            with_stacked: Some(false),
            ..SearchOptionsV3::default()
        };
        let scope = SearchScope {
            user_ids: vec![Uuid::nil()],
            locked_owner_id: Uuid::nil(),
            viewing_user_id: None,
        };
        let query = search_asset_builder_v3(&options, &scope);
        assert_eq!(query.wheres.len(), 3);
        assert!(query.wheres[0].contains("ownerId"));
        assert!(query.wheres[2].contains("stackId"));
    }
}
