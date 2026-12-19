pub mod mapper;

use std::collections::HashSet;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use chrono::{DateTime, Utc};
use http::HeaderMap;
use immich_core::crypto::{hash_sha256, random_bytes};
use immich_core::enums::ImmichCookie;
use immich_core::{ApiError, ApiResult};
use immich_db::repos::album as album_repo;
use immich_db::repos::shared_link::{
    self as repo, NewSharedLink, SHARED_LINK_SLUG_CONSTRAINT, SharedLinkRow,
    SharedLinkSearchOptions, SharedLinkUpdate,
};
use immich_openapi::{
    AssetIdErrorReason, AssetIdsDto, Permission, SharedLinkCreateDto, SharedLinkEditDto,
    SharedLinkLoginDto, SharedLinkType,
};
use uuid::Uuid;

use crate::access::{check_access, require_access};
use crate::auth::{Auth, header_value, parse_cookies};
use crate::auth_flows::cookies::set_cookie;
use crate::ctx::Ctx;
use crate::resource::{self, ResourceEvent, paths};
use crate::system_config::get_config;

pub use mapper::{AssetIdsResponseDto, SharedLinkResponseDto};

const LOG_CONTEXT: &str = "SharedLinkService";
const DEFAULT_EXTERNAL_DOMAIN: &str = "https://my.immich.app";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OpenGraphTags {
    pub title: String,
    pub description: String,
    pub image_url: Option<String>,
}

fn non_empty(value: Option<&str>) -> Option<&str> {
    value.filter(|value| !value.is_empty())
}

async fn find_or_fail(ctx: &Ctx, user_id: Uuid, id: Uuid) -> ApiResult<SharedLinkRow> {
    repo::get(&ctx.db.api, user_id, id)
        .await?
        .ok_or_else(|| ApiError::bad_request("Shared link not found"))
}

fn handle_error(error: sqlx::Error) -> ApiError {
    if let sqlx::Error::Database(database) = &error
        && database.constraint() == Some(SHARED_LINK_SLUG_CONSTRAINT)
    {
        tracing::debug!(target: LOG_CONTEXT, "Shared link with this slug already exists");
        return ApiError::bad_request("Failed to save shared link");
    }
    error.into()
}

fn as_token(id: Uuid, password: &str) -> String {
    STANDARD.encode(hash_sha256(format!("{id}-{password}")))
}

async fn map_with_album_metadata(
    ctx: &Ctx,
    link: &SharedLinkRow,
    auth: &Auth,
) -> ApiResult<SharedLinkResponseDto> {
    let mut response = mapper::map_shared_link(link, auth);
    if let Some(album) = response.album.as_mut() {
        let metadata = album_repo::get_metadata_for_ids(&ctx.db.api, &[album.id]).await?;
        mapper::apply_album_metadata(album, metadata.first());
    }
    Ok(response)
}

async fn send_album_changed(ctx: &Ctx, album_id: Uuid) -> ApiResult<()> {
    let user_ids = album_repo::get_user_ids(&ctx.db.api, album_id).await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids,
            changed: vec![paths::album(album_id), paths::album_statistics()],
            deleted: Vec::new(),
        },
    );
    Ok(())
}

pub async fn get_all(
    ctx: &Ctx,
    auth: &Auth,
    id: Option<Uuid>,
    album_id: Option<Uuid>,
) -> ApiResult<Vec<SharedLinkResponseDto>> {
    let links = repo::get_all(
        &ctx.db.api,
        SharedLinkSearchOptions {
            user_id: auth.user_id(),
            id,
            album_id,
        },
    )
    .await?;
    Ok(links
        .iter()
        .map(|link| mapper::map_shared_link(link, auth))
        .collect())
}

pub fn get_auth_tokens(headers: &HeaderMap) -> Vec<String> {
    header_value(headers, "cookie")
        .and_then(|header| {
            parse_cookies(&header)
                .into_iter()
                .find(|(name, _)| name == ImmichCookie::SharedLinkToken.as_str())
        })
        .map(|(_, value)| value.split(',').map(str::to_owned).collect())
        .unwrap_or_default()
}

