use std::collections::HashMap;
use std::future::Future;

use futures::StreamExt;
use futures::stream::BoxStream;
use immich_core::{ApiError, ApiResult};
use immich_db::repos::sync::{
    self as repo, CreatedAfterRow, SyncBackfillOptions, SyncCreatedAfterOptions, SyncQueryOptions,
    SyncRow,
};
use immich_db::repos::sync_checkpoint as checkpoint_repo;
use immich_openapi::{SyncEntityType, SyncRequestType, SyncStreamDto};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use super::ack::{SyncAck, from_ack, to_ack};
use super::json::{Data, get, line, row_to_data, set, take, value_to_text};
use super::{SYNC_RESETTABLE_TYPES, session_or_throw};
use crate::{Auth, Ctx};

const LOG_CONTEXT: &str = "SyncService";
const COMPLETE_ID: &str = "complete";
const MAX_DAYS: i64 = 30;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Disconnected;

pub trait SyncSink: Send {
    fn send(&mut self, line: Vec<u8>) -> impl Future<Output = Result<(), Disconnected>> + Send;
}

pub const SYNC_TYPES_ORDER: &[SyncRequestType] = &[
    SyncRequestType::PendingResetV1,
    SyncRequestType::AuthUsersV1,
    SyncRequestType::AuthUsersV2,
    SyncRequestType::UsersV1,
    SyncRequestType::PartnersV1,
    SyncRequestType::AssetsV2,
    SyncRequestType::StacksV1,
    SyncRequestType::PartnerAssetsV2,
    SyncRequestType::PartnerStacksV1,
    SyncRequestType::AlbumAssetsV2,
    SyncRequestType::AlbumsV2,
    SyncRequestType::AlbumsV3,
    SyncRequestType::AlbumUsersV1,
    SyncRequestType::AlbumToAssetsV1,
    SyncRequestType::AssetExifsV1,
    SyncRequestType::AlbumAssetExifsV1,
    SyncRequestType::AssetOcrV1,
    SyncRequestType::PartnerAssetExifsV1,
    SyncRequestType::MemoriesV1,
    SyncRequestType::MemoriesV2,
    SyncRequestType::MemoryToAssetsV1,
    SyncRequestType::MemoryToAssetsV2,
    SyncRequestType::PeopleV1,
    SyncRequestType::AssetFacesV2,
    SyncRequestType::AssetFacesV3,
    SyncRequestType::UserMetadataV1,
    SyncRequestType::AssetMetadataV1,
    SyncRequestType::AssetEditsV1,
];

enum StreamError {
    Disconnected,
    Failed(ApiError),
}

impl From<Disconnected> for StreamError {
    fn from(_: Disconnected) -> Self {
        StreamError::Disconnected
    }
}

impl From<sqlx::Error> for StreamError {
    fn from(error: sqlx::Error) -> Self {
        StreamError::Failed(error.into())
    }
}

impl From<ApiError> for StreamError {
    fn from(error: ApiError) -> Self {
        StreamError::Failed(error)
    }
}

type Checkpoints = HashMap<String, SyncAck>;
type Rows<'a> = BoxStream<'a, Result<SyncRow, sqlx::Error>>;
type Mapper = fn(Data) -> Option<Data>;

pub async fn stream<S: SyncSink>(
    ctx: &Ctx,
    auth: &Auth,
    dto: &SyncStreamDto,
    sink: &mut S,
) -> ApiResult<()> {
    if dto.reset == Some(true) {
        let session_id = session_or_throw(auth)?;
        checkpoint_repo::reset_sync_progress(&ctx.db.api, session_id).await?;
    }

    let max_ack_id = checkpoint_repo::get_max_ack(&ctx.db.api).await?;

    let mut tx = ctx
        .db
        .api
        .begin_with("BEGIN ISOLATION LEVEL REPEATABLE READ")
        .await?;
    match stream_internal(auth, dto, &mut tx, sink, max_ack_id).await {
        Ok(()) => {}
        Err(StreamError::Disconnected) => {
            tracing::debug!(target: LOG_CONTEXT, "Client closed the connection");
        }
        Err(StreamError::Failed(error)) => return Err(error),
    }
    tx.commit().await?;
    Ok(())
}

fn empty_line(kind: SyncEntityType, ack: &str) -> Vec<u8> {
    line(kind.as_str(), &Vec::new(), ack)
}

async fn send_reset<S: SyncSink>(sink: &mut S) -> Result<(), StreamError> {
    let ack = to_ack(SyncEntityType::SyncResetV1.as_str(), "reset", None);
    sink.send(empty_line(SyncEntityType::SyncResetV1, &ack))
        .await?;
    Ok(())
}

