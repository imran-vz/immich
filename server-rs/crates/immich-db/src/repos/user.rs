use chrono::{DateTime, Utc};
use sqlx::types::Json;
use sqlx::{Postgres, QueryBuilder};
use uuid::Uuid;

pub use super::user_metadata::UserMetadataItem;

pub const STATUS_ACTIVE: &str = "active";
pub const STATUS_REMOVING: &str = "removing";
pub const STATUS_DELETED: &str = "deleted";

const USER_ADMIN_COLUMNS: &str = r#"
  "id",
  "name",
  "email",
  "avatarColor",
  "profileImagePath",
  "profileChangedAt",
  "clusterGroupId",
  "createdAt",
  "updatedAt",
  "deletedAt",
  "isAdmin",
  "status",
  "oauthId",
  "shouldChangePassword",
  "storageLabel",
  "quotaSizeInBytes",
  "quotaUsageInBytes""#;

const WITH_METADATA: &str = r#"
  (
    select
      coalesce(json_agg(agg), '[]')
    from
      (
        select
          "user_metadata"."key",
          "user_metadata"."value"
        from
          "user_metadata"
        where
          "user"."id" = "user_metadata"."userId"
      ) as agg
  ) as "metadata""#;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct UserAdminRow {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    #[sqlx(rename = "avatarColor")]
    pub avatar_color: Option<String>,
    #[sqlx(rename = "profileImagePath")]
    pub profile_image_path: String,
    #[sqlx(rename = "profileChangedAt")]
    pub profile_changed_at: DateTime<Utc>,
    #[sqlx(rename = "clusterGroupId")]
    pub cluster_group_id: Uuid,
    #[sqlx(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    #[sqlx(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
    #[sqlx(rename = "deletedAt")]
    pub deleted_at: Option<DateTime<Utc>>,
    #[sqlx(rename = "isAdmin")]
    pub is_admin: bool,
    pub status: String,
    #[sqlx(rename = "oauthId")]
    pub oauth_id: Option<String>,
    #[sqlx(rename = "shouldChangePassword")]
    pub should_change_password: bool,
    #[sqlx(rename = "storageLabel")]
    pub storage_label: Option<String>,
    #[sqlx(rename = "quotaSizeInBytes")]
    pub quota_size_in_bytes: Option<i64>,
    #[sqlx(rename = "quotaUsageInBytes")]
    pub quota_usage_in_bytes: i64,
    #[sqlx(default)]
    pub metadata: Json<Vec<UserMetadataItem>>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UserFindOptions {
    pub with_deleted: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UserListFilter {
    pub id: Option<Uuid>,
    pub with_deleted: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UserCreate {
    pub email: String,
    pub name: String,
    pub password: Option<String>,
    pub avatar_color: Option<Option<String>>,
    pub pin_code: Option<Option<String>>,
    pub storage_label: Option<Option<String>>,
    pub quota_size_in_bytes: Option<Option<i64>>,
    pub should_change_password: Option<bool>,
    pub is_admin: Option<bool>,
    pub cluster_group_id: Uuid,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UserUpdate {
    pub email: Option<String>,
    pub name: Option<String>,
    pub password: Option<String>,
    pub avatar_color: Option<Option<String>>,
    pub pin_code: Option<Option<String>>,
    pub storage_label: Option<Option<String>>,
    pub quota_size_in_bytes: Option<Option<i64>>,
    pub should_change_password: Option<bool>,
    pub is_admin: Option<bool>,
    pub profile_image_path: Option<String>,
    pub profile_changed_at: Option<DateTime<Utc>>,
    pub status: Option<String>,
    pub deleted_at: Option<Option<DateTime<Utc>>>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, sqlx::FromRow)]
pub struct AssetStatsRow {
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
    pub visibility: Option<String>,
    pub is_favorite: Option<bool>,
    pub is_trashed: Option<bool>,
}

fn select_user_admin() -> QueryBuilder<Postgres> {
    QueryBuilder::new(format!(
        "select{USER_ADMIN_COLUMNS},{WITH_METADATA}\nfrom\n  \"user\"\nwhere\n  "
    ))
}

fn returning_user_admin(builder: &mut QueryBuilder<Postgres>) {
    builder.push(format!(" returning{USER_ADMIN_COLUMNS},{WITH_METADATA}"));
}

pub async fn get(
    executor: impl sqlx::PgExecutor<'_>,
    user_id: Uuid,
    options: UserFindOptions,
) -> Result<Option<UserAdminRow>, sqlx::Error> {
    let mut builder = select_user_admin();
    builder.push(r#""user"."id" = "#).push_bind(user_id);
    if !options.with_deleted {
        builder.push(r#" and "user"."deletedAt" is null"#);
    }
    builder
        .build_query_as::<UserAdminRow>()
        .fetch_optional(executor)
        .await
}

pub async fn get_admin(
    executor: impl sqlx::PgExecutor<'_>,
) -> Result<Option<UserAdminRow>, sqlx::Error> {
    let mut builder = select_user_admin();
    builder.push(r#""user"."isAdmin" = true and "user"."deletedAt" is null"#);
    builder
        .build_query_as::<UserAdminRow>()
        .fetch_optional(executor)
        .await
}

pub async fn get_admin_ids(executor: impl sqlx::PgExecutor<'_>) -> Result<Vec<Uuid>, sqlx::Error> {
    let rows: Vec<(Uuid,)> = sqlx::query_as(
        r#"select "user"."id" from "user" where "user"."isAdmin" = $1 and "user"."deletedAt" is null"#,
    )
    .bind(true)
    .fetch_all(executor)
    .await?;
    Ok(rows.into_iter().map(|(id,)| id).collect())
}

pub async fn get_count(executor: impl sqlx::PgExecutor<'_>) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(r#"select count(*) as "count" from "user" where "user"."deletedAt" is null"#)
        .fetch_one(executor)
        .await
}

pub async fn has_admin(executor: impl sqlx::PgExecutor<'_>) -> Result<bool, sqlx::Error> {
    let row: Option<(Uuid,)> = sqlx::query_as(
        r#"select "user"."id" from "user" where "user"."isAdmin" = $1 and "user"."deletedAt" is null"#,
    )
    .bind(true)
    .fetch_optional(executor)
    .await?;
    Ok(row.is_some())
}

pub async fn get_by_email(
    executor: impl sqlx::PgExecutor<'_>,
    email: &str,
) -> Result<Option<UserAdminRow>, sqlx::Error> {
    let mut builder = select_user_admin();
    builder
        .push(r#""email" = "#)
        .push_bind(email.to_owned())
        .push(r#" and "user"."deletedAt" is null"#);
    builder
        .build_query_as::<UserAdminRow>()
        .fetch_optional(executor)
        .await
}

pub async fn get_by_storage_label(
    executor: impl sqlx::PgExecutor<'_>,
    storage_label: &str,
) -> Result<Option<Uuid>, sqlx::Error> {
    let row: Option<(Uuid,)> = sqlx::query_as(
        r#"select "id" from "user" where "user"."storageLabel" = $1 and "user"."deletedAt" is null"#,
    )
    .bind(storage_label)
    .fetch_optional(executor)
    .await?;
    Ok(row.map(|(id,)| id))
}

pub async fn get_list(
    executor: impl sqlx::PgExecutor<'_>,
    filter: &UserListFilter,
) -> Result<Vec<UserAdminRow>, sqlx::Error> {
    let mut builder = select_user_admin();
    builder.push("true");
    if !filter.with_deleted {
        builder.push(r#" and "user"."deletedAt" is null"#);
    }
    if let Some(id) = filter.id {
        builder.push(r#" and "user"."id" = "#).push_bind(id);
    }
    builder.push(r#" order by "createdAt" desc"#);
    builder
        .build_query_as::<UserAdminRow>()
        .fetch_all(executor)
        .await
}

pub async fn create_cluster_group(
    executor: impl sqlx::PgExecutor<'_>,
) -> Result<Uuid, sqlx::Error> {
    let (id,): (Uuid,) =
        sqlx::query_as(r#"insert into "cluster_group" default values returning "id""#)
            .fetch_one(executor)
            .await?;
    Ok(id)
}

#[derive(Debug, Clone)]
enum Field {
    Text(Option<String>),
    Bool(bool),
    Int(Option<i64>),
    Id(Uuid),
    Time(Option<DateTime<Utc>>),
}

fn push_field(builder: &mut QueryBuilder<Postgres>, field: Field) {
    match field {
        Field::Text(value) => builder.push_bind(value),
        Field::Bool(value) => builder.push_bind(value),
        Field::Int(value) => builder.push_bind(value),
        Field::Id(value) => builder.push_bind(value),
        Field::Time(value) => builder.push_bind(value),
    };
}

fn create_fields(dto: &UserCreate) -> Vec<(&'static str, Field)> {
    let mut fields = vec![
        ("email", Field::Text(Some(dto.email.clone()))),
        ("name", Field::Text(Some(dto.name.clone()))),
    ];
    if let Some(password) = &dto.password {
        fields.push(("password", Field::Text(Some(password.clone()))));
    }
    if let Some(avatar_color) = &dto.avatar_color {
        fields.push(("avatarColor", Field::Text(avatar_color.clone())));
    }
    if let Some(pin_code) = &dto.pin_code {
        fields.push(("pinCode", Field::Text(pin_code.clone())));
    }
    if let Some(storage_label) = &dto.storage_label {
        fields.push(("storageLabel", Field::Text(storage_label.clone())));
    }
    if let Some(quota) = dto.quota_size_in_bytes {
        fields.push(("quotaSizeInBytes", Field::Int(quota)));
    }
    if let Some(should_change_password) = dto.should_change_password {
        fields.push(("shouldChangePassword", Field::Bool(should_change_password)));
    }
    if let Some(is_admin) = dto.is_admin {
        fields.push(("isAdmin", Field::Bool(is_admin)));
    }
    fields.push(("clusterGroupId", Field::Id(dto.cluster_group_id)));
    fields
}

fn update_fields(dto: &UserUpdate) -> Vec<(&'static str, Field)> {
    let mut fields = Vec::new();
    if let Some(email) = &dto.email {
        fields.push(("email", Field::Text(Some(email.clone()))));
    }
    if let Some(name) = &dto.name {
        fields.push(("name", Field::Text(Some(name.clone()))));
    }
    if let Some(password) = &dto.password {
        fields.push(("password", Field::Text(Some(password.clone()))));
    }
    if let Some(avatar_color) = &dto.avatar_color {
        fields.push(("avatarColor", Field::Text(avatar_color.clone())));
    }
    if let Some(pin_code) = &dto.pin_code {
        fields.push(("pinCode", Field::Text(pin_code.clone())));
    }
    if let Some(storage_label) = &dto.storage_label {
        fields.push(("storageLabel", Field::Text(storage_label.clone())));
    }
    if let Some(quota) = dto.quota_size_in_bytes {
        fields.push(("quotaSizeInBytes", Field::Int(quota)));
    }
    if let Some(should_change_password) = dto.should_change_password {
        fields.push(("shouldChangePassword", Field::Bool(should_change_password)));
    }
    if let Some(is_admin) = dto.is_admin {
        fields.push(("isAdmin", Field::Bool(is_admin)));
    }
    if let Some(path) = &dto.profile_image_path {
        fields.push(("profileImagePath", Field::Text(Some(path.clone()))));
    }
    if let Some(changed_at) = dto.profile_changed_at {
        fields.push(("profileChangedAt", Field::Time(Some(changed_at))));
    }
    if let Some(status) = &dto.status {
        fields.push(("status", Field::Text(Some(status.clone()))));
    }
    if let Some(deleted_at) = dto.deleted_at {
        fields.push(("deletedAt", Field::Time(deleted_at)));
    }
    if let Some(updated_at) = dto.updated_at {
        fields.push(("updatedAt", Field::Time(Some(updated_at))));
    }
    fields
}

pub async fn create(
    executor: impl sqlx::PgExecutor<'_>,
    dto: &UserCreate,
) -> Result<UserAdminRow, sqlx::Error> {
    let fields = create_fields(dto);
    let column_list = fields
        .iter()
        .map(|(column, _)| format!("\"{column}\""))
        .collect::<Vec<_>>()
        .join(", ");
    let mut builder: QueryBuilder<Postgres> =
        QueryBuilder::new(format!(r#"insert into "user" ({column_list}) values ("#));
    for (index, (_, field)) in fields.into_iter().enumerate() {
        if index > 0 {
            builder.push(", ");
        }
        push_field(&mut builder, field);
    }
    builder.push(")");
    returning_user_admin(&mut builder);
    builder
        .build_query_as::<UserAdminRow>()
        .fetch_one(executor)
        .await
}

pub async fn update(
    executor: impl sqlx::PgExecutor<'_>,
    user_id: Uuid,
    dto: &UserUpdate,
) -> Result<UserAdminRow, sqlx::Error> {
    let mut builder: QueryBuilder<Postgres> = QueryBuilder::new(r#"update "user" set "#);
    for (index, (column, field)) in update_fields(dto).into_iter().enumerate() {
        if index > 0 {
            builder.push(", ");
        }
        builder.push(format!("\"{column}\" = "));
        push_field(&mut builder, field);
    }
    builder
        .push(r#" where "user"."id" = "#)
        .push_bind(user_id)
        .push(r#"::uuid and "user"."deletedAt" is null"#);
    returning_user_admin(&mut builder);
    builder
        .build_query_as::<UserAdminRow>()
        .fetch_one(executor)
        .await
}

pub async fn restore(
    executor: impl sqlx::PgExecutor<'_>,
    user_id: Uuid,
) -> Result<UserAdminRow, sqlx::Error> {
    let mut builder: QueryBuilder<Postgres> = QueryBuilder::new(r#"update "user" set "status" = "#);
    builder
        .push_bind(STATUS_ACTIVE)
        .push(r#", "deletedAt" = null where "user"."id" = "#)
        .push_bind(user_id)
        .push("::uuid");
    returning_user_admin(&mut builder);
    builder
        .build_query_as::<UserAdminRow>()
        .fetch_one(executor)
        .await
}

pub async fn sync_usage(
    executor: impl sqlx::PgExecutor<'_>,
    user_id: Option<Uuid>,
) -> Result<(), sqlx::Error> {
    let mut builder: QueryBuilder<Postgres> = QueryBuilder::new(
        r#"update "user" set "quotaUsageInBytes" = (
  select
    coalesce(sum("asset_exif"."fileSizeInByte"), 0) as "usage"
  from
    "asset"
    left join "asset_exif" on "asset_exif"."assetId" = "asset"."id"
  where
    "asset"."libraryId" is null
    and "asset"."ownerId" = "user"."id"
) + (
  select
    coalesce(sum("asset_upload"."size"), 0) as "usage"
  from
    "asset_upload"
  where
    "asset_upload"."ownerId" = "user"."id"
), "updatedAt" = "#,
    );
    builder
        .push_bind(Utc::now())
        .push(r#" where "user"."deletedAt" is null"#);
    if let Some(user_id) = user_id {
        builder
            .push(r#" and "user"."id" = "#)
            .push_bind(user_id)
            .push("::uuid");
    }
    builder.build().execute(executor).await?;
    Ok(())
}

pub async fn get_asset_statistics(
    executor: impl sqlx::PgExecutor<'_>,
    owner_id: Uuid,
    options: &AssetStatsOptions,
) -> Result<AssetStatsRow, sqlx::Error> {
    let mut builder: QueryBuilder<Postgres> = QueryBuilder::new(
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
    builder.push_bind(owner_id).push("::uuid");
    match &options.visibility {
        None => {
            builder.push(r#" and "asset"."visibility" in ('archive', 'timeline')"#);
        }
        Some(visibility) => {
            builder
                .push(r#" and "asset"."visibility" = "#)
                .push_bind(visibility.clone())
                .push("::asset_visibility_enum");
        }
    }
    if let Some(is_favorite) = options.is_favorite {
        builder
            .push(r#" and "isFavorite" = "#)
            .push_bind(is_favorite);
    }
    let is_trashed = options.is_trashed.unwrap_or(false);
    if is_trashed {
        builder
            .push(r#" and "asset"."status" != "#)
            .push_bind("deleted")
            .push("::assets_status_enum");
        builder.push(r#" and "deletedAt" is not null"#);
    } else {
        builder.push(r#" and "deletedAt" is null"#);
    }
    builder
        .build_query_as::<AssetStatsRow>()
        .fetch_one(executor)
        .await
}

pub async fn get_owned_album_user_ids(
    executor: impl sqlx::PgExecutor<'_>,
    owner_id: Uuid,
) -> Result<Vec<Uuid>, sqlx::Error> {
    let rows: Vec<(Uuid,)> = sqlx::query_as(
        r#"select
  "members"."userId"
from
  "album"
  inner join "album_user" on "album_user"."albumId" = "album"."id"
  and "album_user"."userId" = $1
  inner join "album_user" as "members" on "members"."albumId" = "album"."id"
  inner join "user" on "user"."id" = "members"."userId"
where
  "album"."deletedAt" is null
  and "album_user"."role" = 'owner'
order by
  "album"."createdAt" desc"#,
    )
    .bind(owner_id)
    .fetch_all(executor)
    .await?;
    Ok(rows.into_iter().map(|(id,)| id).collect())
}

pub async fn soft_delete_owned_albums(
    executor: impl sqlx::PgExecutor<'_>,
    owner_id: Uuid,
) -> Result<(), sqlx::Error> {
    set_owned_albums_deleted_at(executor, owner_id, Some(Utc::now())).await
}

pub async fn restore_owned_albums(
    executor: impl sqlx::PgExecutor<'_>,
    owner_id: Uuid,
) -> Result<(), sqlx::Error> {
    set_owned_albums_deleted_at(executor, owner_id, None).await
}

async fn set_owned_albums_deleted_at(
    executor: impl sqlx::PgExecutor<'_>,
    owner_id: Uuid,
    deleted_at: Option<DateTime<Utc>>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"update "album" set "deletedAt" = $1 where exists (select from "album_user" where "album_user"."albumId" = "album"."id" and "album_user"."role" = 'owner' and "album_user"."userId" = $2)"#,
    )
    .bind(deleted_at)
    .bind(owner_id)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn set_setup_complete(executor: impl sqlx::PgExecutor<'_>) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"insert into "system_metadata" ("key", "value") values ($1, $2) on conflict ("key") do update set "value" = $3"#,
    )
    .bind("setup")
    .bind(Json(serde_json::json!({ "isComplete": true })))
    .bind(Json(serde_json::json!({ "isComplete": true })))
    .execute(executor)
    .await?;
    Ok(())
}
