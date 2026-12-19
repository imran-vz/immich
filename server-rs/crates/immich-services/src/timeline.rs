use std::collections::HashMap;
use std::str::FromStr;

use chrono::{Duration, NaiveDate, Utc};
use immich_core::{ApiError, ApiResult};
use immich_db::repos::timeline::{
    self as repo, BoundingBox, BucketOrder, TimeBucketAssets, TimeBucketOptions,
};
use immich_db::repos::user::UserFindOptions;
use immich_openapi::{
    AssetOrder, AssetOrderBy, AssetVisibility, CalendarHeatmapResponseDto,
    CalendarHeatmapResponseDtoSeriesItem, CalendarHeatmapType, GetTimeBucketParams,
    GetTimeBucketsParams, Permission, TimeBucketAssetResponseDto, TimeBucketsResponseDto, js,
};
use serde::de::DeserializeOwned;
use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};
use serde_json::value::RawValue;
use uuid::Uuid;

use crate::access::{require_access, require_elevated_permission};
use crate::auth::Auth;
use crate::ctx::Ctx;
use crate::user::find_or_fail;

const OTHER_USERS_ERROR: &str = "Only non-archived, non-trashed, non-favorited, non-locked assets can be requested for other users";

#[derive(Debug, Clone, Default, PartialEq)]
pub struct TimeBucketQuery {
    pub user_id: Option<Uuid>,
    pub album_id: Option<Uuid>,
    pub person_id: Option<Uuid>,
    pub tag_id: Option<Uuid>,
    pub is_favorite: Option<bool>,
    pub is_trashed: Option<bool>,
    pub with_stacked: Option<bool>,
    pub with_partners: Option<bool>,
    pub order: Option<AssetOrder>,
    pub order_by: Option<AssetOrderBy>,
    pub visibility: Option<AssetVisibility>,
    pub with_coordinates: Option<bool>,
    pub has_coordinates: Option<bool>,
    pub bbox: Option<String>,
}

impl From<GetTimeBucketsParams> for TimeBucketQuery {
    fn from(dto: GetTimeBucketsParams) -> Self {
        Self {
            user_id: dto.user_id,
            album_id: dto.album_id,
            person_id: dto.person_id,
            tag_id: dto.tag_id,
            is_favorite: dto.is_favorite,
            is_trashed: dto.is_trashed,
            with_stacked: dto.with_stacked,
            with_partners: dto.with_partners,
            order: dto.order,
            order_by: dto.order_by,
            visibility: dto.visibility,
            with_coordinates: dto.with_coordinates,
            has_coordinates: dto.has_coordinates,
            bbox: dto.bbox,
        }
    }
}

impl From<&GetTimeBucketParams> for TimeBucketQuery {
    fn from(dto: &GetTimeBucketParams) -> Self {
        Self {
            user_id: dto.user_id,
            album_id: dto.album_id,
            person_id: dto.person_id,
            tag_id: dto.tag_id,
            is_favorite: dto.is_favorite,
            is_trashed: dto.is_trashed,
            with_stacked: dto.with_stacked,
            with_partners: dto.with_partners,
            order: dto.order,
            order_by: dto.order_by,
            visibility: dto.visibility,
            with_coordinates: dto.with_coordinates,
            has_coordinates: dto.has_coordinates,
            bbox: dto.bbox.clone(),
        }
    }
}

pub async fn get_time_buckets(
    ctx: &Ctx,
    auth: &Auth,
    dto: GetTimeBucketsParams,
) -> ApiResult<Vec<TimeBucketsResponseDto>> {
    let mut query = TimeBucketQuery::from(dto);
    time_bucket_checks(ctx, auth, &mut query).await?;
    let options = build_time_bucket_options(ctx, auth, &query).await?;
    let buckets = repo::get_time_buckets(&ctx.db.api, &options, auth.user.id).await?;
    Ok(buckets
        .into_iter()
        .map(|bucket| TimeBucketsResponseDto {
            count: bucket.count,
            time_bucket: bucket.time_bucket,
        })
        .collect())
}