async fn stream_internal<S: SyncSink>(
    auth: &Auth,
    dto: &SyncStreamDto,
    conn: &mut PgConnection,
    sink: &mut S,
    max_ack_id: String,
) -> Result<(), StreamError> {
    let session_id = session_or_throw(auth)?;
    if checkpoint_repo::is_pending_sync_reset(&mut *conn, session_id).await? {
        return send_reset(sink).await;
    }

    let rows = checkpoint_repo::get_all(&mut *conn, session_id).await?;
    let checkpoints: Checkpoints = rows
        .into_iter()
        .map(|row| (row.r#type, from_ack(&row.ack)))
        .collect();

    if needs_full_sync(&mut *conn, &checkpoints, session_id).await? {
        return send_reset(sink).await;
    }

    let now_id = checkpoint_repo::get_now(&mut *conn).await?;
    let mut run = Run {
        response: Response {
            sink,
            checkpoints,
            max_ack_id,
        },
        conn,
        now_id,
        now_text: now_id.to_string(),
        user_id: auth.user.id,
        session_id,
    };

    for request in SYNC_TYPES_ORDER {
        if dto.types.contains(request) {
            run.handle(*request, dto).await?;
        }
    }

    let ack = to_ack(SyncEntityType::SyncCompleteV1.as_str(), &run.now_text, None);
    run.response
        .write(empty_line(SyncEntityType::SyncCompleteV1, &ack))
        .await
}

fn js_parse_hex(text: &str) -> Option<f64> {
    let trimmed = immich_openapi::js::trim(text);
    let (negative, rest) = match trimmed.chars().next() {
        Some('-') => (true, &trimmed[1..]),
        Some('+') => (false, &trimmed[1..]),
        _ => (false, trimmed),
    };
    let rest = rest
        .strip_prefix("0x")
        .or_else(|| rest.strip_prefix("0X"))
        .unwrap_or(rest);
    let digits: String = rest.chars().take_while(char::is_ascii_hexdigit).collect();
    if digits.is_empty() {
        return None;
    }
    let mut value = 0.0_f64;
    for digit in digits.chars() {
        value = value * 16.0 + f64::from(digit.to_digit(16).unwrap_or(0));
    }
    Some(if negative { -value } else { value })
}

async fn needs_full_sync(
    conn: &mut PgConnection,
    checkpoints: &Checkpoints,
    session_id: Uuid,
) -> Result<bool, StreamError> {
    match checkpoints.get(SyncEntityType::SyncCompleteV1.as_str()) {
        Some(complete) => is_complete_ack_stale(complete),
        None => {
            let oldest = checkpoint_repo::get_oldest(conn, session_id).await?;
            Ok(oldest.is_some_and(|created_at| created_at < max_duration_ago()))
        }
    }
}

fn max_duration_ago() -> chrono::DateTime<chrono::Utc> {
    chrono::Utc::now() - chrono::Duration::days(MAX_DAYS)
}

fn is_complete_ack_stale(complete: &SyncAck) -> Result<bool, StreamError> {
    let Some(update_id) = complete.update_id.as_deref() else {
        return Err(StreamError::Failed(ApiError::internal(anyhow::anyhow!(
            "Cannot read properties of undefined (reading 'replaceAll')"
        ))));
    };
    let prefix: String = update_id.replace('-', "").chars().take(12).collect();
    let Some(milliseconds) = js_parse_hex(&prefix) else {
        return Ok(false);
    };
    #[allow(clippy::cast_precision_loss)]
    let threshold = max_duration_ago().timestamp_millis() as f64;
    Ok(milliseconds < threshold)
}

fn query_options<'c>(
    checkpoints: &'c Checkpoints,
    now_id: Uuid,
    user_id: Uuid,
    kind: SyncEntityType,
) -> SyncQueryOptions<'c> {
    SyncQueryOptions {
        now_id,
        user_id,
        ack: checkpoints
            .get(kind.as_str())
            .map(|ack| ack.update_id.as_deref().unwrap_or("")),
    }
}

fn is_entity_backfill_complete(create_id: &str, checkpoint: Option<&SyncAck>) -> bool {
    checkpoint.is_some_and(|checkpoint| {
        checkpoint.update_id.as_deref() == Some(create_id)
            && checkpoint.extra_id.as_deref() == Some(COMPLETE_ID)
    })
}

fn limit_ack<'i>(
    checkpoints: &'i Checkpoints,
    max_ack_id: &'i str,
    kind: SyncEntityType,
    id: &'i str,
) -> &'i str {
    let current = checkpoints
        .get(kind.as_str())
        .and_then(|ack| ack.update_id.as_deref())
        .filter(|current| !current.is_empty());
    let limit = match current {
        Some(current) if current > max_ack_id => current,
        _ => max_ack_id,
    };
    if id < limit { id } else { limit }
}

struct Response<'a, S> {
    sink: &'a mut S,
    checkpoints: Checkpoints,
    max_ack_id: String,
}

impl<S: SyncSink> Response<'_, S> {
    fn limit_ack<'i>(&'i self, kind: SyncEntityType, id: &'i str) -> &'i str {
        limit_ack(&self.checkpoints, &self.max_ack_id, kind, id)
    }

    async fn write(&mut self, line: Vec<u8>) -> Result<(), StreamError> {
        self.sink.send(line).await?;
        Ok(())
    }

    async fn send_ack(
        &mut self,
        ack_type: SyncEntityType,
        id: &str,
        extra_id: Option<&str>,
    ) -> Result<(), StreamError> {
        let ack = to_ack(ack_type.as_str(), self.limit_ack(ack_type, id), extra_id);
        self.write(empty_line(SyncEntityType::SyncAckV1, &ack))
            .await
    }
}

fn get_start_id<'c>(create_id: &str, checkpoint: Option<&'c SyncAck>) -> Option<&'c str> {
    let checkpoint = checkpoint?;
    if checkpoint.update_id.as_deref() == Some(create_id) {
        checkpoint.extra_id.as_deref()
    } else {
        None
    }
}

struct Emit<'k> {
    kind: SyncEntityType,
    key: &'static str,
    keep_key: bool,
    prefix: Option<&'k str>,
    first: Option<(SyncEntityType, &'k str)>,
    map: Mapper,
}