pub fn merge_auth_tokens(headers: &HeaderMap, token: &str) -> String {
    let mut tokens = get_auth_tokens(headers);
    if !tokens.iter().any(|existing| existing == token) {
        tokens.push(token.to_owned());
    }
    tokens.join(",")
}

pub struct SharedLinkLogin {
    pub shared_link: SharedLinkResponseDto,
    pub cookie: String,
}

pub async fn login(
    ctx: &Ctx,
    auth: &Auth,
    dto: &SharedLinkLoginDto,
    headers: &HeaderMap,
    is_secure: bool,
) -> ApiResult<SharedLinkLogin> {
    let Some(shared_link) = &auth.shared_link else {
        return Err(ApiError::forbidden("Forbidden"));
    };

    let link = find_or_fail(ctx, auth.user_id(), shared_link.id).await?;
    let Some(password) = non_empty(link.password.as_deref()) else {
        return Err(ApiError::bad_request(
            "Shared link is not password protected",
        ));
    };

    if password != dto.password {
        return Err(ApiError::unauthorized("Invalid password"));
    }

    let token = as_token(link.id, password);
    let response = map_with_album_metadata(ctx, &link, auth).await?;
    let cookie = set_cookie(
        ImmichCookie::SharedLinkToken,
        &merge_auth_tokens(headers, &token),
        is_secure,
        Utc::now(),
    );
    Ok(SharedLinkLogin {
        shared_link: response,
        cookie,
    })
}

pub async fn get_mine(
    ctx: &Ctx,
    auth: &Auth,
    headers: &HeaderMap,
) -> ApiResult<SharedLinkResponseDto> {
    let Some(shared_link) = &auth.shared_link else {
        return Err(ApiError::forbidden("Forbidden"));
    };

    let link = find_or_fail(ctx, auth.user_id(), shared_link.id).await?;
    if let Some(password) = non_empty(link.password.as_deref())
        && !get_auth_tokens(headers).contains(&as_token(link.id, password))
    {
        return Err(ApiError::unauthorized("Password required"));
    }

    map_with_album_metadata(ctx, &link, auth).await
}

pub async fn get(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<SharedLinkResponseDto> {
    let link = find_or_fail(ctx, auth.user_id(), id).await?;
    map_with_album_metadata(ctx, &link, auth).await
}

pub async fn create(
    ctx: &Ctx,
    auth: &Auth,
    dto: &SharedLinkCreateDto,
) -> ApiResult<SharedLinkResponseDto> {
    let asset_ids = dto.asset_ids.as_deref().unwrap_or_default();
    match dto.r#type {
        SharedLinkType::Album => {
            let Some(album_id) = dto.album_id else {
                return Err(ApiError::bad_request("Invalid albumId"));
            };
            require_access(ctx, auth, Permission::AlbumShare, &[album_id]).await?;
        }
        SharedLinkType::Individual => {
            if asset_ids.is_empty() {
                return Err(ApiError::bad_request("Invalid assetIds"));
            }
            require_access(ctx, auth, Permission::AssetShare, asset_ids).await?;
        }
    }

    let key = random_bytes(50);
    let show_exif = dto.show_metadata.unwrap_or(true);
    let link = repo::create(
        &ctx.db.api,
        &NewSharedLink {
            key: &key,
            user_id: auth.user_id(),
            link_type: dto.r#type.as_str(),
            album_id: dto.album_id,
            asset_ids,
            description: non_empty(dto.description.as_ref().and_then(Option::as_deref)),
            password: dto.password.as_ref().and_then(Option::as_deref),
            expires_at: dto.expires_at.flatten().map(DateTime::<Utc>::from),
            allow_upload: dto.allow_upload.unwrap_or(false),
            allow_download: dto.show_metadata != Some(false) && dto.allow_download.unwrap_or(true),
            show_exif,
            slug: non_empty(dto.slug.as_ref().and_then(Option::as_deref)),
        },
    )
    .await
    .map_err(handle_error)?;

    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user_id()],
            changed: vec![paths::shared_links()],
            deleted: Vec::new(),
        },
    );
    if let Some(album_id) = link.album_id {
        send_album_changed(ctx, album_id).await?;
    }

    Ok(mapper::map_shared_link(&link, auth))
}

