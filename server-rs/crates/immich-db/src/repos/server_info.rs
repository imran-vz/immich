use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct UserStatsRow {
    #[sqlx(rename = "userId")]
    pub user_id: Uuid,
    #[sqlx(rename = "userName")]
    pub user_name: String,
    #[sqlx(rename = "quotaSizeInBytes")]
    pub quota_size_in_bytes: Option<i64>,
    pub photos: i64,
    pub videos: i64,
    pub usage: i64,
    #[sqlx(rename = "usagePhotos")]
    pub usage_photos: i64,
    #[sqlx(rename = "usageVideos")]
    pub usage_videos: i64,
}

pub async fn get_user_stats(
    executor: impl sqlx::PgExecutor<'_>,
) -> Result<Vec<UserStatsRow>, sqlx::Error> {
    sqlx::query_as(
        r#"select
  "user"."id" as "userId",
  "user"."name" as "userName",
  "user"."quotaSizeInBytes",
  count(*) filter (
    where
      (
        "asset"."type" = 'IMAGE'
        and "asset"."visibility" != 'hidden'
      )
  ) as "photos",
  count(*) filter (
    where
      (
        "asset"."type" = 'VIDEO'
        and "asset"."visibility" != 'hidden'
      )
  ) as "videos",
  coalesce(
    sum("asset_exif"."fileSizeInByte") filter (
      where
        "asset"."libraryId" is null
    ),
    0
  )::bigint as "usage",
  coalesce(
    sum("asset_exif"."fileSizeInByte") filter (
      where
        (
          "asset"."libraryId" is null
          and "asset"."type" = 'IMAGE'
        )
    ),
    0
  )::bigint as "usagePhotos",
  coalesce(
    sum("asset_exif"."fileSizeInByte") filter (
      where
        (
          "asset"."libraryId" is null
          and "asset"."type" = 'VIDEO'
        )
    ),
    0
  )::bigint as "usageVideos"
from
  "user"
  left join "asset" on "asset"."ownerId" = "user"."id"
  and "asset"."deletedAt" is null
  left join "asset_exif" on "asset_exif"."assetId" = "asset"."id"
group by
  "user"."id"
order by
  "user"."createdAt" asc"#,
    )
    .fetch_all(executor)
    .await
}