impl<'k> Emit<'k> {
    fn new(kind: SyncEntityType, key: &'static str, map: Mapper) -> Self {
        Self {
            kind,
            key,
            keep_key: false,
            prefix: None,
            first: None,
            map,
        }
    }

    fn upsert(kind: SyncEntityType, map: Mapper) -> Self {
        Self::new(kind, "updateId", map)
    }

    fn delete(kind: SyncEntityType) -> Self {
        Self::new(kind, "id", identity)
    }
}

async fn emit<S: SyncSink>(
    response: &mut Response<'_, S>,
    mut rows: Rows<'_>,
    spec: Emit<'_>,
) -> Result<(), StreamError> {
    let mut first = spec.first;
    while let Some(row) = rows.next().await {
        let mut data = row_to_data(row?);
        let id = if spec.keep_key {
            value_to_text(get(&data, spec.key).cloned())
        } else {
            value_to_text(take(&mut data, spec.key))
        };
        let Some(data) = (spec.map)(data) else {
            continue;
        };
        if let Some((ack_type, ack_id)) = first.take() {
            response.send_ack(ack_type, ack_id, None).await?;
        }
        let ack = match spec.prefix {
            Some(create_id) => to_ack(
                spec.kind.as_str(),
                response.limit_ack(spec.kind, create_id),
                Some(&id),
            ),
            None => to_ack(spec.kind.as_str(), response.limit_ack(spec.kind, &id), None),
        };
        response
            .write(line(spec.kind.as_str(), &data, &ack))
            .await?;
    }
    Ok(())
}

fn identity(data: Data) -> Option<Data> {
    Some(data)
}

fn map_sync_asset_v2(mut data: Data) -> Option<Data> {
    let checksum = take(&mut data, "checksum").unwrap_or(Value::Null);
    let thumbhash = take(&mut data, "thumbhash").unwrap_or(Value::Null);
    data.push(("checksum".to_owned(), checksum));
    data.push(("thumbhash".to_owned(), thumbhash));
    Some(data)
}

fn take_has_profile_image(data: &mut Data) -> Value {
    let path = take(data, "profileImagePath");
    Value::Bool(matches!(path, Some(Value::String(text)) if !text.is_empty()))
}

fn map_auth_user_v1(mut data: Data) -> Option<Data> {
    let has_profile_image = take_has_profile_image(&mut data);
    if matches!(get(&data, "oauthId"), Some(Value::Null) | None) {
        set(&mut data, "oauthId", Value::String(String::new()));
    }
    data.push(("hasProfileImage".to_owned(), has_profile_image));
    Some(data)
}

fn map_user(mut data: Data) -> Option<Data> {
    let has_profile_image = take_has_profile_image(&mut data);
    data.push(("hasProfileImage".to_owned(), has_profile_image));
    Some(data)
}

fn description_or_empty(data: &mut Data) {
    if matches!(get(data, "description"), Some(Value::Null) | None) {
        set(data, "description", Value::String(String::new()));
    }
}

fn map_album_v3(mut data: Data) -> Option<Data> {
    description_or_empty(&mut data);
    Some(data)
}

fn map_album_v2(mut data: Data) -> Option<Data> {
    description_or_empty(&mut data);
    let mut out = Data::new();
    for key in [
        "createdAt",
        "description",
        "id",
        "isActivityEnabled",
        "name",
        "order",
        "thumbnailAssetId",
        "updatedAt",
    ] {
        out.push((key.to_owned(), take(&mut data, key).unwrap_or(Value::Null)));
    }
    Some(out)
}

fn map_memory_v1(data: Data) -> Option<Data> {
    matches!(get(&data, "type"), Some(Value::String(kind)) if kind == "on_this_day").then_some(data)
}

#[derive(Clone, Copy)]
enum Entities {
    Albums,
    Partners,
}

#[derive(Clone, Copy)]
enum BackfillQuery {
    AlbumAsset(Uuid),
    AlbumAssetExif,
    AlbumToAsset,
    AlbumUser,
    PartnerAsset,
    PartnerAssetExif,
    PartnerStack,
}

impl BackfillQuery {
    fn stream<'a>(
        self,
        conn: &'a mut PgConnection,
        options: SyncBackfillOptions<'_>,
        id: Uuid,
    ) -> Rows<'a> {
        match self {
            BackfillQuery::AlbumAsset(user_id) => {
                repo::album_asset_get_backfill(conn, options, id, user_id)
            }
            BackfillQuery::AlbumAssetExif => repo::album_asset_exif_get_backfill(conn, options, id),
            BackfillQuery::AlbumToAsset => repo::album_to_asset_get_backfill(conn, options, id),
            BackfillQuery::AlbumUser => repo::album_user_get_backfill(conn, options, id),
            BackfillQuery::PartnerAsset => repo::partner_asset_get_backfill(conn, options, id),
            BackfillQuery::PartnerAssetExif => {
                repo::partner_asset_exif_get_backfill(conn, options, id)
            }
            BackfillQuery::PartnerStack => repo::partner_stack_get_backfill(conn, options, id),
        }
    }
}

struct Backfill {
    kind: SyncEntityType,
    upsert_kind: SyncEntityType,
    entities: Entities,
    query: BackfillQuery,
    map: Mapper,
}

struct Run<'a, S> {
    response: Response<'a, S>,
    conn: &'a mut PgConnection,
    now_id: Uuid,
    now_text: String,
    user_id: Uuid,
    session_id: Uuid,
}

