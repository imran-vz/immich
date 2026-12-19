use std::collections::HashSet;
use std::future::Future;
use std::hash::Hash;

use http::StatusCode;
use immich_core::{ApiError, ApiResult};
use immich_db::repos::access as repo;
use immich_openapi::{AlbumUserRole, Permission, PersonUserRole};
use sqlx::PgPool;
use uuid::Uuid;

use crate::auth::{Auth, AuthSharedLink};
use crate::ctx::Ctx;

pub use crate::auth::is_granted;
pub use immich_db::repos::access::IdSet;
pub use immich_db::repos::access::person::PersonId;

#[cfg(test)]
mod tests;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AccessCheck {
    ActivityOwner,
    ActivityAlbumOwner,
    ActivityCreate,
    AlbumOwner,
    AlbumShared(AlbumUserRole),
    AlbumSharedLink,
    AssetAlbum,
    AssetOwner { elevated: bool },
    AssetPartner,
    AssetSharedLink,
    AssetFileOwner { elevated: bool },
    AuthDeviceOwner,
    DuplicateOwner,
    MemoryOwner,
    NotificationOwner,
    ClusterGroupInvite,
    ClusterGroupOwner,
    ClusterGroupRequestOwner,
    ClusterGroupRequestGroup,
    PasskeyOwner,
    PersonFaceOwner,
    PartnerUpdate,
    SessionOwner,
    StackOwner,
    TagOwner,
    TimelinePartner,
    WorkflowOwner,
}

pub trait AccessRepository: Sync {
    fn check(
        &self,
        check: AccessCheck,
        subject: Uuid,
        ids: &IdSet,
    ) -> impl Future<Output = Result<IdSet, sqlx::Error>> + Send;

    fn check_person(
        &self,
        user_id: Uuid,
        ids: &HashSet<PersonId>,
        roles: &[PersonUserRole],
    ) -> impl Future<Output = Result<HashSet<PersonId>, sqlx::Error>> + Send;
}

#[derive(Debug, Clone, Copy)]
pub struct PgAccess<'a>(pub &'a PgPool);

fn album_role(role: AlbumUserRole) -> repo::album::AlbumRole {
    match role {
        AlbumUserRole::Owner => repo::album::AlbumRole::Owner,
        AlbumUserRole::Editor => repo::album::AlbumRole::Editor,
        AlbumUserRole::Viewer => repo::album::AlbumRole::Viewer,
    }
}

