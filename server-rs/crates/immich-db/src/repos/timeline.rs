use chrono::{DateTime, Utc};
use sqlx::postgres::PgRow;
use sqlx::{PgExecutor, Postgres, QueryBuilder, Row};
use uuid::Uuid;

pub const VISIBILITY_TIMELINE: &str = "timeline";

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoundingBox {
    pub west: f64,
    pub south: f64,
    pub east: f64,
    pub north: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BucketOrder {
    Asc,
    #[default]
    Desc,
}

impl BucketOrder {
    const fn sql(self) -> &'static str {
        match self {
            BucketOrder::Asc => "asc",
            BucketOrder::Desc => "desc",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct TimeBucketOptions {
    pub is_favorite: Option<bool>,
    pub is_trashed: bool,
    pub album_id: Option<Uuid>,
    pub tag_id: Option<Uuid>,
    pub person_id: Option<Uuid>,
    pub user_ids: Option<Vec<Uuid>>,
    pub with_stacked: bool,
    pub visibility: Option<&'static str>,
    pub with_coordinates: bool,
    pub has_coordinates: Option<bool>,
    pub bbox: Option<BoundingBox>,
    pub order: BucketOrder,
    pub order_by_created_at: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct TimeBucketItem {
    #[sqlx(rename = "timeBucket")]
    pub time_bucket: String,
    pub count: i64,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct TimeBucketAssets {
    pub duration: Vec<Option<i32>>,
    pub id: Vec<Uuid>,
    pub visibility: Vec<String>,
    pub is_favorite: Vec<bool>,
    pub is_image: Vec<bool>,
    pub is_trashed: Vec<bool>,
    pub live_photo_video_id: Vec<Option<Uuid>>,
    pub file_created_at: String,
    pub local_offset_hours: Vec<String>,
    pub created_at: String,
    pub owner_id: Vec<Uuid>,
    pub projection_type: Vec<Option<String>>,
    pub ratio: Vec<String>,
    pub status: Vec<String>,
    pub thumbhash: Vec<Option<String>>,
    pub city: Option<Vec<Option<String>>>,
    pub country: Option<Vec<Option<String>>>,
    pub latitude: Option<Vec<Option<String>>>,
    pub longitude: Option<Vec<Option<String>>>,
    pub stack: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct CalendarHeatmapItem {
    pub date: DateTime<Utc>,
    pub count: i64,
}

fn truncated_date(order_by_created_at: bool, size: &str) -> String {
    let column = if order_by_created_at {
        r#""asset"."createdAt""#
    } else {
        r#""localDateTime""#
    };
    format!("date_trunc('{size}', {column} AT TIME ZONE 'UTC') AT TIME ZONE 'UTC'")
}

struct BoundingCircle {
    center_latitude: f64,
    center_longitude: f64,
}

fn bounding_circle(bbox: &BoundingBox) -> BoundingCircle {
    let east_unwrapped = if bbox.west <= bbox.east {
        bbox.east
    } else {
        bbox.east + 360.0
    };
    BoundingCircle {
        center_longitude: (((bbox.west + east_unwrapped) / 2.0 + 540.0) % 360.0) - 180.0,
        center_latitude: (bbox.south + bbox.north) / 2.0,
    }
}

fn push_center(builder: &mut QueryBuilder<Postgres>, circle: &BoundingCircle) {
    builder
        .push("ll_to_earth_public(")
        .push_bind(circle.center_latitude)
        .push(", ")
        .push_bind(circle.center_longitude)
        .push(")");
}

fn push_corner_distance(
    builder: &mut QueryBuilder<Postgres>,
    circle: &BoundingCircle,
    latitude: f64,
    longitude: f64,
) {
    builder.push("earth_distance(");
    push_center(builder, circle);
    builder
        .push(", ll_to_earth_public(")
        .push_bind(latitude)
        .push(", ")
        .push_bind(longitude)
        .push("))");
}

fn push_bbox(builder: &mut QueryBuilder<Postgres>, bbox: &BoundingBox) {
    let circle = bounding_circle(bbox);
    builder.push(" and earth_box(");
    push_center(builder, &circle);
    builder.push(", greatest(");
    push_corner_distance(builder, &circle, bbox.south, bbox.west);
    builder.push(", ");
    push_corner_distance(builder, &circle, bbox.south, bbox.east);
    builder.push(", ");
    push_corner_distance(builder, &circle, bbox.north, bbox.west);
    builder.push(", ");
    push_corner_distance(builder, &circle, bbox.north, bbox.east);
    builder.push(")) @> ll_to_earth_public(asset_exif.latitude, asset_exif.longitude)");
    builder
        .push(r#" and "asset_exif"."latitude" >= "#)
        .push_bind(bbox.south)
        .push(r#" and "asset_exif"."latitude" <= "#)
        .push_bind(bbox.north);
    if bbox.west <= bbox.east {
        builder
            .push(r#" and "asset_exif"."longitude" >= "#)
            .push_bind(bbox.west)
            .push(r#" and "asset_exif"."longitude" <= "#)
            .push_bind(bbox.east);
    } else {
        builder
            .push(r#" and ("asset_exif"."longitude" >= "#)
            .push_bind(bbox.west)
            .push(r#" or "asset_exif"."longitude" <= "#)
            .push_bind(bbox.east)
            .push(")");
    }
}

fn push_has_people_join(builder: &mut QueryBuilder<Postgres>, person_id: Uuid) {
    builder
        .push(
            r#" inner join (select "assetId" from "asset_face" where "personGroupId" = any("#,
        )
        .push_bind(vec![person_id])
        .push(
            r#"::uuid[]) and "deletedAt" is null and "isVisible" is true group by "assetId" having count(distinct "personGroupId") = 1) as "has_people" on "has_people"."assetId" = "asset"."id""#,
        );
}

fn push_visibility(builder: &mut QueryBuilder<Postgres>, visibility: Option<&'static str>) {
    match visibility {
        None => {
            builder.push(r#" and "asset"."visibility" in ('archive', 'timeline')"#);
        }
        Some(visibility) => {
            builder
                .push(r#" and "asset"."visibility" = "#)
                .push_bind(visibility)
                .push("::asset_visibility_enum");
        }
    }
}

fn push_owner_filter(
    builder: &mut QueryBuilder<Postgres>,
    options: &TimeBucketOptions,
    auth_user_id: Uuid,
) {
    let Some(user_ids) = &options.user_ids else {
        return;
    };
    builder
        .push(r#" and ("asset"."ownerId" = any("#)
        .push_bind(user_ids.clone())
        .push("::uuid[])");
    if options.person_id.is_some() {
        builder
            .push(r#" or exists (select 1 as "exists" from "album_asset" inner join "album" on "album"."id" = "album_asset"."albumId" and "album"."deletedAt" is null inner join "album_user" on "album_user"."albumId" = "album"."id" and "album_user"."userId" = "#)
            .push_bind(auth_user_id)
            .push(r#" where "album_asset"."assetId" = "asset"."id")"#);
    }
    builder.push(")");
}

fn push_common_filters(builder: &mut QueryBuilder<Postgres>, options: &TimeBucketOptions) {
    if let Some(is_favorite) = options.is_favorite {
        builder
            .push(r#" and "asset"."isFavorite" = "#)
            .push_bind(is_favorite);
    }
    if let Some(tag_id) = options.tag_id {
        builder
            .push(r#" and exists (select from "tag_closure" inner join "tag_asset" on "tag_asset"."tagId" = "tag_closure"."id_descendant" where "tag_asset"."assetId" = "asset"."id" and "tag_closure"."id_ancestor" = "#)
            .push_bind(tag_id)
            .push(")");
    }
    if let Some(has_coordinates) = options.has_coordinates {
        builder.push(r#" and exists (select from "asset_exif" where "asset_exif"."assetId" = "asset"."id" and "#);
        builder.push(if has_coordinates {
            r#"("asset_exif"."latitude" is not null and "asset_exif"."longitude" is not null))"#
        } else {
            r#"("asset_exif"."latitude" is null or "asset_exif"."longitude" is null))"#
        });
    }
}

fn deleted_filter(is_trashed: bool) -> &'static str {
    if is_trashed {
        r#""asset"."deletedAt" is not null"#
    } else {
        r#""asset"."deletedAt" is null"#
    }
}

pub async fn get_time_buckets(
    executor: impl PgExecutor<'_>,
    options: &TimeBucketOptions,
    auth_user_id: Uuid,
) -> Result<Vec<TimeBucketItem>, sqlx::Error> {
    let mut builder = QueryBuilder::<Postgres>::new(r#"with "asset" as (select "#);
    builder.push(truncated_date(options.order_by_created_at, "MONTH"));
    builder.push(r#" as "timeBucket" from "asset""#);
    if options.bbox.is_some() {
        builder.push(r#" inner join "asset_exif" on "asset"."id" = "asset_exif"."assetId""#);
    }
    if options.album_id.is_some() {
        builder.push(r#" inner join "album_asset" on "asset"."id" = "album_asset"."assetId""#);
    }
    if let Some(person_id) = options.person_id {
        push_has_people_join(&mut builder, person_id);
    }
    if options.with_stacked {
        builder.push(r#" left join "stack" on "stack"."id" = "asset"."stackId" and "stack"."primaryAssetId" = "asset"."id""#);
    }
    builder.push(" where ");
    builder.push(deleted_filter(options.is_trashed));
    if options.is_trashed {
        builder.push(r#" and "asset"."status" != 'deleted'"#);
    }
    if let Some(bbox) = &options.bbox {
        push_bbox(&mut builder, bbox);
    }
    push_visibility(&mut builder, options.visibility);
    if let Some(album_id) = options.album_id {
        builder
            .push(r#" and "album_asset"."albumId" = "#)
            .push_bind(album_id);
    }
    if options.with_stacked {
        builder.push(r#" and ("asset"."stackId" is null or "stack" is not null)"#);
    }
    push_owner_filter(&mut builder, options, auth_user_id);
    push_common_filters(&mut builder, options);
    builder.push(r#") select ("timeBucket" AT TIME ZONE 'UTC')::date::text as "timeBucket", count(*) as "count" from "asset" group by "timeBucket" order by "timeBucket" "#);
    builder.push(options.order.sql());

    builder
        .build_query_as::<TimeBucketItem>()
        .fetch_all(executor)
        .await
}

pub async fn get_time_bucket(
    executor: impl PgExecutor<'_>,
    time_bucket: &str,
    options: &TimeBucketOptions,
    auth_user_id: Uuid,
    metadata_hidden: bool,
) -> Result<TimeBucketAssets, sqlx::Error> {
    let bucket = time_bucket
        .strip_prefix(['+', '-'])
        .unwrap_or(time_bucket)
        .to_owned();
    let order = options.order.sql();

    let mut builder = QueryBuilder::<Postgres>::new(
        r#"with "cte" as (select "asset"."duration", "asset"."id", "asset"."visibility", asset."isFavorite" and asset."ownerId" = "#,
    );
    builder.push_bind(auth_user_id);
    builder.push(
        r#" as "isFavorite", asset.type = 'IMAGE' as "isImage", asset."deletedAt" is not null as "isTrashed", "asset"."livePhotoVideoId", extract(epoch from (asset."localDateTime" AT TIME ZONE 'UTC' - asset."fileCreatedAt" at time zone 'UTC'))::real / 3600 as "localOffsetHours", "asset"."ownerId", "asset"."status", asset."fileCreatedAt" at time zone 'utc' as "fileCreatedAt", asset."createdAt" at time zone 'utc' as "createdAt", encode("asset"."thumbhash", 'base64') as "thumbhash", "asset_exif"."projectionType", coalesce(case when asset."height" = 0 or asset."width" = 0 then 1 else round(asset."width"::numeric / asset."height"::numeric, 3) end, 1) as "ratio""#,
    );
    if !metadata_hidden {
        builder.push(r#", "asset_exif"."city", "asset_exif"."country""#);
    }
    if options.with_coordinates {
        builder.push(r#", "asset_exif"."latitude", "asset_exif"."longitude""#);
    }
    if options.with_stacked {
        builder.push(r#", "stack""#);
    }
    builder
        .push(r#" from "asset" inner join "asset_exif" on "asset"."id" = "asset_exif"."assetId""#);
    if let Some(person_id) = options.person_id {
        push_has_people_join(&mut builder, person_id);
    }
    if options.with_stacked {
        builder.push(
            r#" left join lateral (select array[stacked."stackId"::text, count('stacked')::text] as "stack" from "asset" as "stacked" where "stacked"."stackId" = "asset"."stackId" and "stacked"."deletedAt" is null and "stacked"."visibility" = 'timeline' group by "stacked"."stackId") as "stacked_assets" on true"#,
        );
    }
    builder.push(" where ");
    builder.push(deleted_filter(options.is_trashed));
    push_visibility(&mut builder, options.visibility);
    if let Some(bbox) = &options.bbox {
        push_bbox(&mut builder, bbox);
    }
    if options.order_by_created_at {
        builder
            .push(r#" and "asset"."createdAt" >= "#)
            .push_bind(bucket.clone())
            .push(r#"::timestamp AT TIME ZONE 'UTC' and "asset"."createdAt" < ("#)
            .push_bind(bucket)
            .push(r#"::timestamp + interval '1 month') AT TIME ZONE 'UTC'"#);
    } else {
        builder
            .push(" and ")
            .push(truncated_date(false, "MONTH"))
            .push(" = ")
            .push_bind(bucket)
            .push("::timestamptz");
    }
    if let Some(album_id) = options.album_id {
        builder
            .push(r#" and exists (select from "album_asset" where "album_asset"."assetId" = "asset"."id" and "album_asset"."albumId" = "#)
            .push_bind(album_id)
            .push(")");
    }
    push_owner_filter(&mut builder, options, auth_user_id);
    if options.with_stacked {
        builder.push(r#" and not exists (select from "stack" where "stack"."id" = "asset"."stackId" and "stack"."primaryAssetId" != "asset"."id")"#);
    }
    if options.is_trashed {
        builder.push(r#" and "asset"."status" != 'deleted'"#);
    }
    push_common_filters(&mut builder, options);
    let primary_order = if options.order_by_created_at {
        r#""createdAt""#
    } else {
        r#"(asset."localDateTime" AT TIME ZONE 'UTC')::date"#
    };
    builder.push(format!(
        r#" order by {primary_order} {order}, "asset"."fileCreatedAt" {order}, "asset"."originalFileName" {order})"#
    ));
    builder.push(
        r#", "agg" as (select coalesce(array_agg("duration"), '{}') as "duration", coalesce(array_agg("id"), '{}') as "id", coalesce(array_agg("visibility"), '{}') as "visibility", coalesce(array_agg("isFavorite"), '{}') as "isFavorite", coalesce(array_agg("isImage"), '{}') as "isImage", coalesce(array_agg("isTrashed"), '{}') as "isTrashed", coalesce(array_agg("livePhotoVideoId"), '{}') as "livePhotoVideoId", coalesce(array_agg("fileCreatedAt"), '{}') as "fileCreatedAt", coalesce(array_agg("localOffsetHours"), '{}') as "localOffsetHours", coalesce(array_agg("createdAt"), '{}') as "createdAt", coalesce(array_agg("ownerId"), '{}') as "ownerId", coalesce(array_agg("projectionType"), '{}') as "projectionType", coalesce(array_agg("ratio"), '{}') as "ratio", coalesce(array_agg("status"), '{}') as "status", coalesce(array_agg("thumbhash"), '{}') as "thumbhash""#,
    );
    if !metadata_hidden {
        builder.push(r#", coalesce(array_agg("city"), '{}') as "city", coalesce(array_agg("country"), '{}') as "country""#);
    }
    if options.with_coordinates {
        builder.push(r#", coalesce(array_agg("latitude"), '{}') as "latitude", coalesce(array_agg("longitude"), '{}') as "longitude""#);
    }
    if options.with_stacked {
        builder.push(r#", coalesce(json_agg("stack"), '[]') as "stack""#);
    }
    builder.push(
        r#" from "cte") select "duration", "id", "visibility"::text[] as "visibility", "isFavorite", "isImage", "isTrashed", "livePhotoVideoId", to_json("fileCreatedAt")::text as "fileCreatedAt", "localOffsetHours"::text[] as "localOffsetHours", to_json("createdAt")::text as "createdAt", "ownerId", "projectionType"::text[] as "projectionType", "ratio"::text[] as "ratio", "status"::text[] as "status", "thumbhash""#,
    );
    if !metadata_hidden {
        builder.push(r#", "city"::text[] as "city", "country"::text[] as "country""#);
    }
    if options.with_coordinates {
        builder.push(r#", "latitude"::text[] as "latitude", "longitude"::text[] as "longitude""#);
    }
    if options.with_stacked {
        builder.push(r#", "stack"::text as "stack""#);
    }
    builder.push(r#" from "agg""#);

    let row = builder.build().fetch_one(executor).await?;
    decode_assets(
        &row,
        !metadata_hidden,
        options.with_coordinates,
        options.with_stacked,
    )
}

fn optional<'r, T>(row: &'r PgRow, enabled: bool, name: &str) -> Result<Option<T>, sqlx::Error>
where
    T: sqlx::Decode<'r, Postgres> + sqlx::Type<Postgres>,
{
    if enabled {
        row.try_get(name).map(Some)
    } else {
        Ok(None)
    }
}

fn decode_assets(
    row: &PgRow,
    with_location: bool,
    with_coordinates: bool,
    with_stacked: bool,
) -> Result<TimeBucketAssets, sqlx::Error> {
    Ok(TimeBucketAssets {
        duration: row.try_get("duration")?,
        id: row.try_get("id")?,
        visibility: row.try_get("visibility")?,
        is_favorite: row.try_get("isFavorite")?,
        is_image: row.try_get("isImage")?,
        is_trashed: row.try_get("isTrashed")?,
        live_photo_video_id: row.try_get("livePhotoVideoId")?,
        file_created_at: row.try_get("fileCreatedAt")?,
        local_offset_hours: row.try_get("localOffsetHours")?,
        created_at: row.try_get("createdAt")?,
        owner_id: row.try_get("ownerId")?,
        projection_type: row.try_get("projectionType")?,
        ratio: row.try_get("ratio")?,
        status: row.try_get("status")?,
        thumbhash: row.try_get("thumbhash")?,
        city: optional(row, with_location, "city")?,
        country: optional(row, with_location, "country")?,
        latitude: optional(row, with_coordinates, "latitude")?,
        longitude: optional(row, with_coordinates, "longitude")?,
        stack: optional(row, with_stacked, "stack")?,
    })
}

pub async fn get_partner_ids(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
    timeline_enabled: bool,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        r#"select distinct "partner"."sharedById" from "partner" inner join "user" as "sharedBy" on "partner"."sharedById" = "sharedBy"."id" and "sharedBy"."deletedAt" is null inner join "user" as "sharedWith" on "partner"."sharedWithId" = "sharedWith"."id" and "sharedWith"."deletedAt" is null where "partner"."sharedWithId" = $1 and ($2 = false or "partner"."inTimeline" = true)"#,
    )
    .bind(user_id)
    .bind(timeline_enabled)
    .fetch_all(executor)
    .await
}

pub async fn get_calendar_heatmap(
    executor: impl PgExecutor<'_>,
    owner_id: Uuid,
    from: DateTime<Utc>,
    to: DateTime<Utc>,
    by_taken: bool,
) -> Result<Vec<CalendarHeatmapItem>, sqlx::Error> {
    let (date, column) = if by_taken {
        (
            r#"date_trunc('DAY', "localDateTime" AT TIME ZONE 'UTC') AT TIME ZONE 'UTC'"#,
            r#""localDateTime""#,
        )
    } else {
        (
            r#"date_trunc('DAY', "asset"."createdAt" AT TIME ZONE 'UTC') AT TIME ZONE 'UTC'"#,
            r#""createdAt""#,
        )
    };
    let mut builder = QueryBuilder::<Postgres>::new(format!(
        r#"select {date} as "date", count(*) as "count" from "asset" where "ownerId" = "#
    ));
    builder
        .push_bind(owner_id)
        .push(format!(" and {column} >= "))
        .push_bind(from)
        .push(format!(" and {column} < "))
        .push_bind(to)
        .push(format!(
            r#" and "deletedAt" is null group by {date} order by "date" asc"#
        ));
    builder
        .build_query_as::<CalendarHeatmapItem>()
        .fetch_all(executor)
        .await
}
