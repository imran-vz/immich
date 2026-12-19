use chrono::{DateTime, Utc};
use sqlx::types::Json;
use sqlx::{PgExecutor, Postgres, QueryBuilder};
use uuid::Uuid;

use crate::repos::asset::UserJson;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ActivityRow {
    pub id: Uuid,
    #[sqlx(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    #[sqlx(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
    #[sqlx(rename = "albumId")]
    pub album_id: Uuid,
    #[sqlx(rename = "userId")]
    pub user_id: Uuid,
    #[sqlx(rename = "assetId")]
    pub asset_id: Option<Uuid>,
    pub comment: Option<String>,
    #[sqlx(rename = "isLiked")]
    pub is_liked: bool,
    pub user: Json<UserJson>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AssetFilter {
    #[default]
    Any,
    Null,
    Eq(Uuid),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ActivitySearch {
    pub album_id: Option<Uuid>,
    pub asset_id: AssetFilter,
    pub user_id: Option<Uuid>,
    pub is_liked: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewActivity<'a> {
    pub album_id: Uuid,
    pub user_id: Uuid,
    pub asset_id: Option<Uuid>,
    pub comment: Option<&'a str>,
    pub is_liked: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, sqlx::FromRow)]
pub struct ActivityStatisticsRow {
    pub comments: i64,
    pub likes: i64,
}

pub async fn search(
    db: impl PgExecutor<'_>,
    options: ActivitySearch,
) -> Result<Vec<ActivityRow>, sqlx::Error> {
    let mut builder = QueryBuilder::<Postgres>::new(
        r#"select "activity".*, to_json("user") as "user"
from "activity"
inner join "user" as "user2" on "user2"."id" = "activity"."userId" and "user2"."deletedAt" is null
inner join lateral (
  select "user2"."id", "user2"."name", "user2"."email", "user2"."avatarColor", "user2"."profileImagePath", "user2"."profileChangedAt"
  from (select 1) as "dummy"
) as "user" on true
left join "asset" on "asset"."id" = "activity"."assetId"
where "asset"."deletedAt" is null"#,
    );
    if let Some(user_id) = options.user_id {
        builder
            .push(r#" and "activity"."userId" = "#)
            .push_bind(user_id);
    }
    match options.asset_id {
        AssetFilter::Any => {}
        AssetFilter::Null => {
            builder.push(r#" and "activity"."assetId" is null"#);
        }
        AssetFilter::Eq(asset_id) => {
            builder
                .push(r#" and "activity"."assetId" = "#)
                .push_bind(asset_id);
        }
    }
    if let Some(album_id) = options.album_id {
        builder
            .push(r#" and "activity"."albumId" = "#)
            .push_bind(album_id);
    }
    if let Some(is_liked) = options.is_liked {
        builder
            .push(r#" and "activity"."isLiked" = "#)
            .push_bind(is_liked);
    }
    builder.push(r#" order by "activity"."createdAt" asc"#);
    builder.build_query_as().fetch_all(db).await
}

pub async fn create(
    db: impl PgExecutor<'_>,
    activity: &NewActivity<'_>,
) -> Result<ActivityRow, sqlx::Error> {
    sqlx::query_as(
        r#"insert into "activity" ("albumId", "userId", "assetId", "comment", "isLiked")
values ($1, $2, $3, $4, $5)
returning *,
  (
    select to_json(obj)
    from (
      select "id", "name", "email", "avatarColor", "profileImagePath", "profileChangedAt"
      from "user"
      where "user"."id" = "activity"."userId"
    ) as obj
  ) as "user""#,
    )
    .bind(activity.album_id)
    .bind(activity.user_id)
    .bind(activity.asset_id)
    .bind(activity.comment)
    .bind(activity.is_liked)
    .fetch_one(db)
    .await
}

pub async fn delete(db: impl PgExecutor<'_>, id: Uuid) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(r#"delete from "activity" where "id" = $1::uuid returning "albumId""#)
        .bind(id)
        .fetch_optional(db)
        .await
}

pub async fn get_statistics(
    db: impl PgExecutor<'_>,
    album_id: Uuid,
    asset_id: Option<Uuid>,
) -> Result<ActivityStatisticsRow, sqlx::Error> {
    let mut builder = QueryBuilder::<Postgres>::new(
        r#"select
  count(*) filter (where "activity"."isLiked" = false) as "comments",
  count(*) filter (where "activity"."isLiked" = true) as "likes"
from "activity"
inner join "user" on "user"."id" = "activity"."userId" and "user"."deletedAt" is null
left join "asset" on "asset"."id" = "activity"."assetId"
where "activity"."albumId" = "#,
    );
    builder.push_bind(album_id);
    if let Some(asset_id) = asset_id {
        builder
            .push(r#" and "activity"."assetId" = "#)
            .push_bind(asset_id);
    }
    builder.push(
        r#" and (("asset"."deletedAt" is null and "asset"."visibility" != 'locked') or "asset"."id" is null)"#,
    );
    builder.build_query_as().fetch_one(db).await
}