impl AccessRepository for PgAccess<'_> {
    async fn check(
        &self,
        check: AccessCheck,
        subject: Uuid,
        ids: &IdSet,
    ) -> Result<IdSet, sqlx::Error> {
        let db = self.0;
        match check {
            AccessCheck::ActivityOwner => {
                repo::activity::check_owner_access(db, subject, ids).await
            }
            AccessCheck::ActivityAlbumOwner => {
                repo::activity::check_album_owner_access(db, subject, ids).await
            }
            AccessCheck::ActivityCreate => {
                repo::activity::check_create_access(db, subject, ids).await
            }
            AccessCheck::AlbumOwner => repo::album::check_owner_access(db, subject, ids).await,
            AccessCheck::AlbumShared(role) => {
                repo::album::check_shared_album_access(db, subject, ids, album_role(role)).await
            }
            AccessCheck::AlbumSharedLink => {
                repo::album::check_shared_link_access(db, subject, ids).await
            }
            AccessCheck::AssetAlbum => repo::asset::check_album_access(db, subject, ids).await,
            AccessCheck::AssetOwner { elevated } => {
                repo::asset::check_owner_access(db, subject, ids, elevated).await
            }
            AccessCheck::AssetPartner => repo::asset::check_partner_access(db, subject, ids).await,
            AccessCheck::AssetSharedLink => {
                repo::asset::check_shared_link_access(db, subject, ids).await
            }
            AccessCheck::AssetFileOwner { elevated } => {
                repo::asset_file::check_owner_access(db, subject, ids, elevated).await
            }
            AccessCheck::AuthDeviceOwner => {
                repo::auth_device::check_owner_access(db, subject, ids).await
            }
            AccessCheck::DuplicateOwner => {
                repo::duplicate::check_owner_access(db, subject, ids).await
            }
            AccessCheck::MemoryOwner => repo::memory::check_owner_access(db, subject, ids).await,
            AccessCheck::NotificationOwner => {
                repo::notification::check_owner_access(db, subject, ids).await
            }
            AccessCheck::ClusterGroupInvite => {
                repo::cluster_group::check_invite_access(db, subject, ids).await
            }
            AccessCheck::ClusterGroupOwner => {
                repo::cluster_group::check_owner_access(db, subject, ids).await
            }
            AccessCheck::ClusterGroupRequestOwner => {
                repo::cluster_group_request::check_owner_access(db, subject, ids).await
            }
            AccessCheck::ClusterGroupRequestGroup => {
                repo::cluster_group_request::check_group_access(db, subject, ids).await
            }
            AccessCheck::PasskeyOwner => repo::passkey::check_owner_access(db, subject, ids).await,
            AccessCheck::PersonFaceOwner => {
                repo::person::check_face_owner_access(db, subject, ids).await
            }
            AccessCheck::PartnerUpdate => {
                repo::partner::check_update_access(db, subject, ids).await
            }
            AccessCheck::SessionOwner => repo::session::check_owner_access(db, subject, ids).await,
            AccessCheck::StackOwner => repo::stack::check_owner_access(db, subject, ids).await,
            AccessCheck::TagOwner => repo::tag::check_owner_access(db, subject, ids).await,
            AccessCheck::TimelinePartner => {
                repo::timeline::check_partner_access(db, subject, ids).await
            }
            AccessCheck::WorkflowOwner => {
                repo::workflow::check_owner_access(db, subject, ids).await
            }
        }
    }

    async fn check_person(
        &self,
        user_id: Uuid,
        ids: &HashSet<PersonId>,
        roles: &[PersonUserRole],
    ) -> Result<HashSet<PersonId>, sqlx::Error> {
        let roles: Vec<&str> = roles.iter().map(|role| role.as_str()).collect();
        repo::person::check_access(self.0, user_id, ids, &roles).await
    }
}

pub fn are_sets_equal<T: Eq + Hash>(a: &HashSet<T>, b: &HashSet<T>) -> bool {
    a.len() == b.len() && a.is_superset(b)
}

fn no_access(permission: Permission) -> ApiError {
    ApiError::bad_request(format!("Not found or no {permission} access"))
}

pub fn require_upload_access(auth: Option<&Auth>) -> ApiResult<&Auth> {
    match auth {
        Some(auth)
            if auth
                .shared_link
                .as_ref()
                .is_none_or(|link| link.allow_upload) =>
        {
            Ok(auth)
        }
        _ => Err(ApiError::status(StatusCode::UNAUTHORIZED)),
    }
}

pub fn require_quota(auth: &Auth, size: i64) -> ApiResult<()> {
    if let Some(quota) = auth.user.quota_size_in_bytes
        && quota < auth.user.quota_usage_in_bytes + size
    {
        return Err(ApiError::bad_request("Quota has been exceeded!"));
    }
    Ok(())
}

pub fn require_elevated_permission(auth: &Auth) -> ApiResult<()> {
    if auth.has_elevated_permission() {
        Ok(())
    } else {
        Err(ApiError::unauthorized("Elevated permission is required"))
    }
}

pub async fn check_access(
    ctx: &Ctx,
    auth: &Auth,
    permission: Permission,
    ids: &[Uuid],
) -> ApiResult<IdSet> {
    let ids: IdSet = ids.iter().copied().collect();
    check_access_with(&PgAccess(&ctx.db.api), auth, permission, &ids).await
}

