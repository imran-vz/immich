use chrono::{DateTime, Utc};
use serde::Deserialize;
use sqlx::PgExecutor;
use sqlx::types::Json;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PartnerUserRow {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub avatar_color: Option<String>,
    pub profile_image_path: String,
    pub profile_changed_at: String,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct PartnerRow {
    #[sqlx(rename = "sharedById")]
    pub shared_by_id: Uuid,
    #[sqlx(rename = "sharedWithId")]
    pub shared_with_id: Uuid,
    #[sqlx(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    #[sqlx(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
    #[sqlx(rename = "inTimeline")]
    pub in_timeline: bool,
    #[sqlx(rename = "sharedBy")]
    pub shared_by: Option<Json<PartnerUserRow>>,
    #[sqlx(rename = "sharedWith")]
    pub shared_with: Option<Json<PartnerUserRow>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PartnerIds {
    pub shared_by_id: Uuid,
    pub shared_with_id: Uuid,
}

macro_rules! with_users {
    () => {
        r#"
  (
    select to_json(obj)
    from (
      select "id", "name", "email", "avatarColor", "profileImagePath", "profileChangedAt"
      from "user" as "sharedBy"
      where "sharedBy"."id" = "partner"."sharedById"
    ) as obj
  ) as "sharedBy",
  (
    select to_json(obj)
    from (
      select "id", "name", "email", "avatarColor", "profileImagePath", "profileChangedAt"
      from "user" as "sharedWith"
      where "sharedWith"."id" = "partner"."sharedWithId"
    ) as obj
  ) as "sharedWith""#
    };
}

macro_rules! from_partner {
    () => {
        r#"
from "partner"
inner join "user" as "sharedBy" on "partner"."sharedById" = "sharedBy"."id" and "sharedBy"."deletedAt" is null
inner join "user" as "sharedWith" on "partner"."sharedWithId" = "sharedWith"."id" and "sharedWith"."deletedAt" is null"#
    };
}

pub async fn get_all(
    db: impl PgExecutor<'_>,
    user_id: Uuid,
) -> Result<Vec<PartnerRow>, sqlx::Error> {
    sqlx::query_as(concat!(
        r#"select "partner".*,"#,
        with_users!(),
        from_partner!(),
        r#"
where ("sharedWithId" = $1 or "sharedById" = $1)"#
    ))
    .bind(user_id)
    .fetch_all(db)
    .await
}

pub async fn get(
    db: impl PgExecutor<'_>,
    ids: PartnerIds,
) -> Result<Option<PartnerRow>, sqlx::Error> {
    sqlx::query_as(concat!(
        r#"select "partner".*,"#,
        with_users!(),
        from_partner!(),
        r#"
where "sharedWithId" = $1 and "sharedById" = $2"#
    ))
    .bind(ids.shared_with_id)
    .bind(ids.shared_by_id)
    .fetch_optional(db)
    .await
}

pub async fn create(db: impl PgExecutor<'_>, ids: PartnerIds) -> Result<PartnerRow, sqlx::Error> {
    sqlx::query_as(concat!(
        r#"insert into "partner" ("sharedById", "sharedWithId") values ($1, $2)
returning *,"#,
        with_users!()
    ))
    .bind(ids.shared_by_id)
    .bind(ids.shared_with_id)
    .fetch_one(db)
    .await
}

pub async fn update(
    db: impl PgExecutor<'_>,
    ids: PartnerIds,
    in_timeline: bool,
) -> Result<PartnerRow, sqlx::Error> {
    sqlx::query_as(concat!(
        r#"update "partner" set "inTimeline" = $1
where "sharedWithId" = $2 and "sharedById" = $3
returning *,"#,
        with_users!()
    ))
    .bind(in_timeline)
    .bind(ids.shared_with_id)
    .bind(ids.shared_by_id)
    .fetch_one(db)
    .await
}

pub async fn remove(db: impl PgExecutor<'_>, ids: PartnerIds) -> Result<(), sqlx::Error> {
    sqlx::query(r#"delete from "partner" where "sharedWithId" = $1 and "sharedById" = $2"#)
        .bind(ids.shared_with_id)
        .bind(ids.shared_by_id)
        .execute(db)
        .await?;
    Ok(())
}