#[derive(Debug, Clone, PartialEq)]
pub struct TimeBucketAssetsResponse {
    pub assets: TimeBucketAssetResponseDto,
    pub status: Vec<String>,
    pub numbers: TimeBucketNumbers,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TimeBucketNumbers {
    pub ratio: Vec<String>,
    pub local_offset_hours: Vec<String>,
    pub latitude: Option<Vec<Option<String>>>,
    pub longitude: Option<Vec<Option<String>>>,
}

impl TimeBucketNumbers {
    fn postgres_text(&self, key: &str) -> Option<Vec<Option<&str>>> {
        match key {
            "ratio" => Some(self.ratio.iter().map(|text| Some(text.as_str())).collect()),
            "localOffsetHours" => Some(
                self.local_offset_hours
                    .iter()
                    .map(|text| Some(text.as_str()))
                    .collect(),
            ),
            "latitude" => self
                .latitude
                .as_ref()
                .map(|values| values.iter().map(Option::as_deref).collect()),
            "longitude" => self
                .longitude
                .as_ref()
                .map(|values| values.iter().map(Option::as_deref).collect()),
            _ => None,
        }
    }
}

impl Serialize for TimeBucketAssetsResponse {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let value = serde_json::to_value(&self.assets).map_err(serde::ser::Error::custom)?;
        let serde_json::Value::Object(fields) = value else {
            return value.serialize(serializer);
        };
        let mut map = serializer.serialize_map(Some(fields.len() + 1))?;
        for (key, value) in &fields {
            if let Some(texts) = self.numbers.postgres_text(key) {
                let raw = texts
                    .into_iter()
                    .map(|text| {
                        text.map(|text| RawValue::from_string(text.to_owned()))
                            .transpose()
                    })
                    .collect::<Result<Vec<_>, _>>()
                    .map_err(serde::ser::Error::custom)?;
                map.serialize_entry(key, &raw)?;
            } else {
                map.serialize_entry(key, value)?;
            }
            if key == "ratio" {
                map.serialize_entry("status", &self.status)?;
            }
        }
        map.end()
    }
}

pub async fn get_time_bucket(
    ctx: &Ctx,
    auth: &Auth,
    dto: GetTimeBucketParams,
) -> ApiResult<TimeBucketAssetsResponse> {
    let mut query = TimeBucketQuery::from(&dto);
    time_bucket_checks(ctx, auth, &mut query).await?;
    let options = build_time_bucket_options(ctx, auth, &query).await?;
    let assets = repo::get_time_bucket(
        &ctx.db.api,
        &dto.time_bucket,
        &options,
        auth.user.id,
        auth.is_metadata_hidden(),
    )
    .await?;
    time_bucket_response(assets)
}

fn time_bucket_response(assets: TimeBucketAssets) -> ApiResult<TimeBucketAssetsResponse> {
    let status = assets.status.clone();
    let numbers = TimeBucketNumbers {
        ratio: assets.ratio.clone(),
        local_offset_hours: assets.local_offset_hours.clone(),
        latitude: assets.latitude.clone(),
        longitude: assets.longitude.clone(),
    };
    Ok(TimeBucketAssetsResponse {
        assets: map_time_bucket_assets(assets)?,
        status,
        numbers,
    })
}

pub async fn time_bucket_checks(
    ctx: &Ctx,
    auth: &Auth,
    dto: &mut TimeBucketQuery,
) -> ApiResult<()> {
    if dto.visibility == Some(AssetVisibility::Locked) {
        require_elevated_permission(auth)?;
    }

    if let Some(album_id) = dto.album_id {
        require_access(ctx, auth, Permission::AlbumRead, &[album_id]).await?;
    } else if dto.user_id.is_none() {
        dto.user_id = Some(auth.user.id);
    }

    if let Some(user_id) = dto.user_id {
        require_access(ctx, auth, Permission::TimelineRead, &[user_id]).await?;
    }

    let includes_other_users = dto.with_partners == Some(true)
        || dto.user_id.is_some_and(|user_id| user_id != auth.user.id);
    if includes_other_users {
        let visibility = *dto.visibility.get_or_insert(AssetVisibility::Timeline);
        if visibility != AssetVisibility::Timeline
            || dto.is_trashed == Some(true)
            || dto.is_favorite.is_some()
        {
            return Err(ApiError::bad_request(OTHER_USERS_ERROR));
        }
    }

    if let Some(tag_id) = dto.tag_id {
        require_access(ctx, auth, Permission::TagRead, &[tag_id]).await?;
    }

    if auth.is_metadata_hidden() {
        dto.with_coordinates = Some(false);
        dto.has_coordinates = None;
    }

    Ok(())
}

pub fn parse_bbox(value: &str) -> Option<BoundingBox> {
    let parts: Vec<f64> = value.split(',').map(js::string_to_number).collect();
    match parts.as_slice() {
        [west, south, east, north] => Some(BoundingBox {
            west: *west,
            south: *south,
            east: *east,
            north: *north,
        }),
        _ => None,
    }
}