pub async fn update(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
    dto: &SharedLinkEditDto,
) -> ApiResult<SharedLinkResponseDto> {
    find_or_fail(ctx, auth.user_id(), id).await?;
    let link = repo::update(
        &ctx.db.api,
        id,
        &SharedLinkUpdate {
            user_id: Some(auth.user_id()),
            description: dto.description.clone(),
            password: dto.password.clone(),
            expires_at: dto.expires_at.map(|value| value.map(DateTime::<Utc>::from)),
            allow_upload: dto.allow_upload,
            allow_download: dto.allow_download,
            show_exif: dto.show_metadata,
            slug: Some(non_empty(dto.slug.as_ref().and_then(Option::as_deref)).map(str::to_owned)),
        },
    )
    .await
    .map_err(handle_error)?;

    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user_id()],
            changed: vec![paths::shared_link(id)],
            deleted: Vec::new(),
        },
    );
    Ok(mapper::map_shared_link(&link, auth))
}

pub async fn remove(ctx: &Ctx, auth: &Auth, id: Uuid) -> ApiResult<()> {
    let link = find_or_fail(ctx, auth.user_id(), id).await?;
    repo::remove(&ctx.db.api, link.id).await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user_id()],
            changed: Vec::new(),
            deleted: vec![paths::shared_link(id)],
        },
    );
    if let Some(album_id) = link.album_id {
        send_album_changed(ctx, album_id).await?;
    }
    Ok(())
}

fn require_individual(link: &SharedLinkRow) -> ApiResult<()> {
    if link.link_type == SharedLinkType::Individual.as_str() {
        Ok(())
    } else {
        Err(ApiError::bad_request("Invalid shared link type"))
    }
}

pub async fn add_assets(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
    dto: &AssetIdsDto,
) -> ApiResult<Vec<AssetIdsResponseDto>> {
    let link = find_or_fail(ctx, auth.user_id(), id).await?;
    require_individual(&link)?;

    let existing: HashSet<Uuid> = link.assets().iter().map(|asset| asset.id).collect();
    let not_present: Vec<Uuid> = dto
        .asset_ids
        .iter()
        .copied()
        .filter(|asset_id| !existing.contains(asset_id))
        .collect();
    let allowed = check_access(ctx, auth, Permission::AssetShare, &not_present).await?;

    let results: Vec<AssetIdsResponseDto> = dto
        .asset_ids
        .iter()
        .map(|&asset_id| {
            if existing.contains(&asset_id) {
                AssetIdsResponseDto::failure(asset_id, AssetIdErrorReason::Duplicate)
            } else if !allowed.contains(&asset_id) {
                AssetIdsResponseDto::failure(asset_id, AssetIdErrorReason::NoPermission)
            } else {
                AssetIdsResponseDto::success(asset_id)
            }
        })
        .collect();

    let added: Vec<Uuid> = results
        .iter()
        .filter(|result| result.success)
        .map(|result| result.asset_id)
        .collect();
    repo::insert_assets(&ctx.db.api, id, &added).await?;
    if !added.is_empty() {
        resource::send(
            ctx,
            ResourceEvent {
                user_ids: vec![auth.user_id()],
                changed: vec![paths::shared_link(id)],
                deleted: Vec::new(),
            },
        );
    }

    Ok(results)
}

pub async fn remove_assets(
    ctx: &Ctx,
    auth: &Auth,
    id: Uuid,
    dto: &AssetIdsDto,
) -> ApiResult<Vec<AssetIdsResponseDto>> {
    let link = find_or_fail(ctx, auth.user_id(), id).await?;
    require_individual(&link)?;
    if dto.asset_ids.is_empty() {
        return Err(ApiError::internal(anyhow::anyhow!(
            "syntax error at or near \")\""
        )));
    }

    let removed = repo::remove_assets(&ctx.db.api, id, &dto.asset_ids).await?;
    let results = dto
        .asset_ids
        .iter()
        .map(|&asset_id| {
            if removed.contains(&asset_id) {
                AssetIdsResponseDto::success(asset_id)
            } else {
                AssetIdsResponseDto::failure(asset_id, AssetIdErrorReason::NotFound)
            }
        })
        .collect();

    if !removed.is_empty() {
        resource::send(
            ctx,
            ResourceEvent {
                user_ids: vec![auth.user_id()],
                changed: vec![paths::shared_link(id)],
                deleted: Vec::new(),
            },
        );
    }

    Ok(results)
}

