use sqlx::PgExecutor;
use uuid::Uuid;

use super::asset::AssetWithRelations;

pub fn escape_like_pattern(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for c in value.chars() {
        if matches!(c, '\\' | '%' | '_') {
            escaped.push('\\');
        }
        escaped.push(c);
    }
    escaped
}

pub fn original_path_prefix(partial_path: &str) -> String {
    let directory = partial_path.trim_matches('/');
    if directory.is_empty() {
        escape_like_pattern("/")
    } else {
        escape_like_pattern(&format!("/{directory}/"))
    }
}

pub async fn get_unique_original_paths(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
) -> Result<Vec<String>, sqlx::Error> {
    let rows: Vec<String> = sqlx::query_scalar(
        r#"select distinct substring("asset"."originalPath", $1) as "directoryPath" from "asset" where "ownerId" = $2::uuid and "visibility" = 'timeline' and "deletedAt" is null and "fileCreatedAt" is not null and "fileModifiedAt" is not null and "localDateTime" is not null order by "directoryPath" asc"#,
    )
    .bind("^(.*/)[^/]*$")
    .bind(user_id)
    .fetch_all(executor)
    .await?;
    Ok(rows
        .into_iter()
        .map(|path| match path.strip_suffix('/') {
            Some(stripped) => stripped.to_owned(),
            None => path,
        })
        .collect())
}

pub async fn get_assets_by_original_path(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
    partial_path: &str,
) -> Result<Vec<AssetWithRelations>, sqlx::Error> {
    let prefix = original_path_prefix(partial_path);
    sqlx::query_as(
        r#"select "asset".*, to_json("asset_exif") as "exifInfo" from "asset" left join "asset_exif" on "asset"."id" = "asset_exif"."assetId" where "ownerId" = $1::uuid and "visibility" = 'timeline' and "deletedAt" is null and "fileCreatedAt" is not null and "fileModifiedAt" is not null and "localDateTime" is not null and "originalPath" like $2 and "originalPath" not like $3 order by regexp_replace("asset"."originalPath", $4, $5) asc"#,
    )
    .bind(user_id)
    .bind(format!("{prefix}%"))
    .bind(format!("{prefix}%/%"))
    .bind(".*/(.+)")
    .bind(r"\1")
    .fetch_all(executor)
    .await
}
