use chrono::{DateTime, Utc};
use sqlx::{PgExecutor, Postgres, QueryBuilder};
use uuid::Uuid;

pub const REVERSE_GEOCODE_MAX_DISTANCE: f64 = 25_000.0;

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct MapMarkerRow {
    pub id: Uuid,
    pub lat: f64,
    pub lon: f64,
    pub city: Option<String>,
    pub state: Option<String>,
    pub country: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct MapMarkerSearchOptions {
    pub is_archived: Option<bool>,
    pub is_favorite: Option<bool>,
    pub file_created_after: Option<DateTime<Utc>>,
    pub file_created_before: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct GeodataPlaceRow {
    pub name: String,
    #[sqlx(rename = "countryCode")]
    pub country_code: String,
    #[sqlx(rename = "admin1Name")]
    pub admin1_name: Option<String>,
}

fn map_markers_query() -> QueryBuilder<Postgres> {
    QueryBuilder::new(
        r#"select "id", "asset_exif"."latitude" as "lat", "asset_exif"."longitude" as "lon", "asset_exif"."city", "asset_exif"."state", "asset_exif"."country" from "asset" inner join "asset_exif" on "asset"."id" = "asset_exif"."assetId" and "asset_exif"."latitude" is not null and "asset_exif"."longitude" is not null"#,
    )
}

pub async fn get_album_map_markers(
    executor: impl PgExecutor<'_>,
    album_id: Uuid,
) -> sqlx::Result<Vec<MapMarkerRow>> {
    let mut query = map_markers_query();
    query.push(r#" inner join "album_asset" on "asset"."id" = "album_asset"."assetId" where "asset"."deletedAt" is null and "album_asset"."albumId" = "#);
    query.push_bind(album_id);
    query.push(r#" order by "fileCreatedAt" desc"#);
    query
        .build_query_as()
        .persistent(false)
        .fetch_all(executor)
        .await
}

pub async fn get_map_markers(
    executor: impl PgExecutor<'_>,
    auth_user_id: Uuid,
    owner_ids: &[Uuid],
    album_ids: &[Uuid],
    options: &MapMarkerSearchOptions,
) -> sqlx::Result<Vec<MapMarkerRow>> {
    let mut query = map_markers_query();
    query.push(r#" where "asset"."deletedAt" is null"#);
    if options.is_archived == Some(true) {
        query.push(r#" and ("asset"."visibility" = 'timeline' or ("asset"."ownerId" = "#);
        query.push_bind(auth_user_id);
        query.push(r#" and "asset"."visibility" = 'archive'))"#);
    } else {
        query.push(r#" and "asset"."visibility" = 'timeline'"#);
    }
    if let Some(is_favorite) = options.is_favorite {
        query.push(r#" and "isFavorite" = "#);
        query.push_bind(is_favorite);
    }
    if let Some(after) = options.file_created_after {
        query.push(r#" and "fileCreatedAt" >= "#);
        query.push_bind(after);
    }
    if let Some(before) = options.file_created_before {
        query.push(r#" and "fileCreatedAt" <= "#);
        query.push_bind(before);
    }
    let mut expressions = Vec::new();
    if !owner_ids.is_empty() {
        expressions.push(OwnerFilter::Owners(owner_ids));
    }
    if !album_ids.is_empty() {
        expressions.push(OwnerFilter::Albums(album_ids));
    }
    if expressions.is_empty() {
        query.push(" and false");
    } else {
        query.push(" and (");
        for (index, expression) in expressions.into_iter().enumerate() {
            if index > 0 {
                query.push(" or ");
            }
            match expression {
                OwnerFilter::Owners(ids) => {
                    query.push(r#""ownerId" = any("#);
                    query.push_bind(ids.to_vec());
                    query.push("::uuid[])");
                }
                OwnerFilter::Albums(ids) => {
                    query.push(r#"exists (select from "album_asset" where "asset"."id" = "album_asset"."assetId" and "album_asset"."albumId" = any("#);
                    query.push_bind(ids.to_vec());
                    query.push("::uuid[]))");
                }
            }
        }
        query.push(")");
    }
    query.push(r#" order by "fileCreatedAt" desc"#);
    query
        .build_query_as()
        .persistent(false)
        .fetch_all(executor)
        .await
}

enum OwnerFilter<'a> {
    Owners(&'a [Uuid]),
    Albums(&'a [Uuid]),
}

pub async fn get_partner_ids(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar(
        r#"select "partner"."sharedById" from "partner" inner join "user" as "sharedBy" on "partner"."sharedById" = "sharedBy"."id" and "sharedBy"."deletedAt" is null inner join "user" as "sharedWith" on "partner"."sharedWithId" = "sharedWith"."id" and "sharedWith"."deletedAt" is null where "partner"."sharedWithId" = $1"#,
    )
    .bind(user_id)
    .fetch_all(executor)
    .await
}

pub async fn get_album_ids(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar(
        r#"select "album"."id" from "album" inner join "album_user" on "album_user"."albumId" = "album"."id" and "album_user"."userId" = $1 where "album"."deletedAt" is null order by "album"."createdAt" desc"#,
    )
    .bind(user_id)
    .fetch_all(executor)
    .await
}

pub async fn reverse_geocode_place(
    executor: impl PgExecutor<'_>,
    latitude: f64,
    longitude: f64,
) -> sqlx::Result<Option<GeodataPlaceRow>> {
    sqlx::query_as(
        r#"select "name", "countryCode", "admin1Name" from "geodata_places" where earth_box(ll_to_earth_public($1, $2), $3) @> ll_to_earth_public(latitude, longitude) order by (earth_distance(ll_to_earth_public($1, $2), ll_to_earth_public(latitude, longitude))) limit 1"#,
    )
    .bind(latitude)
    .bind(longitude)
    .bind(REVERSE_GEOCODE_MAX_DISTANCE)
    .fetch_optional(executor)
    .await
}

pub async fn reverse_geocode_country(
    executor: impl PgExecutor<'_>,
    latitude: f64,
    longitude: f64,
) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar(
        r#"select "admin_a3" from "naturalearth_countries" where "coordinates" @> point($1, $2) limit 1"#,
    )
    .bind(longitude)
    .bind(latitude)
    .fetch_optional(executor)
    .await
}