pub fn external_domain<'a>(configured: &'a str, default_domain: Option<&'a str>) -> &'a str {
    if !configured.is_empty() {
        return configured;
    }
    non_empty(default_domain).unwrap_or(DEFAULT_EXTERNAL_DOMAIN)
}

pub fn image_url(base: &str, path: &str) -> ApiResult<String> {
    let base = url::Url::parse(base).map_err(ApiError::internal)?;
    let url = base.join(path).map_err(ApiError::internal)?;
    Ok(url.to_string())
}

pub async fn get_metadata_tags(
    ctx: &Ctx,
    auth: &Auth,
    default_domain: Option<&str>,
) -> ApiResult<Option<OpenGraphTags>> {
    let Some(shared_link) = &auth.shared_link else {
        return Ok(None);
    };
    if non_empty(shared_link.password.as_deref()).is_some() {
        return Ok(None);
    }

    let config = get_config(ctx, true).await?;
    let link = find_or_fail(ctx, shared_link.user_id, shared_link.id).await?;
    let album = link.album();
    let asset_id = album
        .and_then(|album| album.album_thumbnail_asset_id)
        .or_else(|| link.assets().first().map(|asset| asset.id));
    let album_metadata = match album {
        Some(album) => album_repo::get_metadata_for_ids(&ctx.db.api, &[album.id])
            .await?
            .into_iter()
            .next(),
        None => None,
    };
    let asset_count = if link.assets().is_empty() {
        album_metadata.map_or(0, |metadata| i64::from(metadata.asset_count))
    } else {
        i64::try_from(link.assets().len()).unwrap_or(i64::MAX)
    };
    let image_path = match asset_id {
        Some(asset_id) => format!(
            "/api/assets/{asset_id}/thumbnail?key={}",
            mapper::encode_key(&link.key)
        ),
        None => "/feature-panel.png".to_owned(),
    };
    let domain = external_domain(config.str("server.externalDomain"), default_domain);

    Ok(Some(OpenGraphTags {
        title: album.map_or_else(
            || "Public Share".to_owned(),
            |album| album.album_name.clone(),
        ),
        description: non_empty(link.description.as_deref()).map_or_else(
            || format!("{asset_count} shared photos & videos"),
            str::to_owned,
        ),
        image_url: Some(image_url(domain, &image_path)?),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use http::HeaderValue;

    #[test]
    fn token_matches_node() {
        let id = Uuid::nil();
        let expected = STANDARD.encode(hash_sha256(format!("{id}-foo")));
        assert_eq!(as_token(id, "foo"), expected);
        assert_eq!(expected.len(), 44);
    }

    #[test]
    fn merges_cookie_tokens() {
        let mut headers = HeaderMap::new();
        assert_eq!(merge_auth_tokens(&headers, "a"), "a");
        headers.insert(
            "cookie",
            HeaderValue::from_static("immich_shared_link_token=a%2Cb; other=1"),
        );
        assert_eq!(get_auth_tokens(&headers), vec!["a", "b"]);
        assert_eq!(merge_auth_tokens(&headers, "b"), "a,b");
        assert_eq!(merge_auth_tokens(&headers, "c"), "a,b,c");
    }

    #[test]
    fn builds_image_urls_like_whatwg() {
        assert_eq!(
            image_url("http://127.0.0.1:2285", "/feature-panel.png").ok(),
            Some("http://127.0.0.1:2285/feature-panel.png".to_owned())
        );
        assert_eq!(
            image_url(
                "https://Example.com:443/sub/path",
                "/api/assets/x/thumbnail?key=a-b_c"
            )
            .ok(),
            Some("https://example.com/api/assets/x/thumbnail?key=a-b_c".to_owned())
        );
        assert!(image_url("not a url", "/x").is_err());
    }

    #[test]
    fn external_domain_fallbacks() {
        assert_eq!(external_domain("", None), DEFAULT_EXTERNAL_DOMAIN);
        assert_eq!(external_domain("", Some("")), DEFAULT_EXTERNAL_DOMAIN);
        assert_eq!(external_domain("", Some("http://a")), "http://a");
        assert_eq!(external_domain("https://b", Some("http://a")), "https://b");
    }
}