async fn build_time_bucket_options(
    ctx: &Ctx,
    auth: &Auth,
    dto: &TimeBucketQuery,
) -> ApiResult<TimeBucketOptions> {
    let user_ids = match dto.user_id {
        Some(user_id) => {
            let mut user_ids = vec![user_id];
            if dto.with_partners == Some(true) {
                let partner_ids =
                    repo::get_partner_ids(&ctx.db.api, auth.user.id, dto.person_id.is_none())
                        .await?;
                user_ids.extend(partner_ids);
            }
            Some(user_ids)
        }
        None => None,
    };

    Ok(TimeBucketOptions {
        is_favorite: dto.is_favorite,
        is_trashed: dto.is_trashed == Some(true),
        album_id: dto.album_id,
        tag_id: dto.tag_id,
        person_id: dto.person_id,
        user_ids,
        with_stacked: dto.with_stacked == Some(true),
        visibility: dto.visibility.map(AssetVisibility::as_str),
        with_coordinates: dto.with_coordinates == Some(true),
        has_coordinates: dto.has_coordinates,
        bbox: dto.bbox.as_deref().and_then(parse_bbox),
        order: match dto.order {
            Some(AssetOrder::Asc) => BucketOrder::Asc,
            Some(AssetOrder::Desc) | None => BucketOrder::Desc,
        },
        order_by_created_at: dto.order_by == Some(AssetOrderBy::CreatedAt),
    })
}

fn parse_json<T: DeserializeOwned>(text: &str) -> ApiResult<T> {
    serde_json::from_str(text).map_err(ApiError::internal)
}

fn parse_number(text: &str) -> ApiResult<f64> {
    f64::from_str(text).map_err(ApiError::internal)
}

fn parse_numbers(values: &[String]) -> ApiResult<Vec<f64>> {
    values.iter().map(|value| parse_number(value)).collect()
}

fn parse_optional_numbers(
    values: Option<Vec<Option<String>>>,
) -> ApiResult<Option<Vec<Option<f64>>>> {
    values
        .map(|values| {
            values
                .iter()
                .map(|value| value.as_deref().map(parse_number).transpose())
                .collect()
        })
        .transpose()
}

pub fn map_time_bucket_assets(assets: TimeBucketAssets) -> ApiResult<TimeBucketAssetResponseDto> {
    let visibility = assets
        .visibility
        .iter()
        .map(|value| AssetVisibility::from_str(value).map_err(ApiError::internal))
        .collect::<ApiResult<Vec<_>>>()?;
    let stack = assets
        .stack
        .as_deref()
        .map(parse_json::<Vec<Option<Vec<String>>>>)
        .transpose()?;

    Ok(TimeBucketAssetResponseDto {
        city: assets.city,
        country: assets.country,
        created_at: parse_json(&assets.created_at)?,
        duration: assets
            .duration
            .into_iter()
            .map(|value| value.map(i64::from))
            .collect(),
        file_created_at: parse_json(&assets.file_created_at)?,
        id: assets.id.iter().map(Uuid::to_string).collect(),
        is_favorite: assets.is_favorite,
        is_image: assets.is_image,
        is_trashed: assets.is_trashed,
        latitude: parse_optional_numbers(assets.latitude)?,
        live_photo_video_id: assets
            .live_photo_video_id
            .iter()
            .map(|value| value.as_ref().map(Uuid::to_string))
            .collect(),
        local_offset_hours: parse_numbers(&assets.local_offset_hours)?,
        longitude: parse_optional_numbers(assets.longitude)?,
        owner_id: assets.owner_id.iter().map(Uuid::to_string).collect(),
        projection_type: assets.projection_type,
        ratio: parse_numbers(&assets.ratio)?,
        stack,
        thumbhash: assets.thumbhash,
        visibility,
    })
}

fn parse_iso_date(value: Option<&str>) -> ApiResult<Option<NaiveDate>> {
    value
        .map(|text| NaiveDate::parse_from_str(text, "%Y-%m-%d").map_err(ApiError::internal))
        .transpose()
}

fn iso_date(date: NaiveDate) -> String {
    date.format("%Y-%m-%d").to_string()
}

