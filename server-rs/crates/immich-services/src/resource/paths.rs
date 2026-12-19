use std::fmt::Display;

use immich_openapi::QueueName;

pub fn activities() -> String {
    "/activities".to_owned()
}

pub fn activity_statistics() -> String {
    "/activities/statistics".to_owned()
}

pub fn admin_config() -> String {
    "/admin/config".to_owned()
}

pub fn database_backups() -> String {
    "/admin/database-backups".to_owned()
}

pub fn integrity_report() -> String {
    "/admin/integrity/report".to_owned()
}

pub fn integrity_report_summary() -> String {
    "/admin/integrity/summary".to_owned()
}

pub fn admin_users() -> String {
    "/admin/users".to_owned()
}

pub fn admin_user(id: impl Display) -> String {
    format!("/admin/users/{id}")
}

pub fn admin_user_preferences(id: impl Display) -> String {
    format!("/admin/users/{id}/preferences")
}

pub fn albums() -> String {
    "/albums".to_owned()
}

pub fn album_statistics() -> String {
    "/albums/statistics".to_owned()
}

pub fn album(id: impl Display) -> String {
    format!("/albums/{id}")
}

pub fn api_keys() -> String {
    "/api-keys".to_owned()
}

pub fn api_key(id: impl Display) -> String {
    format!("/api-keys/{id}")
}

pub fn asset_file(id: impl Display) -> String {
    format!("/asset-files/{id}")
}

pub fn assets() -> String {
    "/assets".to_owned()
}

pub fn asset_statistics() -> String {
    "/assets/statistics".to_owned()
}

pub fn asset(id: impl Display) -> String {
    format!("/assets/{id}")
}

pub fn auth_status() -> String {
    "/auth/status".to_owned()
}

pub fn cluster_group_requests() -> String {
    "/cluster-groups/requests".to_owned()
}

pub fn cluster_group(id: impl Display) -> String {
    format!("/cluster-groups/{id}")
}

pub fn cluster_group_requests_for_group(id: impl Display) -> String {
    format!("/cluster-groups/{id}/requests")
}

pub fn duplicates() -> String {
    "/duplicates".to_owned()
}

pub fn faces() -> String {
    "/faces".to_owned()
}

pub fn jobs() -> String {
    "/jobs".to_owned()
}

pub fn libraries() -> String {
    "/libraries".to_owned()
}

pub fn library(id: impl Display) -> String {
    format!("/libraries/{id}")
}

pub fn map_markers() -> String {
    "/map/markers".to_owned()
}

pub fn memories() -> String {
    "/memories".to_owned()
}

pub fn memory(id: impl Display) -> String {
    format!("/memories/{id}")
}

pub fn notifications() -> String {
    "/notifications".to_owned()
}

pub fn notification(id: impl Display) -> String {
    format!("/notifications/{id}")
}

pub fn partners() -> String {
    "/partners".to_owned()
}

pub fn passkeys() -> String {
    "/passkeys".to_owned()
}

pub fn passkey(id: impl Display) -> String {
    format!("/passkeys/{id}")
}

pub fn people() -> String {
    "/people".to_owned()
}

pub fn person(id: impl Display) -> String {
    format!("/people/{id}")
}

pub fn queue(name: QueueName) -> String {
    format!("/queues/{}", name.as_str())
}

pub fn search() -> String {
    "/search".to_owned()
}

pub fn search_person() -> String {
    "/search/person".to_owned()
}

pub fn server_about() -> String {
    "/server/about".to_owned()
}

pub fn server_license() -> String {
    "/server/license".to_owned()
}

pub fn sessions() -> String {
    "/sessions".to_owned()
}

pub fn shared_links() -> String {
    "/shared-links".to_owned()
}

pub fn shared_link(id: impl Display) -> String {
    format!("/shared-links/{id}")
}

pub fn stacks() -> String {
    "/stacks".to_owned()
}

pub fn stack(id: impl Display) -> String {
    format!("/stacks/{id}")
}

pub fn admin_onboarding() -> String {
    "/system-metadata/admin-onboarding".to_owned()
}

pub fn tags() -> String {
    "/tags".to_owned()
}

pub fn tag(id: impl Display) -> String {
    format!("/tags/{id}")
}

pub fn my_user() -> String {
    "/users/me".to_owned()
}

pub fn my_preferences() -> String {
    "/users/me/preferences".to_owned()
}

pub fn my_license() -> String {
    "/users/me/license".to_owned()
}

pub fn my_onboarding() -> String {
    "/users/me/onboarding".to_owned()
}

pub fn user(id: impl Display) -> String {
    format!("/users/{id}")
}

pub fn view() -> String {
    "/view".to_owned()
}

pub fn workflows() -> String {
    "/workflows".to_owned()
}

pub fn workflow(id: impl Display) -> String {
    format!("/workflows/{id}")
}
