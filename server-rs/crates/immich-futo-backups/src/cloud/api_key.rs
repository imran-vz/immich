use chrono::{DateTime, Utc};
use futures::future::BoxFuture;
use http::Method;
use serde_json::{Value, json};
use sqlx::Row;

use super::util::{pg_text, prop, random_base64url, sha256_hex};
use crate::Orchestrator;
use crate::error::{FutoError, FutoResult};
use crate::http::{HandlerResult, HttpRequest, Reply, Route, route};
use crate::js;

pub const API_KEY_PREFIX: &str = "fbk_";
const DISPLAYED_PREFIX_LENGTH: usize = API_KEY_PREFIX.len() + 8;
const LAST_USED_RESOLUTION_MS: i64 = 60_000;
macro_rules! columns {
    () => {
        r#""id"::text AS "id", "name", "userId", "keyHash", "prefix", "createdAt", "lastUsedAt""#
    };
}

#[derive(Clone, Debug)]
pub struct ApiKeyRow {
    pub id: String,
    pub name: String,
    pub user_id: String,
    pub key_hash: String,
    pub prefix: String,
    pub created_at: DateTime<Utc>,
    pub last_used_at: Option<DateTime<Utc>>,
}

fn to_row(row: &sqlx::postgres::PgRow) -> FutoResult<ApiKeyRow> {
    Ok(ApiKeyRow {
        id: row.try_get("id")?,
        name: row.try_get("name")?,
        user_id: row.try_get("userId")?,
        key_hash: row.try_get("keyHash")?,
        prefix: row.try_get("prefix")?,
        created_at: row.try_get("createdAt")?,
        last_used_at: row.try_get("lastUsedAt")?,
    })
}

pub fn to_dto(key: &ApiKeyRow) -> Value {
    let mut dto = json!({
        "id": key.id,
        "name": key.name,
        "prefix": key.prefix,
        "createdAt": js::iso(key.created_at),
    });
    if let (Some(last_used_at), Some(object)) = (key.last_used_at, dto.as_object_mut()) {
        object.insert(
            "lastUsedAt".to_owned(),
            Value::String(js::iso(last_used_at)),
        );
    }
    dto
}

pub fn generate_secret() -> String {
    format!("{API_KEY_PREFIX}{}", random_base64url(32))
}

pub fn displayed_prefix(secret: &str) -> String {
    secret.chars().take(DISPLAYED_PREFIX_LENGTH).collect()
}

pub fn bearer_token(authorization: Option<&str>) -> Option<&str> {
    let authorization = authorization?;
    let (scheme, rest) = authorization.split_at_checked(6)?;
    if !scheme.eq_ignore_ascii_case("bearer") {
        return None;
    }
    if !rest.starts_with(char::is_whitespace) {
        return None;
    }
    let token = rest.trim_start();
    if token.is_empty() || token.contains(char::is_whitespace) {
        return None;
    }
    Some(token)
}

impl Orchestrator {
    pub async fn api_key_repo_create(
        &self,
        name: Option<String>,
        user_id: &str,
        key_hash: &str,
        prefix: &str,
    ) -> FutoResult<ApiKeyRow> {
        let row = sqlx::query(concat!(
            r#"INSERT INTO futo_backups_api_keys ("name", "userId", "keyHash", "prefix") VALUES ($1, $2, $3, $4) RETURNING "#,
            columns!()
        ))
            .bind(name)
            .bind(user_id)
            .bind(key_hash)
            .bind(prefix)
            .fetch_one(&self.db)
            .await?;
        to_row(&row)
    }

    pub async fn api_key_repo_get_all(&self) -> FutoResult<Vec<ApiKeyRow>> {
        let rows = sqlx::query(concat!(
            "SELECT ",
            columns!(),
            r#" FROM futo_backups_api_keys ORDER BY "createdAt""#
        ))
        .fetch_all(&self.db)
        .await?;
        rows.iter().map(to_row).collect()
    }

    pub async fn api_key_repo_get_by_hash(&self, key_hash: &str) -> FutoResult<Option<ApiKeyRow>> {
        let row = sqlx::query(concat!(
            "SELECT ",
            columns!(),
            r#" FROM futo_backups_api_keys WHERE "keyHash" = $1"#
        ))
        .bind(key_hash)
        .fetch_optional(&self.db)
        .await?;
        row.as_ref().map(to_row).transpose()
    }