pub async fn get_calendar_heatmap(
    ctx: &Ctx,
    user_id: Uuid,
    from: Option<&str>,
    to: Option<&str>,
    heatmap_type: CalendarHeatmapType,
) -> ApiResult<CalendarHeatmapResponseDto> {
    let to_date = parse_iso_date(to)?.unwrap_or_else(|| Utc::now().date_naive());
    let from_date =
        parse_iso_date(from)?.unwrap_or_else(|| to_date - Duration::weeks(52) + Duration::days(1));

    let counts = repo::get_calendar_heatmap(
        &ctx.db.api,
        user_id,
        from_date.and_time(chrono::NaiveTime::MIN).and_utc(),
        (to_date + Duration::days(1))
            .and_time(chrono::NaiveTime::MIN)
            .and_utc(),
        heatmap_type == CalendarHeatmapType::Taken,
    )
    .await?;
    let counts: HashMap<NaiveDate, i64> = counts
        .into_iter()
        .map(|item| (item.date.date_naive(), item.count))
        .collect();

    let series: Vec<CalendarHeatmapResponseDtoSeriesItem> = from_date
        .iter_days()
        .take_while(|date| *date <= to_date)
        .map(|date| CalendarHeatmapResponseDtoSeriesItem {
            count: counts.get(&date).copied().unwrap_or(0),
            date: iso_date(date),
        })
        .collect();
    let total_count = series.iter().map(|item| item.count).sum();

    Ok(CalendarHeatmapResponseDto {
        from: iso_date(from_date),
        to: iso_date(to_date),
        series,
        total_count,
    })
}

pub async fn get_user_calendar_heatmap_admin(
    ctx: &Ctx,
    id: Uuid,
    from: Option<&str>,
    to: Option<&str>,
    heatmap_type: CalendarHeatmapType,
) -> ApiResult<CalendarHeatmapResponseDto> {
    find_or_fail(
        ctx,
        id,
        UserFindOptions {
            with_deleted: false,
        },
    )
    .await?;
    get_calendar_heatmap(ctx, id, from, to, heatmap_type).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_bbox_like_js() {
        assert_eq!(
            parse_bbox("11.075683, 49.416711,11.117589,49.454875"),
            Some(BoundingBox {
                west: 11.075683,
                south: 49.416711,
                east: 11.117589,
                north: 49.454875,
            })
        );
        assert_eq!(parse_bbox("1,2,3"), None);
    }

    #[test]
    fn maps_columnar_bucket() {
        let id = Uuid::nil();
        let assets = TimeBucketAssets {
            duration: vec![Some(2067), None],
            id: vec![id, id],
            visibility: vec!["timeline".to_owned(), "archive".to_owned()],
            is_favorite: vec![true, false],
            is_image: vec![false, true],
            is_trashed: vec![false, false],
            live_photo_video_id: vec![None, Some(id)],
            file_created_at: r#"["2020-02-11T02:30:00.123","2020-02-01T00:00:00"]"#.to_owned(),
            local_offset_hours: vec!["5.75".to_owned(), "-9.5".to_owned()],
            created_at: r#"["2026-12-18T21:12:16.966042","2026-12-18T21:12:17"]"#.to_owned(),
            owner_id: vec![id, id],
            projection_type: vec![None, Some("EQUIRECTANGULAR".to_owned())],
            ratio: vec!["1.500".to_owned(), "1".to_owned()],
            status: vec!["active".to_owned(), "active".to_owned()],
            thumbhash: vec![Some("abc=".to_owned()), None],
            city: Some(vec![Some("Omaha".to_owned()), None]),
            country: None,
            latitude: Some(vec![Some("41.244978".to_owned()), None]),
            longitude: Some(vec![Some("-95.932747".to_owned()), None]),
            stack: Some(format!(r#"[["{id}", "3"], null]"#)),
        };
        let response = match time_bucket_response(assets) {
            Ok(response) => response,
            Err(error) => panic!("{error:?}"),
        };
        let raw = immich_openapi::js::to_json_string(&response).expect("bucket serializes");
        assert!(raw.contains(r#""ratio":[1.500,1]"#), "{raw}");
        assert!(raw.contains(r#""localOffsetHours":[5.75,-9.5]"#), "{raw}");
        assert!(raw.contains(r#""latitude":[41.244978,null]"#), "{raw}");
        let dto = response.assets;
        assert_eq!(dto.ratio, vec![1.5, 1.0]);
        assert_eq!(dto.local_offset_hours, vec![5.75, -9.5]);
        assert_eq!(dto.latitude, Some(vec![Some(41.244978), None]));
        assert_eq!(dto.duration, vec![Some(2067), None]);
        assert_eq!(dto.file_created_at[0], "2020-02-11T02:30:00.123");
        assert_eq!(
            dto.stack,
            Some(vec![Some(vec![id.to_string(), "3".to_owned()]), None])
        );
        assert_eq!(
            dto.visibility,
            vec![AssetVisibility::Timeline, AssetVisibility::Archive]
        );
        assert_eq!(dto.country, None);
        let json = match serde_json::to_string(&dto) {
            Ok(json) => json,
            Err(error) => panic!("{error}"),
        };
        assert!(json.contains(r#""ratio":[1.5,1]"#), "{json}");
        assert!(!json.contains("country"), "{json}");
    }
}