pub async fn require_access(
    ctx: &Ctx,
    auth: &Auth,
    permission: Permission,
    ids: &[Uuid],
) -> ApiResult<()> {
    let ids: IdSet = ids.iter().copied().collect();
    require_access_with(&PgAccess(&ctx.db.api), auth, permission, &ids).await
}

pub async fn require_access_with(
    access: &impl AccessRepository,
    auth: &Auth,
    permission: Permission,
    ids: &IdSet,
) -> ApiResult<()> {
    let allowed = check_access_with(access, auth, permission, ids).await?;
    if are_sets_equal(ids, &allowed) {
        Ok(())
    } else {
        Err(no_access(permission))
    }
}

pub async fn check_access_with(
    access: &impl AccessRepository,
    auth: &Auth,
    permission: Permission,
    ids: &IdSet,
) -> ApiResult<IdSet> {
    if ids.is_empty() {
        return Ok(IdSet::new());
    }
    let allowed = match &auth.shared_link {
        Some(shared_link) => check_shared_link_access(access, shared_link, permission, ids).await?,
        None => check_other_access(access, auth, permission, ids).await?,
    };
    Ok(allowed)
}

pub const PERSON_READ_ROLES: &[PersonUserRole] = &[
    PersonUserRole::Read,
    PersonUserRole::Write,
    PersonUserRole::Admin,
];
pub const PERSON_WRITE_ROLES: &[PersonUserRole] = &[PersonUserRole::Write, PersonUserRole::Admin];
pub const PERSON_ADMIN_ROLES: &[PersonUserRole] = &[PersonUserRole::Admin];

pub async fn check_person_access(
    ctx: &Ctx,
    auth: &Auth,
    permission: Permission,
    ids: &[PersonId],
) -> ApiResult<HashSet<PersonId>> {
    let ids: HashSet<PersonId> = ids.iter().copied().collect();
    check_person_access_with(&PgAccess(&ctx.db.api), auth, permission, &ids).await
}

pub async fn require_person_access(
    ctx: &Ctx,
    auth: &Auth,
    permission: Permission,
    ids: &[PersonId],
) -> ApiResult<()> {
    let ids: HashSet<PersonId> = ids.iter().copied().collect();
    require_person_access_with(&PgAccess(&ctx.db.api), auth, permission, &ids).await
}

pub async fn require_person_access_with(
    access: &impl AccessRepository,
    auth: &Auth,
    permission: Permission,
    ids: &HashSet<PersonId>,
) -> ApiResult<()> {
    let allowed = check_person_access_with(access, auth, permission, ids).await?;
    if are_sets_equal(ids, &allowed) {
        Ok(())
    } else {
        Err(no_access(permission))
    }
}

pub async fn check_person_access_with(
    access: &impl AccessRepository,
    auth: &Auth,
    permission: Permission,
    ids: &HashSet<PersonId>,
) -> ApiResult<HashSet<PersonId>> {
    if ids.is_empty() {
        return Ok(HashSet::new());
    }
    let roles = match permission {
        Permission::PersonRead => PERSON_READ_ROLES,
        Permission::PersonUpdate => PERSON_WRITE_ROLES,
        Permission::PersonDelete | Permission::PersonMerge => PERSON_ADMIN_ROLES,
        _ => return Ok(HashSet::new()),
    };
    Ok(access.check_person(auth.user.id, ids, roles).await?)
}

pub async fn require_live_photo_access(
    ctx: &Ctx,
    auth: &Auth,
    live_photo_video_id: Uuid,
) -> ApiResult<()> {
    require_live_photo_access_with(&PgAccess(&ctx.db.api), auth, live_photo_video_id).await
}

