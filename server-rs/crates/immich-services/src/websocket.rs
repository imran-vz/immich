use immich_openapi::{
    AssetResponseDto, ReleaseEventV1, ServerVersionResponseDto, SyncAssetEditV1, SyncAssetExifV1,
    SyncAssetV2,
};
use serde::Serialize;
use serde::ser::SerializeTuple;
use serde_json::Value;
use uuid::Uuid;

use crate::ctx::Ctx;
use crate::version::server_version_response;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AppRestartEvent {
    #[serde(rename = "isMaintenanceMode")]
    pub is_maintenance_mode: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ResourceEvent {
    pub changed: Vec<String>,
    pub deleted: Vec<String>,
    #[serde(rename = "correlationId", skip_serializing_if = "Option::is_none")]
    pub correlation_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AssetUploadReady {
    pub asset: SyncAssetV2,
    pub exif: SyncAssetExifV1,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AssetEditReady {
    pub asset: SyncAssetV2,
    pub edit: Vec<SyncAssetEditV1>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ClientEvent {
    OnUploadSuccess(Box<AssetResponseDto>),
    OnUserDelete(Uuid),
    OnAssetDelete(Uuid),
    OnAssetTrash(Vec<Uuid>),
    OnAssetUpdate(Box<AssetResponseDto>),
    OnAssetHidden(Uuid),
    OnAssetRestore(Vec<Uuid>),
    OnAssetStackUpdate(Vec<Uuid>),
    OnAlbumUpdate(Uuid),
    OnPersonThumbnail(Uuid),
    OnServerVersion(ServerVersionResponseDto),
    OnConfigUpdate,
    OnNewRelease(Box<ReleaseEventV1>),
    OnNotification(Box<crate::notification::NotificationResponseDto>),
    OnSessionDelete(Uuid),
    AssetUploadReadyV2(Box<AssetUploadReady>),
    AppRestartV1(AppRestartEvent),
    AssetEditReadyV2(Box<AssetEditReady>),
    ResourceEventV1(ResourceEvent),
}

fn one(value: impl Serialize) -> Result<Vec<Value>, serde_json::Error> {
    Ok(vec![serde_json::to_value(value)?])
}

impl ClientEvent {
    pub fn name(&self) -> &'static str {
        match self {
            ClientEvent::OnUploadSuccess(_) => "on_upload_success",
            ClientEvent::OnUserDelete(_) => "on_user_delete",
            ClientEvent::OnAssetDelete(_) => "on_asset_delete",
            ClientEvent::OnAssetTrash(_) => "on_asset_trash",
            ClientEvent::OnAssetUpdate(_) => "on_asset_update",
            ClientEvent::OnAssetHidden(_) => "on_asset_hidden",
            ClientEvent::OnAssetRestore(_) => "on_asset_restore",
            ClientEvent::OnAssetStackUpdate(_) => "on_asset_stack_update",
            ClientEvent::OnAlbumUpdate(_) => "on_album_update",
            ClientEvent::OnPersonThumbnail(_) => "on_person_thumbnail",
            ClientEvent::OnServerVersion(_) => "on_server_version",
            ClientEvent::OnConfigUpdate => "on_config_update",
            ClientEvent::OnNewRelease(_) => "on_new_release",
            ClientEvent::OnNotification(_) => "on_notification",
            ClientEvent::OnSessionDelete(_) => "on_session_delete",
            ClientEvent::AssetUploadReadyV2(_) => "AssetUploadReadyV2",
            ClientEvent::AppRestartV1(_) => "AppRestartV1",
            ClientEvent::AssetEditReadyV2(_) => "AssetEditReadyV2",
            ClientEvent::ResourceEventV1(_) => "ResourceEventV1",
        }
    }

    pub fn args(&self) -> Result<Vec<Value>, serde_json::Error> {
        match self {
            ClientEvent::OnUploadSuccess(asset) | ClientEvent::OnAssetUpdate(asset) => one(asset),
            ClientEvent::OnUserDelete(id)
            | ClientEvent::OnAssetDelete(id)
            | ClientEvent::OnAssetHidden(id)
            | ClientEvent::OnAlbumUpdate(id)
            | ClientEvent::OnPersonThumbnail(id)
            | ClientEvent::OnSessionDelete(id) => one(id),
            ClientEvent::OnAssetTrash(ids) | ClientEvent::OnAssetRestore(ids) => one(ids),
            ClientEvent::OnAssetStackUpdate(ids) => ids.iter().map(serde_json::to_value).collect(),
            ClientEvent::OnServerVersion(version) => one(version),
            ClientEvent::OnConfigUpdate => Ok(Vec::new()),
            ClientEvent::OnNewRelease(release) => one(release),
            ClientEvent::OnNotification(notification) => one(notification),
            ClientEvent::AssetUploadReadyV2(event) => one(event),
            ClientEvent::AppRestartV1(event) => one(event),
            ClientEvent::AssetEditReadyV2(event) => one(event),
            ClientEvent::ResourceEventV1(event) => one(event),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Args(pub Vec<Value>);

impl Serialize for Args {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut tuple = serializer.serialize_tuple(self.0.len())?;
        for value in &self.0 {
            let text =
                immich_openapi::js::to_json_string(value).map_err(serde::ser::Error::custom)?;
            let raw = serde_json::value::RawValue::from_string(text)
                .map_err(serde::ser::Error::custom)?;
            tuple.serialize_element(&raw)?;
        }
        tuple.end()
    }
}

pub async fn on_websocket_connect(ctx: &Ctx, user_id: Uuid) {
    ctx.ws.client_send(
        [user_id.to_string()],
        ClientEvent::OnServerVersion(server_version_response()),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_args() {
        let id = Uuid::nil();
        let event = ClientEvent::OnAssetStackUpdate(vec![id, id]);
        assert_eq!(event.name(), "on_asset_stack_update");
        assert_eq!(event.args().map(|args| args.len()).ok(), Some(2));
        assert_eq!(ClientEvent::OnConfigUpdate.args().ok(), Some(Vec::new()));
        let restart = ClientEvent::AppRestartV1(AppRestartEvent {
            is_maintenance_mode: true,
        });
        assert_eq!(
            restart.args().ok(),
            Some(vec![serde_json::json!({ "isMaintenanceMode": true })])
        );
    }

    #[test]
    fn args_print_numbers_like_javascript() {
        let args = Args(vec![
            serde_json::json!({ "latitude": 1e-6, "ratio": 2.0 }),
            serde_json::json!(-0.0),
        ]);
        assert_eq!(
            serde_json::to_string(&args).ok().as_deref(),
            Some(r#"[{"latitude":0.000001,"ratio":2},0]"#)
        );
    }
}