    pub async fn api_key_repo_touch(
        &self,
        id: &str,
        last_used_at: DateTime<Utc>,
    ) -> FutoResult<()> {
        sqlx::query(r#"UPDATE futo_backups_api_keys SET "lastUsedAt" = $2 WHERE "id" = $1::uuid"#)
            .bind(id)
            .bind(last_used_at)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    pub async fn api_key_repo_remove(&self, id: &str) -> FutoResult<bool> {
        let result = sqlx::query(r#"DELETE FROM futo_backups_api_keys WHERE "id" = $1::uuid"#)
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(result.rows_affected() > 0)
    }

    fn api_key_assert_available(&self) -> FutoResult<()> {
        if !self.config().require_session {
            return Err(FutoError::not_found(
                "API keys are only available when this instance requires sign-in",
            ));
        }
        Ok(())
    }

    pub async fn api_key_list(&self) -> FutoResult<Value> {
        self.api_key_assert_available()?;
        let keys = self.api_key_repo_get_all().await?;
        Ok(json!({ "keys": keys.iter().map(to_dto).collect::<Vec<_>>() }))
    }

    pub async fn api_key_create(&self, dto: Option<&Value>) -> FutoResult<Value> {
        self.api_key_assert_available()?;
        let cloud = self.session_cloud_configuration().await?;
        let user_id = cloud
            .get("userId")
            .filter(|value| js::truthy(value))
            .map(js::to_string);
        let Some(user_id) = user_id else {
            return Err(FutoError::bad_request(
                "Connect this instance to a FUTO Backups account before creating API keys",
            ));
        };
        let name = pg_text(prop(dto, "name")?.as_ref());
        let secret = generate_secret();
        let key = self
            .api_key_repo_create(
                name,
                &user_id,
                &sha256_hex(&secret),
                &displayed_prefix(&secret),
            )
            .await?;
        self.submit_structured_log("Created API key", json!({ "apiKeyId": key.id }));
        Ok(json!({ "key": to_dto(&key), "secret": secret }))
    }

    pub async fn api_key_remove(&self, id: &str) -> FutoResult<()> {
        self.api_key_assert_available()?;
        if !self.api_key_repo_remove(id).await? {
            return Err(FutoError::not_found("API key not found"));
        }
        self.submit_structured_log("Removed API key", json!({ "apiKeyId": id }));
        Ok(())
    }

    pub async fn api_key_authenticate(
        &self,
        authorization: Option<&str>,
        configuration: &Value,
    ) -> FutoResult<Option<Value>> {
        let token = bearer_token(authorization);
        let user_id = configuration
            .get("userId")
            .filter(|value| js::truthy(value))
            .map(js::to_string);
        let (Some(token), Some(user_id)) = (
            token.filter(|token| token.starts_with(API_KEY_PREFIX)),
            user_id,
        ) else {
            return Ok(None);
        };
        let Some(key) = self.api_key_repo_get_by_hash(&sha256_hex(token)).await? else {
            return Ok(None);
        };
        if key.user_id != user_id {
            return Ok(None);
        }
        let now = js::now();
        let stale = key.last_used_at.is_none_or(|last_used_at| {
            (now - last_used_at).num_milliseconds() > LAST_USED_RESOLUTION_MS
        });
        if stale {
            let orchestrator = self.clone();
            let id = key.id.clone();
            tokio::spawn(async move {
                if let Err(error) = orchestrator.api_key_repo_touch(&id, now).await {
                    tracing::warn!(target: "Yucca/ApiKeyService", "Failed to record API key use {error}");
                }
            });
        }
        Ok(Some(json!({ "userId": user_id, "apiKeyId": key.id })))
    }
}

fn get_api_keys(request: &mut HttpRequest) -> BoxFuture<'_, HandlerResult> {
    Box::pin(async move { Ok(Reply::Json(request.orchestrator.api_key_list().await?)) })
}

fn create_api_key(request: &mut HttpRequest) -> BoxFuture<'_, HandlerResult> {
    Box::pin(async move {
        let body = request.body.clone();
        Ok(Reply::Json(
            request.orchestrator.api_key_create(body.as_ref()).await?,
        ))
    })
}

fn remove_api_key(request: &mut HttpRequest) -> BoxFuture<'_, HandlerResult> {
    Box::pin(async move {
        let id = request.param("id");
        request.orchestrator.api_key_remove(&id).await?;
        Ok(Reply::Empty)
    })
}

pub fn routes() -> Vec<Route> {
    vec![
        route(
            Method::GET,
            "/futo-backups/api-key",
            "getApiKeys",
            get_api_keys,
        ),
        route(
            Method::POST,
            "/futo-backups/api-key",
            "createApiKey",
            create_api_key,
        ),
        route(
            Method::DELETE,
            "/futo-backups/api-key/:id",
            "removeApiKey",
            remove_api_key,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_prefixed_secrets() {
        let secret = generate_secret();
        assert!(secret.starts_with(API_KEY_PREFIX));
        assert_eq!(secret.len(), API_KEY_PREFIX.len() + 43);
        assert_eq!(displayed_prefix(&secret).len(), 12);
        assert_eq!(
            sha256_hex("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn parses_bearer_tokens() {
        assert_eq!(bearer_token(Some("Bearer fbk_abc")), Some("fbk_abc"));
        assert_eq!(bearer_token(Some("bearer   fbk_abc")), Some("fbk_abc"));
        assert_eq!(bearer_token(Some("Bearer fbk_abc def")), None);
        assert_eq!(bearer_token(Some("Bearerfbk_abc")), None);
        assert_eq!(bearer_token(Some("Basic abc")), None);
        assert_eq!(bearer_token(None), None);
    }
}
