use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct AssetForOriginal {
    pub id: Uuid,
    #[sqlx(rename = "originalFileName")]
    pub original_file_name: String,
    #[sqlx(rename = "editedPath")]
    pub edited_path: Option<String>,
    #[sqlx(rename = "originalPath")]
    pub original_path: String,
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct AssetForThumbnail {
    #[sqlx(rename = "originalPath")]
    pub original_path: String,
    #[sqlx(rename = "originalFileName")]
    pub original_file_name: String,
    pub path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct AssetForVideo {
    #[sqlx(rename = "originalPath")]
    pub original_path: String,
    #[sqlx(rename = "encodedVideoPath")]
    pub encoded_video_path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct PersonForThumbnail {
    #[sqlx(rename = "thumbnailPath")]
    pub thumbnail_path: Option<String>,
    #[sqlx(rename = "sharedThumbnailPath")]
    pub shared_thumbnail_path: Option<String>,
}

pub async fn get_for_original(
    executor: impl sqlx::PgExecutor<'_>,
    id: Uuid,
    is_edited: bool,
) -> Result<Option<AssetForOriginal>, sqlx::Error> {
    sqlx::query_as(
        r#"select "asset"."id", "originalFileName", "asset_file"."path" as "editedPath", "originalPath"
from "asset"
left join "asset_file" on $2 and "asset"."id" = "asset_file"."assetId" and "asset_file"."isEdited" = true and "asset_file"."type" = 'fullsize'
where "asset"."id" = $1"#,
    )
    .bind(id)
    .bind(is_edited)
    .fetch_optional(executor)
    .await
}

pub async fn get_for_thumbnail(
    executor: impl sqlx::PgExecutor<'_>,
    id: Uuid,
    file_type: &str,
    is_edited: bool,
) -> Result<Option<AssetForThumbnail>, sqlx::Error> {
    let sql = if is_edited {
        r#"select "asset"."originalPath", "asset"."originalFileName", "asset_file"."path" as "path"
from "asset"
left join "asset_file" on "asset"."id" = "asset_file"."assetId" and "asset_file"."type" = $1
where "asset"."id" = $2
order by "asset_file"."isEdited" desc"#
    } else {
        r#"select "asset"."originalPath", "asset"."originalFileName", "asset_file"."path" as "path"
from "asset"
left join "asset_file" on "asset"."id" = "asset_file"."assetId" and "asset_file"."type" = $1
where "asset"."id" = $2
order by "asset_file"."isEdited" asc"#
    };
    sqlx::query_as(sql)
        .bind(file_type)
        .bind(id)
        .fetch_optional(executor)
        .await
}

pub async fn get_for_video(
    executor: impl sqlx::PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<AssetForVideo>, sqlx::Error> {
    sqlx::query_as(
        r#"select "asset"."originalPath", (
    select "asset_file"."path" from "asset_file"
    where "asset_file"."assetId" = "asset"."id" and "asset_file"."type" = 'encoded_video' and "asset_file"."isEdited" = false
  ) as "encodedVideoPath"
from "asset"
where "asset"."id" = $1 and "asset"."type" = $2"#,
    )
    .bind(id)
    .bind("VIDEO")
    .fetch_optional(executor)
    .await
}

pub async fn get_person_for_thumbnail(
    executor: impl sqlx::PgExecutor<'_>,
    owner_id: Uuid,
    person_group_id: Uuid,
) -> Result<Option<PersonForThumbnail>, sqlx::Error> {
    sqlx::query_as(
        r#"select (
    select "person"."thumbnailPath" from "person"
    where "person"."personGroupId" = "person_group"."id" and "person"."ownerId" = $1
  ) as "thumbnailPath",
  (
    select "person"."thumbnailPath" from "person"
    inner join "person_user" on "person_user"."personGroupId" = "person"."personGroupId"
      and "person_user"."sharedById" = "person"."ownerId"
      and "person_user"."sharedWithId" = $1
    where "person"."personGroupId" = "person_group"."id" and "person"."thumbnailPath" != ''
    limit 1
  ) as "sharedThumbnailPath"
from "person_group"
where "person_group"."id" = $2"#,
    )
    .bind(owner_id)
    .bind(person_group_id)
    .fetch_optional(executor)
    .await
}
