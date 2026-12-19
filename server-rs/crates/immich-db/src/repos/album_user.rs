use sqlx::PgExecutor;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct AlbumUserRow {
    #[sqlx(rename = "userId")]
    pub user_id: Uuid,
    #[sqlx(rename = "albumId")]
    pub album_id: Uuid,
    pub role: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AlbumPermissionId {
    pub album_id: Uuid,
    pub user_id: Uuid,
}

pub async fn create(
    db: impl PgExecutor<'_>,
    id: AlbumPermissionId,
    role: Option<&str>,
) -> Result<AlbumUserRow, sqlx::Error> {
    sqlx::query_as(
        r#"insert into "album_user" ("userId", "albumId", "role")
values ($1, $2, coalesce($3::album_user_role_enum, 'editor'))
returning "userId", "albumId", "role"::text as "role""#,
    )
    .bind(id.user_id)
    .bind(id.album_id)
    .bind(role)
    .fetch_one(db)
    .await
}

pub async fn update(
    db: impl PgExecutor<'_>,
    id: AlbumPermissionId,
    role: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"update "album_user" set "role" = $1::album_user_role_enum
where "userId" = $2 and "albumId" = $3"#,
    )
    .bind(role)
    .bind(id.user_id)
    .bind(id.album_id)
    .execute(db)
    .await?;
    Ok(())
}

pub async fn delete(db: impl PgExecutor<'_>, id: AlbumPermissionId) -> Result<(), sqlx::Error> {
    sqlx::query(r#"delete from "album_user" where "userId" = $1 and "albumId" = $2"#)
        .bind(id.user_id)
        .bind(id.album_id)
        .execute(db)
        .await?;
    Ok(())
}