pub async fn require_live_photo_access_with(
    access: &impl AccessRepository,
    auth: &Auth,
    live_photo_video_id: Uuid,
) -> ApiResult<()> {
    let ids: IdSet = [live_photo_video_id].into_iter().collect();
    let Some(shared_link) = &auth.shared_link else {
        return require_access_with(access, auth, Permission::AssetUpdate, &ids).await;
    };
    let (linked, owned) = tokio::try_join!(
        access.check(AccessCheck::AssetSharedLink, shared_link.id, &ids),
        access.check(
            AccessCheck::AssetOwner { elevated: false },
            auth.user.id,
            &ids
        ),
    )?;
    if linked.contains(&live_photo_video_id) && owned.contains(&live_photo_video_id) {
        Ok(())
    } else {
        Err(ApiError::bad_request(format!(
            "Not found or no {} permission",
            Permission::AssetUpdate
        )))
    }
}

async fn check_shared_link_access(
    access: &impl AccessRepository,
    shared_link: &AuthSharedLink,
    permission: Permission,
    ids: &IdSet,
) -> Result<IdSet, sqlx::Error> {
    let link_id = shared_link.id;
    match permission {
        Permission::AssetRead | Permission::AssetView => {
            access
                .check(AccessCheck::AssetSharedLink, link_id, ids)
                .await
        }
        Permission::AssetDownload if shared_link.allow_download => {
            access
                .check(AccessCheck::AssetSharedLink, link_id, ids)
                .await
        }
        Permission::AssetUpload if shared_link.allow_upload => Ok(ids.clone()),
        Permission::AlbumRead => {
            access
                .check(AccessCheck::AlbumSharedLink, link_id, ids)
                .await
        }
        Permission::AlbumDownload if shared_link.allow_download => {
            access
                .check(AccessCheck::AlbumSharedLink, link_id, ids)
                .await
        }
        Permission::AlbumAssetCreate if shared_link.allow_upload => {
            access
                .check(AccessCheck::AlbumSharedLink, link_id, ids)
                .await
        }
        _ => Ok(IdSet::new()),
    }
}

fn self_only(auth: &Auth, ids: &IdSet) -> IdSet {
    if ids.contains(&auth.user.id) {
        [auth.user.id].into_iter().collect()
    } else {
        IdSet::new()
    }
}

fn difference(ids: &IdSet, granted: &IdSet) -> IdSet {
    ids.difference(granted).copied().collect()
}

async fn cascade(
    access: &impl AccessRepository,
    user_id: Uuid,
    ids: &IdSet,
    checks: &[AccessCheck],
) -> Result<IdSet, sqlx::Error> {
    let mut allowed = IdSet::new();
    for check in checks {
        let remaining = difference(ids, &allowed);
        let granted = access.check(*check, user_id, &remaining).await?;
        allowed.extend(granted);
    }
    Ok(allowed)
}