impl<S: SyncSink> Run<'_, S> {
    async fn handle(
        &mut self,
        request: SyncRequestType,
        dto: &SyncStreamDto,
    ) -> Result<(), StreamError> {
        match request {
            SyncRequestType::PendingResetV1 => self.pending_reset_v1(dto).await,
            SyncRequestType::AuthUsersV1 => {
                self.auth_users(SyncEntityType::AuthUserV1, map_auth_user_v1)
                    .await
            }
            SyncRequestType::AuthUsersV2 => {
                self.auth_users(SyncEntityType::AuthUserV2, map_user).await
            }
            SyncRequestType::UsersV1 => self.users_v1().await,
            SyncRequestType::PartnersV1 => self.partners_v1().await,
            SyncRequestType::AssetsV2 => self.assets_v2().await,
            SyncRequestType::StacksV1 => self.stacks_v1().await,
            SyncRequestType::PartnerAssetsV2 => self.partner_assets_v2().await,
            SyncRequestType::PartnerStacksV1 => self.partner_stacks_v1().await,
            SyncRequestType::AlbumAssetsV2 => self.album_assets_v2().await,
            SyncRequestType::AlbumsV2 => self.albums(SyncEntityType::AlbumV2, map_album_v2).await,
            SyncRequestType::AlbumsV3 => self.albums(SyncEntityType::AlbumV3, map_album_v3).await,
            SyncRequestType::AlbumUsersV1 => self.album_users_v1().await,
            SyncRequestType::AlbumToAssetsV1 => self.album_to_assets_v1().await,
            SyncRequestType::AssetExifsV1 => self.asset_exifs_v1().await,
            SyncRequestType::AlbumAssetExifsV1 => self.album_asset_exifs_v1().await,
            SyncRequestType::AssetOcrV1 => self.asset_ocr_v1().await,
            SyncRequestType::PartnerAssetExifsV1 => self.partner_asset_exifs_v1().await,
            SyncRequestType::MemoriesV1 => {
                self.memories(SyncEntityType::MemoryV1, map_memory_v1).await
            }
            SyncRequestType::MemoriesV2 => self.memories(SyncEntityType::MemoryV2, identity).await,
            SyncRequestType::MemoryToAssetsV1 => {
                self.memory_assets(SyncEntityType::MemoryToAssetV1).await
            }
            SyncRequestType::MemoryToAssetsV2 => {
                self.memory_assets(SyncEntityType::MemoryToAssetV2).await
            }
            SyncRequestType::PeopleV1 => self.people_v1().await,
            SyncRequestType::AssetFacesV2 => self.asset_faces(SyncEntityType::AssetFaceV2).await,
            SyncRequestType::AssetFacesV3 => self.asset_faces(SyncEntityType::AssetFaceV3).await,
            SyncRequestType::UserMetadataV1 => self.user_metadata_v1().await,
            SyncRequestType::AssetMetadataV1 => self.asset_metadata_v1().await,
            SyncRequestType::AssetEditsV1 => self.asset_edits_v1().await,
        }
    }

    async fn auth_users(&mut self, kind: SyncEntityType, map: Mapper) -> Result<(), StreamError> {
        let options = query_options(&self.response.checkpoints, self.now_id, self.user_id, kind);
        let rows = repo::auth_user_get_upserts(self.conn, options);
        emit(&mut self.response, rows, Emit::upsert(kind, map)).await
    }

    async fn users_v1(&mut self) -> Result<(), StreamError> {
        let delete = SyncEntityType::UserDeleteV1;
        let options = query_options(
            &self.response.checkpoints,
            self.now_id,
            self.user_id,
            delete,
        );
        let rows = repo::user_get_deletes(self.conn, options);
        emit(&mut self.response, rows, Emit::delete(delete)).await?;

        let upsert = SyncEntityType::UserV1;
        let options = query_options(
            &self.response.checkpoints,
            self.now_id,
            self.user_id,
            upsert,
        );
        let rows = repo::user_get_upserts(self.conn, options);
        emit(&mut self.response, rows, Emit::upsert(upsert, map_user)).await
    }

    async fn partners_v1(&mut self) -> Result<(), StreamError> {
        let delete = SyncEntityType::PartnerDeleteV1;
        let options = query_options(
            &self.response.checkpoints,
            self.now_id,
            self.user_id,
            delete,
        );
        let rows = repo::partner_get_deletes(self.conn, options);
        emit(&mut self.response, rows, Emit::delete(delete)).await?;

        let upsert = SyncEntityType::PartnerV1;
        let options = query_options(
            &self.response.checkpoints,
            self.now_id,
            self.user_id,
            upsert,
        );
        let rows = repo::partner_get_upserts(self.conn, options);
        emit(&mut self.response, rows, Emit::upsert(upsert, identity)).await
    }

    async fn assets_v2(&mut self) -> Result<(), StreamError> {
        let delete = SyncEntityType::AssetDeleteV1;
        let options = query_options(
            &self.response.checkpoints,
            self.now_id,
            self.user_id,
            delete,
        );
        let rows = repo::asset_get_deletes(self.conn, options);
        emit(&mut self.response, rows, Emit::delete(delete)).await?;

        let upsert = SyncEntityType::AssetV2;
        let options = query_options(
            &self.response.checkpoints,
            self.now_id,
            self.user_id,
            upsert,
        );
        let rows = repo::asset_get_upserts(self.conn, options);
        emit(
            &mut self.response,
            rows,
            Emit::upsert(upsert, map_sync_asset_v2),
        )
        .await
    }

    async fn backfill(&mut self, spec: Backfill) -> Result<(), StreamError> {
        let backfill_checkpoint = self.response.checkpoints.get(spec.kind.as_str()).cloned();
        let created = SyncCreatedAfterOptions {
            now_id: self.now_id,
            user_id: self.user_id,
            after_create_id: backfill_checkpoint
                .as_ref()
                .and_then(|checkpoint| checkpoint.update_id.as_deref()),
        };
        let entities: Vec<CreatedAfterRow> = match spec.entities {
            Entities::Albums => repo::album_get_created_after(self.conn, created).await?,
            Entities::Partners => repo::partner_get_created_after(self.conn, created).await?,
        };

        let upsert_checkpoint = self
            .response
            .checkpoints
            .get(spec.upsert_kind.as_str())
            .cloned();
        if let Some(upsert_checkpoint) = upsert_checkpoint {
            let end_id = upsert_checkpoint.update_id.unwrap_or_default();
            for entity in entities {
                let create_id = entity.create_id.to_string();
                if is_entity_backfill_complete(&create_id, backfill_checkpoint.as_ref()) {
                    continue;
                }
                let options = SyncBackfillOptions {
                    now_id: self.now_id,
                    after_update_id: get_start_id(&create_id, backfill_checkpoint.as_ref()),
                    before_update_id: &end_id,
                };
                let rows = spec.query.stream(self.conn, options, entity.id);
                let mut emit_spec = Emit::upsert(spec.kind, spec.map);
                emit_spec.prefix = Some(&create_id);
                emit(&mut self.response, rows, emit_spec).await?;

                self.response
                    .send_ack(spec.kind, &create_id, Some(COMPLETE_ID))
                    .await?;
            }
        } else if let Some(last) = entities.last() {
            let create_id = last.create_id.to_string();
            let limited = self.response.limit_ack(spec.kind, &create_id);
            let item = checkpoint_repo::CheckpointInsert {
                session_id: self.session_id,
                r#type: spec.kind.as_str().to_owned(),
                ack: to_ack(spec.kind.as_str(), limited, Some(COMPLETE_ID)),
            };
            checkpoint_repo::upsert_all(&mut *self.conn, std::slice::from_ref(&item)).await?;
        }
        Ok(())
    }

    async fn partner_assets_v2(&mut self) -> Result<(), StreamError> {
        let delete = SyncEntityType::PartnerAssetDeleteV1;
        let options = query_options(
            &self.response.checkpoints,
            self.now_id,
            self.user_id,
            delete,
        );
        let rows = repo::partner_asset_get_deletes(self.conn, options);
        emit(&mut self.response, rows, Emit::delete(delete)).await?;

        self.backfill(Backfill {
            kind: SyncEntityType::PartnerAssetBackfillV2,
            upsert_kind: SyncEntityType::PartnerAssetV2,
            entities: Entities::Partners,
            query: BackfillQuery::PartnerAsset,
            map: map_sync_asset_v2,
        })
        .await?;

        let upsert = SyncEntityType::PartnerAssetV2;
        let options = query_options(
            &self.response.checkpoints,
            self.now_id,
            self.user_id,
            upsert,
        );
        let rows = repo::partner_asset_get_upserts(self.conn, options);
        emit(
            &mut self.response,
            rows,
            Emit::upsert(upsert, map_sync_asset_v2),
        )
        .await
    }

    async fn asset_exifs_v1(&mut self) -> Result<(), StreamError> {
        let upsert = SyncEntityType::AssetExifV1;
        let options = query_options(
            &self.response.checkpoints,
            self.now_id,
            self.user_id,
            upsert,
        );
        let rows = repo::asset_exif_get_upserts(self.conn, options);
        emit(&mut self.response, rows, Emit::upsert(upsert, identity)).await
    }

    async fn asset_edits_v1(&mut self) -> Result<(), StreamError> {
        let delete = SyncEntityType::AssetEditDeleteV1;
        let options = query_options(
            &self.response.checkpoints,
            self.now_id,
            self.user_id,
            delete,
        );
        let rows = repo::asset_edit_get_deletes(self.conn, options);
        emit(&mut self.response, rows, Emit::delete(delete)).await?;

        let upsert = SyncEntityType::AssetEditV1;
        let options = query_options(
            &self.response.checkpoints,
            self.now_id,
            self.user_id,
            upsert,
        );
        let rows = repo::asset_edit_get_upserts(self.conn, options);
        emit(&mut self.response, rows, Emit::upsert(upsert, identity)).await
    }

    async fn partner_asset_exifs_v1(&mut self) -> Result<(), StreamError> {
        self.backfill(Backfill {
            kind: SyncEntityType::PartnerAssetExifBackfillV1,
            upsert_kind: SyncEntityType::PartnerAssetExifV1,
            entities: Entities::Partners,
            query: BackfillQuery::PartnerAssetExif,
            map: identity,
        })
        .await?;

        let upsert = SyncEntityType::PartnerAssetExifV1;
        let options = query_options(
            &self.response.checkpoints,
            self.now_id,
            self.user_id,
            upsert,
        );
        let rows = repo::partner_asset_exif_get_upserts(self.conn, options);
        emit(&mut self.response, rows, Emit::upsert(upsert, identity)).await
    }

    async fn albums(&mut self, kind: SyncEntityType, map: Mapper) -> Result<(), StreamError> {
        let delete = SyncEntityType::AlbumDeleteV1;
        let options = query_options(
            &self.response.checkpoints,
            self.now_id,
            self.user_id,
            delete,
        );
        let rows = repo::album_get_deletes(self.conn, options);
        emit(&mut self.response, rows, Emit::delete(delete)).await?;

        let options = query_options(&self.response.checkpoints, self.now_id, self.user_id, kind);
        let rows = repo::album_get_upserts(self.conn, options);
        emit(&mut self.response, rows, Emit::upsert(kind, map)).await
    }

    async fn album_users_v1(&mut self) -> Result<(), StreamError> {
        let delete = SyncEntityType::AlbumUserDeleteV1;
        let options = query_options(
            &self.response.checkpoints,
            self.now_id,
            self.user_id,
            delete,
        );
        let rows = repo::album_user_get_deletes(self.conn, options);
        emit(&mut self.response, rows, Emit::delete(delete)).await?;

        self.backfill(Backfill {
            kind: SyncEntityType::AlbumUserBackfillV1,
            upsert_kind: SyncEntityType::AlbumUserV1,
            entities: Entities::Albums,
            query: BackfillQuery::AlbumUser,
            map: identity,
        })
        .await?;

        let upsert = SyncEntityType::AlbumUserV1;
        let options = query_options(
            &self.response.checkpoints,
            self.now_id,
            self.user_id,
            upsert,
        );
        let rows = repo::album_user_get_upserts(self.conn, options);
        emit(&mut self.response, rows, Emit::upsert(upsert, identity)).await
    }

    async fn album_assets_v2(&mut self) -> Result<(), StreamError> {
        let update = SyncEntityType::AlbumAssetUpdateV2;
        let create = SyncEntityType::AlbumAssetCreateV2;
        self.backfill(Backfill {
            kind: SyncEntityType::AlbumAssetBackfillV2,
            upsert_kind: create,
            entities: Entities::Albums,
            query: BackfillQuery::AlbumAsset(self.user_id),
            map: map_sync_asset_v2,
        })
        .await?;

        if let Some(create_checkpoint) = self.response.checkpoints.get(create.as_str()) {
            let upto = create_checkpoint.update_id.clone().unwrap_or_default();
            let options = query_options(
                &self.response.checkpoints,
                self.now_id,
                self.user_id,
                update,
            );
            let rows = repo::album_asset_get_updates(self.conn, options, &upto);
            emit(
                &mut self.response,
                rows,
                Emit::upsert(update, map_sync_asset_v2),
            )
            .await?;
        }

        let options = query_options(
            &self.response.checkpoints,
            self.now_id,
            self.user_id,
            create,
        );
        let rows = repo::album_asset_get_creates(self.conn, options);
        let mut spec = Emit::upsert(create, map_sync_asset_v2);
        spec.first = Some((update, &self.now_text));
        emit(&mut self.response, rows, spec).await
    }

    async fn album_asset_exifs_v1(&mut self) -> Result<(), StreamError> {
        let update = SyncEntityType::AlbumAssetExifUpdateV1;
        let create = SyncEntityType::AlbumAssetExifCreateV1;
        self.backfill(Backfill {
            kind: SyncEntityType::AlbumAssetExifBackfillV1,
            upsert_kind: create,
            entities: Entities::Albums,
            query: BackfillQuery::AlbumAssetExif,
            map: identity,
        })
        .await?;

        if let Some(create_checkpoint) = self.response.checkpoints.get(create.as_str()) {
            let upto = create_checkpoint.update_id.clone().unwrap_or_default();
            let options = query_options(
                &self.response.checkpoints,
                self.now_id,
                self.user_id,
                update,
            );
            let rows = repo::album_asset_exif_get_updates(self.conn, options, &upto);
            emit(&mut self.response, rows, Emit::upsert(update, identity)).await?;
        }

        let options = query_options(
            &self.response.checkpoints,
            self.now_id,
            self.user_id,
            create,
        );
        let rows = repo::album_asset_exif_get_creates(self.conn, options);
        let mut spec = Emit::upsert(create, identity);
        spec.first = Some((update, &self.now_text));
        emit(&mut self.response, rows, spec).await
    }

    async fn album_to_assets_v1(&mut self) -> Result<(), StreamError> {
        let delete = SyncEntityType::AlbumToAssetDeleteV1;
        let options = query_options(
            &self.response.checkpoints,
            self.now_id,
            self.user_id,
            delete,
        );
        let rows = repo::album_to_asset_get_deletes(self.conn, options);
        emit(&mut self.response, rows, Emit::delete(delete)).await?;

        self.backfill(Backfill {
            kind: SyncEntityType::AlbumToAssetBackfillV1,
            upsert_kind: SyncEntityType::AlbumToAssetV1,
            entities: Entities::Albums,
            query: BackfillQuery::AlbumToAsset,
            map: identity,
        })
        .await?;

        let upsert = SyncEntityType::AlbumToAssetV1;
        let options = query_options(
            &self.response.checkpoints,
            self.now_id,
            self.user_id,
            upsert,
        );
        let rows = repo::album_to_asset_get_upserts(self.conn, options);
        emit(&mut self.response, rows, Emit::upsert(upsert, identity)).await
    }

    async fn memories(&mut self, kind: SyncEntityType, map: Mapper) -> Result<(), StreamError> {
        let delete = SyncEntityType::MemoryDeleteV1;
        let options = query_options(
            &self.response.checkpoints,
            self.now_id,
            self.user_id,
            delete,
        );
        let rows = repo::memory_get_deletes(self.conn, options);
        emit(&mut self.response, rows, Emit::delete(delete)).await?;

        let options = query_options(&self.response.checkpoints, self.now_id, self.user_id, kind);
        let rows = repo::memory_get_upserts(self.conn, options);
        emit(&mut self.response, rows, Emit::upsert(kind, map)).await
    }

    async fn memory_assets(&mut self, kind: SyncEntityType) -> Result<(), StreamError> {
        let delete = SyncEntityType::MemoryToAssetDeleteV1;
        let options = query_options(
            &self.response.checkpoints,
            self.now_id,
            self.user_id,
            delete,
        );
        let rows = repo::memory_to_asset_get_deletes(self.conn, options);
        emit(&mut self.response, rows, Emit::delete(delete)).await?;

        let options = query_options(&self.response.checkpoints, self.now_id, self.user_id, kind);
        let rows = if kind == SyncEntityType::MemoryToAssetV1 {
            repo::memory_to_asset_get_upserts_v1(self.conn, options)
        } else {
            repo::memory_to_asset_get_upserts(self.conn, options)
        };
        emit(&mut self.response, rows, Emit::upsert(kind, identity)).await
    }

    async fn stacks_v1(&mut self) -> Result<(), StreamError> {
        let delete = SyncEntityType::StackDeleteV1;
        let options = query_options(
            &self.response.checkpoints,
            self.now_id,
            self.user_id,
            delete,
        );
        let rows = repo::stack_get_deletes(self.conn, options);
        emit(&mut self.response, rows, Emit::delete(delete)).await?;

        let upsert = SyncEntityType::StackV1;
        let options = query_options(
            &self.response.checkpoints,
            self.now_id,
            self.user_id,
            upsert,
        );
        let rows = repo::stack_get_upserts(self.conn, options);
        emit(&mut self.response, rows, Emit::upsert(upsert, identity)).await
    }

    async fn partner_stacks_v1(&mut self) -> Result<(), StreamError> {
        let delete = SyncEntityType::PartnerStackDeleteV1;
        let options = query_options(
            &self.response.checkpoints,
            self.now_id,
            self.user_id,
            delete,
        );
        let rows = repo::partner_stack_get_deletes(self.conn, options);
        emit(&mut self.response, rows, Emit::delete(delete)).await?;

        self.backfill(Backfill {
            kind: SyncEntityType::PartnerStackBackfillV1,
            upsert_kind: SyncEntityType::PartnerStackV1,
            entities: Entities::Partners,
            query: BackfillQuery::PartnerStack,
            map: identity,
        })
        .await?;

        let upsert = SyncEntityType::PartnerStackV1;
        let options = query_options(
            &self.response.checkpoints,
            self.now_id,
            self.user_id,
            upsert,
        );
        let rows = repo::partner_stack_get_upserts(self.conn, options);
        emit(&mut self.response, rows, Emit::upsert(upsert, identity)).await
    }

    async fn people_v1(&mut self) -> Result<(), StreamError> {
        let delete = SyncEntityType::PersonDeleteV1;
        let options = query_options(
            &self.response.checkpoints,
            self.now_id,
            self.user_id,
            delete,
        );
        let rows = repo::person_get_deletes(self.conn, options);
        emit(&mut self.response, rows, Emit::delete(delete)).await?;

        let upsert = SyncEntityType::PersonV1;
        let options = query_options(
            &self.response.checkpoints,
            self.now_id,
            self.user_id,
            upsert,
        );
        let rows = repo::person_get_upserts(self.conn, options);
        emit(&mut self.response, rows, Emit::upsert(upsert, identity)).await
    }

    async fn asset_faces(&mut self, kind: SyncEntityType) -> Result<(), StreamError> {
        let delete = SyncEntityType::AssetFaceDeleteV1;
        let v3 = kind == SyncEntityType::AssetFaceV3;
        let options = query_options(
            &self.response.checkpoints,
            self.now_id,
            self.user_id,
            delete,
        );
        let rows = if v3 {
            repo::asset_face_get_deletes_v3(self.conn, options)
        } else {
            repo::asset_face_get_deletes_v2(self.conn, options)
        };
        emit(&mut self.response, rows, Emit::delete(delete)).await?;

        let options = query_options(&self.response.checkpoints, self.now_id, self.user_id, kind);
        let rows = if v3 {
            repo::asset_face_get_upserts_v3(self.conn, options)
        } else {
            repo::asset_face_get_upserts_v2(self.conn, options)
        };
        emit(&mut self.response, rows, Emit::upsert(kind, identity)).await
    }

    async fn user_metadata_v1(&mut self) -> Result<(), StreamError> {
        let delete = SyncEntityType::UserMetadataDeleteV1;
        let options = query_options(
            &self.response.checkpoints,
            self.now_id,
            self.user_id,
            delete,
        );
        let rows = repo::user_metadata_get_deletes(self.conn, options);
        emit(&mut self.response, rows, Emit::delete(delete)).await?;

        let upsert = SyncEntityType::UserMetadataV1;
        let options = query_options(
            &self.response.checkpoints,
            self.now_id,
            self.user_id,
            upsert,
        );
        let rows = repo::user_metadata_get_upserts(self.conn, options);
        emit(&mut self.response, rows, Emit::upsert(upsert, identity)).await
    }

    async fn asset_metadata_v1(&mut self) -> Result<(), StreamError> {
        let delete = SyncEntityType::AssetMetadataDeleteV1;
        let options = query_options(
            &self.response.checkpoints,
            self.now_id,
            self.user_id,
            delete,
        );
        let rows = repo::asset_metadata_get_deletes(self.conn, options, self.user_id);
        emit(&mut self.response, rows, Emit::delete(delete)).await?;

        let upsert = SyncEntityType::AssetMetadataV1;
        let options = query_options(
            &self.response.checkpoints,
            self.now_id,
            self.user_id,
            upsert,
        );
        let rows = repo::asset_metadata_get_upserts(self.conn, options, self.user_id);
        emit(&mut self.response, rows, Emit::upsert(upsert, identity)).await
    }

    async fn asset_ocr_v1(&mut self) -> Result<(), StreamError> {
        let delete = SyncEntityType::AssetOcrDeleteV1;
        let options = query_options(
            &self.response.checkpoints,
            self.now_id,
            self.user_id,
            delete,
        );
        let rows = repo::asset_ocr_get_deletes(self.conn, options, self.user_id);
        let mut spec = Emit::delete(delete);
        spec.keep_key = true;
        emit(&mut self.response, rows, spec).await?;

        let upsert = SyncEntityType::AssetOcrV1;
        let options = query_options(
            &self.response.checkpoints,
            self.now_id,
            self.user_id,
            upsert,
        );
        let rows = repo::asset_ocr_get_upserts(self.conn, options, self.user_id);
        emit(&mut self.response, rows, Emit::upsert(upsert, identity)).await
    }

    async fn pending_reset_v1(&mut self, dto: &SyncStreamDto) -> Result<(), StreamError> {
        let pending = checkpoint_repo::get_pending_resets(&mut *self.conn, self.session_id).await?;
        for (request, entity) in SYNC_RESETTABLE_TYPES {
            if !dto.types.contains(request) || !pending.iter().any(|kind| kind == entity.as_str()) {
                continue;
            }
            let data: Data = vec![(
                "type".to_owned(),
                Value::String(request.as_str().to_owned()),
            )];
            let ack = to_ack(
                SyncEntityType::SyncPendingResetV1.as_str(),
                request.as_str(),
                None,
            );
            self.response
                .write(line(
                    SyncEntityType::SyncPendingResetV1.as_str(),
                    &data,
                    &ack,
                ))
                .await?;
            self.response.checkpoints.remove(entity.as_str());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hex_like_js() {
        assert_eq!(
            js_parse_hex("0190a1b2c3d4"),
            Some(f64::from(0x0190_a1b2_u32) * 65536.0 + f64::from(0xc3d4_u32))
        );
        assert_eq!(js_parse_hex("zz"), None);
        assert_eq!(js_parse_hex("12zz"), Some(18.0));
        assert_eq!(js_parse_hex("-1"), Some(-1.0));
    }

    #[test]
    fn full_sync_after_thirty_days() {
        let old = from_ack("SyncCompleteV1|00000000-0000-7000-8000-000000000000");
        assert!(matches!(is_complete_ack_stale(&old), Ok(true)));
        let millis = chrono::Utc::now().timestamp_millis();
        let hex = format!("{millis:012x}");
        let recent = format!("{}-{}-7000-8000-000000000000", &hex[..8], &hex[8..12]);
        let recent = from_ack(&format!("SyncCompleteV1|{recent}"));
        assert!(matches!(is_complete_ack_stale(&recent), Ok(false)));
    }

    #[test]
    fn limits_acks_to_the_max_ack_or_the_current_checkpoint() {
        let max = "0190a1b2-c3d4-7000-8000-000000000000";
        let below = "0190a1b2-c3d3-7fff-8000-000000000000";
        let above = "0190a1b2-c3d5-7000-8000-000000000000";
        let further = "0190a1b2-c3d6-7000-8000-000000000000";
        let mut checkpoints = Checkpoints::new();
        let kind = SyncEntityType::AssetV2;
        assert_eq!(limit_ack(&checkpoints, max, kind, below), below);
        assert_eq!(limit_ack(&checkpoints, max, kind, above), max);
        checkpoints.insert(
            kind.as_str().to_owned(),
            from_ack(&format!("AssetV2|{above}")),
        );
        assert_eq!(limit_ack(&checkpoints, max, kind, further), above);
        assert_eq!(limit_ack(&checkpoints, max, kind, below), below);
        assert_eq!(
            limit_ack(&checkpoints, max, SyncEntityType::AssetDeleteV1, further),
            max
        );
        checkpoints.insert(
            kind.as_str().to_owned(),
            from_ack(&format!("AssetV2|{below}")),
        );
        assert_eq!(limit_ack(&checkpoints, max, kind, further), max);
    }

    #[test]
    fn album_v2_reorders_keys() {
        let data: Data = vec![
            ("id".to_owned(), Value::from("a")),
            ("name".to_owned(), Value::from("n")),
            ("description".to_owned(), Value::Null),
            ("createdAt".to_owned(), Value::from("c")),
            ("updatedAt".to_owned(), Value::from("u")),
            ("thumbnailAssetId".to_owned(), Value::Null),
            ("isActivityEnabled".to_owned(), Value::Bool(true)),
            ("isPinned".to_owned(), Value::Bool(false)),
            ("order".to_owned(), Value::from("desc")),
        ];
        let keys: Vec<String> = map_album_v2(data)
            .unwrap_or_default()
            .into_iter()
            .map(|(key, _)| key)
            .collect();
        assert_eq!(
            keys,
            [
                "createdAt",
                "description",
                "id",
                "isActivityEnabled",
                "name",
                "order",
                "thumbnailAssetId",
                "updatedAt"
            ]
        );
    }
}