async fn check_other_access(
    access: &impl AccessRepository,
    auth: &Auth,
    permission: Permission,
    ids: &IdSet,
) -> Result<IdSet, sqlx::Error> {
    let user_id = auth.user.id;
    let elevated = auth.has_elevated_permission();
    let single = |check: AccessCheck| access.check(check, user_id, ids);
    match permission {
        Permission::ActivityCreate => single(AccessCheck::ActivityCreate).await,
        Permission::ActivityDelete => {
            cascade(
                access,
                user_id,
                ids,
                &[AccessCheck::ActivityOwner, AccessCheck::ActivityAlbumOwner],
            )
            .await
        }
        Permission::AssetRead | Permission::AssetView | Permission::AssetDownload => {
            cascade(
                access,
                user_id,
                ids,
                &[
                    AccessCheck::AssetOwner { elevated },
                    AccessCheck::AssetAlbum,
                    AccessCheck::AssetPartner,
                ],
            )
            .await
        }
        Permission::AssetShare => {
            cascade(
                access,
                user_id,
                ids,
                &[
                    AccessCheck::AssetOwner { elevated: false },
                    AccessCheck::AssetAlbum,
                    AccessCheck::AssetPartner,
                ],
            )
            .await
        }
        Permission::AssetFileDownload | Permission::AssetFileRead | Permission::AssetFileDelete => {
            single(AccessCheck::AssetFileOwner { elevated }).await
        }
        Permission::AssetUpdate
        | Permission::AssetDelete
        | Permission::AssetCopy
        | Permission::AssetEditGet
        | Permission::AssetEditCreate
        | Permission::AssetEditDelete => single(AccessCheck::AssetOwner { elevated }).await,
        Permission::AlbumRead | Permission::AlbumDownload => {
            cascade(
                access,
                user_id,
                ids,
                &[
                    AccessCheck::AlbumOwner,
                    AccessCheck::AlbumShared(AlbumUserRole::Viewer),
                ],
            )
            .await
        }
        Permission::AlbumAssetCreate
        | Permission::AlbumUpdate
        | Permission::AlbumShare
        | Permission::AlbumAssetDelete => {
            cascade(
                access,
                user_id,
                ids,
                &[
                    AccessCheck::AlbumOwner,
                    AccessCheck::AlbumShared(AlbumUserRole::Editor),
                ],
            )
            .await
        }
        Permission::AlbumDelete => single(AccessCheck::AlbumOwner).await,
        Permission::AssetUpload | Permission::ArchiveRead | Permission::TimelineDownload => {
            Ok(self_only(auth, ids))
        }
        Permission::DuplicateRead | Permission::DuplicateDelete => {
            single(AccessCheck::DuplicateOwner).await
        }
        Permission::AuthDeviceDelete => single(AccessCheck::AuthDeviceOwner).await,
        Permission::FaceDelete | Permission::PersonCreate | Permission::PersonReassign => {
            single(AccessCheck::PersonFaceOwner).await
        }
        Permission::NotificationRead
        | Permission::NotificationUpdate
        | Permission::NotificationDelete => single(AccessCheck::NotificationOwner).await,
        Permission::TagAsset
        | Permission::TagRead
        | Permission::TagUpdate
        | Permission::TagDelete => single(AccessCheck::TagOwner).await,
        Permission::TimelineRead => {
            let mut allowed = self_only(auth, ids);
            let remaining = difference(ids, &allowed);
            allowed.extend(
                access
                    .check(AccessCheck::TimelinePartner, user_id, &remaining)
                    .await?,
            );
            Ok(allowed)
        }
        Permission::MemoryRead | Permission::MemoryUpdate | Permission::MemoryDelete => {
            single(AccessCheck::MemoryOwner).await
        }
        Permission::ClusterGroupAdmin
        | Permission::ClusterGroupLeave
        | Permission::ClusterGroupRequestCreate => single(AccessCheck::ClusterGroupOwner).await,
        Permission::ClusterGroupRead => {
            cascade(
                access,
                user_id,
                ids,
                &[
                    AccessCheck::ClusterGroupOwner,
                    AccessCheck::ClusterGroupInvite,
                ],
            )
            .await
        }
        Permission::ClusterGroupRequestDelete => {
            let mut allowed = single(AccessCheck::ClusterGroupRequestOwner).await?;
            allowed.extend(single(AccessCheck::ClusterGroupRequestGroup).await?);
            Ok(allowed)
        }
        Permission::ClusterGroupRequestRead => single(AccessCheck::ClusterGroupRequestOwner).await,
        Permission::PartnerUpdate => single(AccessCheck::PartnerUpdate).await,
        Permission::PasskeyRead | Permission::PasskeyUpdate | Permission::PasskeyDelete => {
            single(AccessCheck::PasskeyOwner).await
        }
        Permission::SessionRead
        | Permission::SessionUpdate
        | Permission::SessionDelete
        | Permission::SessionLock => single(AccessCheck::SessionOwner).await,
        Permission::StackRead | Permission::StackUpdate | Permission::StackDelete => {
            single(AccessCheck::StackOwner).await
        }
        Permission::WorkflowRead
        | Permission::WorkflowUpdate
        | Permission::WorkflowDelete
        | Permission::WorkflowLogs => single(AccessCheck::WorkflowOwner).await,
        _ => Ok(IdSet::new()),
    }
}
