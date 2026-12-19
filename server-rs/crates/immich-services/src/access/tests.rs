use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, PoisonError};

use http::StatusCode;
use immich_core::ApiError;
use immich_openapi::{AlbumUserRole, Permission, PersonUserRole};
use uuid::Uuid;

use super::*;
use crate::auth::{AuthApiKey, AuthSession, AuthSharedLink, AuthUser};

#[derive(Debug, Clone, PartialEq, Eq)]
struct Call {
    check: AccessCheck,
    subject: Uuid,
    ids: IdSet,
}

#[derive(Default)]
struct Mock {
    grants: HashMap<AccessCheck, IdSet>,
    person_grants: HashSet<PersonId>,
    calls: Mutex<Vec<Call>>,
    person_calls: Mutex<Vec<Vec<PersonUserRole>>>,
}

impl Mock {
    fn grant(mut self, check: AccessCheck, ids: impl IntoIterator<Item = Uuid>) -> Self {
        self.grants.entry(check).or_default().extend(ids);
        self
    }

    fn calls(&self) -> Vec<Call> {
        self.calls
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn person_calls(&self) -> Vec<Vec<PersonUserRole>> {
        self.person_calls
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl AccessRepository for Mock {
    async fn check(
        &self,
        check: AccessCheck,
        subject: Uuid,
        ids: &IdSet,
    ) -> Result<IdSet, sqlx::Error> {
        self.calls
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(Call {
                check,
                subject,
                ids: ids.clone(),
            });
        let granted = self.grants.get(&check).cloned().unwrap_or_default();
        Ok(ids.intersection(&granted).copied().collect())
    }

    async fn check_person(
        &self,
        _user_id: Uuid,
        ids: &HashSet<PersonId>,
        roles: &[PersonUserRole],
    ) -> Result<HashSet<PersonId>, sqlx::Error> {
        self.person_calls
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(roles.to_vec());
        Ok(ids.intersection(&self.person_grants).copied().collect())
    }
}

fn user(id: Uuid) -> AuthUser {
    AuthUser {
        id,
        is_admin: false,
        name: "user".into(),
        email: "user@immich.cloud".into(),
        quota_usage_in_bytes: 0,
        quota_size_in_bytes: None,
    }
}

fn session_auth(id: Uuid, elevated: bool) -> Auth {
    Auth {
        user: user(id),
        api_key: None,
        shared_link: None,
        session: Some(AuthSession {
            id: Uuid::new_v4(),
            has_elevated_permission: elevated,
            explicit: false,
        }),
    }
}

fn api_key_auth(id: Uuid) -> Auth {
    Auth {
        user: user(id),
        api_key: Some(AuthApiKey {
            id: Uuid::new_v4(),
            permissions: vec![Permission::All],
        }),
        shared_link: None,
        session: None,
    }
}

fn link_auth(id: Uuid, link_id: Uuid, allow_upload: bool, allow_download: bool) -> Auth {
    Auth {
        user: user(id),
        api_key: None,
        session: None,
        shared_link: Some(AuthSharedLink {
            id: link_id,
            expires_at: None,
            user_id: id,
            album_id: None,
            show_exif: true,
            allow_upload,
            allow_download,
            password: None,
        }),
    }
}

#[derive(Debug, Clone, Copy)]
enum Expect {
    Cascade(&'static [AccessCheck]),
    Union(&'static [AccessCheck]),
    OnlySelf,
    SelfThenPartner,
    Everything,
}

const OWNER: AccessCheck = AccessCheck::AssetOwner { elevated: false };
const OWNER_ELEVATED: AccessCheck = AccessCheck::AssetOwner { elevated: true };
const FILE_OWNER: AccessCheck = AccessCheck::AssetFileOwner { elevated: false };
const FILE_OWNER_ELEVATED: AccessCheck = AccessCheck::AssetFileOwner { elevated: true };
const ASSET_READ: &[AccessCheck] = &[OWNER, AccessCheck::AssetAlbum, AccessCheck::AssetPartner];
const ASSET_READ_ELEVATED: &[AccessCheck] = &[
    OWNER_ELEVATED,
    AccessCheck::AssetAlbum,
    AccessCheck::AssetPartner,
];
const ALBUM_VIEWER: &[AccessCheck] = &[
    AccessCheck::AlbumOwner,
    AccessCheck::AlbumShared(AlbumUserRole::Viewer),
];
const ALBUM_EDITOR: &[AccessCheck] = &[
    AccessCheck::AlbumOwner,
    AccessCheck::AlbumShared(AlbumUserRole::Editor),
];

fn user_table(elevated: bool) -> Vec<(Permission, Expect)> {
    use Expect::*;
    use Permission as P;
    let asset_read = if elevated {
        ASSET_READ_ELEVATED
    } else {
        ASSET_READ
    };
    let owner: &'static [AccessCheck] = if elevated {
        &[OWNER_ELEVATED]
    } else {
        &[OWNER]
    };
    let file_owner: &'static [AccessCheck] = if elevated {
        &[FILE_OWNER_ELEVATED]
    } else {
        &[FILE_OWNER]
    };
    vec![
        (P::ActivityCreate, Cascade(&[AccessCheck::ActivityCreate])),
        (
            P::ActivityDelete,
            Cascade(&[AccessCheck::ActivityOwner, AccessCheck::ActivityAlbumOwner]),
        ),
        (P::AssetRead, Cascade(asset_read)),
        (P::AssetView, Cascade(asset_read)),
        (P::AssetDownload, Cascade(asset_read)),
        (P::AssetShare, Cascade(ASSET_READ)),
        (P::AssetFileDownload, Cascade(file_owner)),
        (P::AssetFileRead, Cascade(file_owner)),
        (P::AssetFileDelete, Cascade(file_owner)),
        (P::AssetUpdate, Cascade(owner)),
        (P::AssetDelete, Cascade(owner)),
        (P::AssetCopy, Cascade(owner)),
        (P::AssetEditGet, Cascade(owner)),
        (P::AssetEditCreate, Cascade(owner)),
        (P::AssetEditDelete, Cascade(owner)),
        (P::AlbumRead, Cascade(ALBUM_VIEWER)),
        (P::AlbumDownload, Cascade(ALBUM_VIEWER)),
        (P::AlbumAssetCreate, Cascade(ALBUM_EDITOR)),
        (P::AlbumUpdate, Cascade(ALBUM_EDITOR)),
        (P::AlbumShare, Cascade(ALBUM_EDITOR)),
        (P::AlbumAssetDelete, Cascade(ALBUM_EDITOR)),
        (P::AlbumDelete, Cascade(&[AccessCheck::AlbumOwner])),
        (P::AssetUpload, OnlySelf),
        (P::ArchiveRead, OnlySelf),
        (P::TimelineDownload, OnlySelf),
        (P::TimelineRead, SelfThenPartner),
        (P::DuplicateRead, Cascade(&[AccessCheck::DuplicateOwner])),
        (P::DuplicateDelete, Cascade(&[AccessCheck::DuplicateOwner])),
        (
            P::AuthDeviceDelete,
            Cascade(&[AccessCheck::AuthDeviceOwner]),
        ),
        (P::FaceDelete, Cascade(&[AccessCheck::PersonFaceOwner])),
        (P::PersonCreate, Cascade(&[AccessCheck::PersonFaceOwner])),
        (P::PersonReassign, Cascade(&[AccessCheck::PersonFaceOwner])),
        (
            P::NotificationRead,
            Cascade(&[AccessCheck::NotificationOwner]),
        ),
        (
            P::NotificationUpdate,
            Cascade(&[AccessCheck::NotificationOwner]),
        ),
        (
            P::NotificationDelete,
            Cascade(&[AccessCheck::NotificationOwner]),
        ),
        (P::TagAsset, Cascade(&[AccessCheck::TagOwner])),
        (P::TagRead, Cascade(&[AccessCheck::TagOwner])),
        (P::TagUpdate, Cascade(&[AccessCheck::TagOwner])),
        (P::TagDelete, Cascade(&[AccessCheck::TagOwner])),
        (P::MemoryRead, Cascade(&[AccessCheck::MemoryOwner])),
        (P::MemoryUpdate, Cascade(&[AccessCheck::MemoryOwner])),
        (P::MemoryDelete, Cascade(&[AccessCheck::MemoryOwner])),
        (
            P::ClusterGroupAdmin,
            Cascade(&[AccessCheck::ClusterGroupOwner]),
        ),
        (
            P::ClusterGroupLeave,
            Cascade(&[AccessCheck::ClusterGroupOwner]),
        ),
        (
            P::ClusterGroupRequestCreate,
            Cascade(&[AccessCheck::ClusterGroupOwner]),
        ),
        (
            P::ClusterGroupRead,
            Cascade(&[
                AccessCheck::ClusterGroupOwner,
                AccessCheck::ClusterGroupInvite,
            ]),
        ),
        (
            P::ClusterGroupRequestDelete,
            Union(&[
                AccessCheck::ClusterGroupRequestOwner,
                AccessCheck::ClusterGroupRequestGroup,
            ]),
        ),
        (
            P::ClusterGroupRequestRead,
            Cascade(&[AccessCheck::ClusterGroupRequestOwner]),
        ),
        (P::PartnerUpdate, Cascade(&[AccessCheck::PartnerUpdate])),
        (P::PasskeyRead, Cascade(&[AccessCheck::PasskeyOwner])),
        (P::PasskeyUpdate, Cascade(&[AccessCheck::PasskeyOwner])),
        (P::PasskeyDelete, Cascade(&[AccessCheck::PasskeyOwner])),
        (P::SessionRead, Cascade(&[AccessCheck::SessionOwner])),
        (P::SessionUpdate, Cascade(&[AccessCheck::SessionOwner])),
        (P::SessionDelete, Cascade(&[AccessCheck::SessionOwner])),
        (P::SessionLock, Cascade(&[AccessCheck::SessionOwner])),
        (P::StackRead, Cascade(&[AccessCheck::StackOwner])),
        (P::StackUpdate, Cascade(&[AccessCheck::StackOwner])),
        (P::StackDelete, Cascade(&[AccessCheck::StackOwner])),
        (P::WorkflowRead, Cascade(&[AccessCheck::WorkflowOwner])),
        (P::WorkflowUpdate, Cascade(&[AccessCheck::WorkflowOwner])),
        (P::WorkflowDelete, Cascade(&[AccessCheck::WorkflowOwner])),
        (P::WorkflowLogs, Cascade(&[AccessCheck::WorkflowOwner])),
    ]
}

fn link_table(allow_upload: bool, allow_download: bool) -> Vec<(Permission, Expect)> {
    use Expect::*;
    use Permission as P;
    let mut table = vec![
        (P::AssetRead, Cascade(&[AccessCheck::AssetSharedLink])),
        (P::AssetView, Cascade(&[AccessCheck::AssetSharedLink])),
        (P::AlbumRead, Cascade(&[AccessCheck::AlbumSharedLink])),
    ];
    if allow_download {
        table.push((P::AssetDownload, Cascade(&[AccessCheck::AssetSharedLink])));
        table.push((P::AlbumDownload, Cascade(&[AccessCheck::AlbumSharedLink])));
    }
    if allow_upload {
        table.push((P::AssetUpload, Everything));
        table.push((
            P::AlbumAssetCreate,
            Cascade(&[AccessCheck::AlbumSharedLink]),
        ));
    }
    table
}

struct Scenario {
    user_id: Uuid,
    subject: Uuid,
    others: Vec<Uuid>,
}

impl Scenario {
    fn ids(&self) -> IdSet {
        let mut ids: IdSet = self.others.iter().copied().collect();
        ids.insert(self.user_id);
        ids
    }

    fn mock(&self, expect: Expect) -> Mock {
        let mut mock = Mock::default();
        match expect {
            Expect::Cascade(checks) | Expect::Union(checks) => {
                for (index, check) in checks.iter().enumerate() {
                    mock = mock.grant(*check, [self.others[index]]);
                }
            }
            Expect::SelfThenPartner => {
                mock = mock.grant(AccessCheck::TimelinePartner, [self.others[0]]);
            }
            Expect::OnlySelf | Expect::Everything => {}
        }
        mock
    }

    fn expected(&self, expect: Expect) -> (IdSet, Vec<Call>) {
        let ids = self.ids();
        match expect {
            Expect::Cascade(checks) => {
                let mut allowed = IdSet::new();
                let mut calls = Vec::new();
                for (index, check) in checks.iter().enumerate() {
                    calls.push(Call {
                        check: *check,
                        subject: self.subject,
                        ids: ids.difference(&allowed).copied().collect(),
                    });
                    allowed.insert(self.others[index]);
                }
                (allowed, calls)
            }
            Expect::Union(checks) => {
                let allowed = self.others[..checks.len()].iter().copied().collect();
                let calls = checks
                    .iter()
                    .map(|check| Call {
                        check: *check,
                        subject: self.subject,
                        ids: ids.clone(),
                    })
                    .collect();
                (allowed, calls)
            }
            Expect::OnlySelf => ([self.user_id].into_iter().collect(), Vec::new()),
            Expect::SelfThenPartner => {
                let remaining = ids
                    .iter()
                    .copied()
                    .filter(|id| *id != self.user_id)
                    .collect();
                (
                    [self.user_id, self.others[0]].into_iter().collect(),
                    vec![Call {
                        check: AccessCheck::TimelinePartner,
                        subject: self.subject,
                        ids: remaining,
                    }],
                )
            }
            Expect::Everything => (ids, Vec::new()),
        }
    }
}

async fn run_table(auth: &Auth, subject: Uuid, table: &[(Permission, Expect)]) {
    let scenario = Scenario {
        user_id: auth.user.id,
        subject,
        others: (0..4).map(|_| Uuid::new_v4()).collect(),
    };
    let ids = scenario.ids();
    for (permission, expect) in table {
        let mock = scenario.mock(*expect);
        let allowed = match check_access_with(&mock, auth, *permission, &ids).await {
            Ok(allowed) => allowed,
            Err(error) => panic!("{permission}: {error}"),
        };
        let (expected, calls) = scenario.expected(*expect);
        assert_eq!(allowed, expected, "{permission}: allowed ids");
        assert_eq!(mock.calls(), calls, "{permission}: repository calls");
    }
    let handled: HashSet<Permission> = table.iter().map(|(permission, _)| *permission).collect();
    for permission in Permission::ALL {
        if handled.contains(permission) {
            continue;
        }
        let mock = Mock::default();
        let allowed = match check_access_with(&mock, auth, *permission, &ids).await {
            Ok(allowed) => allowed,
            Err(error) => panic!("{permission}: {error}"),
        };
        assert!(
            allowed.is_empty(),
            "{permission}: default arm grants nothing"
        );
        assert!(
            mock.calls().is_empty(),
            "{permission}: default arm queries nothing"
        );
    }
}

#[tokio::test]
async fn session_auth_covers_every_arm() {
    let auth = session_auth(Uuid::new_v4(), false);
    run_table(&auth, auth.user.id, &user_table(false)).await;
}

#[tokio::test]
async fn elevated_session_skips_locked_filter() {
    let auth = session_auth(Uuid::new_v4(), true);
    run_table(&auth, auth.user.id, &user_table(true)).await;
}

#[tokio::test]
async fn api_key_auth_is_never_elevated() {
    let auth = api_key_auth(Uuid::new_v4());
    run_table(&auth, auth.user.id, &user_table(false)).await;
}

#[tokio::test]
async fn shared_link_with_upload_and_download() {
    let link_id = Uuid::new_v4();
    let auth = link_auth(Uuid::new_v4(), link_id, true, true);
    run_table(&auth, link_id, &link_table(true, true)).await;
}

#[tokio::test]
async fn shared_link_without_upload_or_download() {
    let link_id = Uuid::new_v4();
    let auth = link_auth(Uuid::new_v4(), link_id, false, false);
    run_table(&auth, link_id, &link_table(false, false)).await;
}

#[tokio::test]
async fn shared_link_upload_only() {
    let link_id = Uuid::new_v4();
    let auth = link_auth(Uuid::new_v4(), link_id, true, false);
    run_table(&auth, link_id, &link_table(true, false)).await;
}

#[tokio::test]
async fn empty_ids_short_circuit() {
    let auth = session_auth(Uuid::new_v4(), false);
    let mock = Mock::default();
    for permission in Permission::ALL {
        let allowed = check_access_with(&mock, &auth, *permission, &IdSet::new()).await;
        assert!(matches!(allowed, Ok(set) if set.is_empty()));
        assert!(
            require_access_with(&mock, &auth, *permission, &IdSet::new())
                .await
                .is_ok()
        );
    }
    assert!(mock.calls().is_empty());
}

fn bad_request_message(error: ApiError) -> (StatusCode, String) {
    match error {
        ApiError::Http { status, message } => (status, message.into_owned()),
        other => panic!("unexpected error {other:?}"),
    }
}

#[tokio::test]
async fn require_access_error_text() {
    let auth = session_auth(Uuid::new_v4(), false);
    let owned = Uuid::new_v4();
    let foreign = Uuid::new_v4();
    let mock = Mock::default().grant(OWNER, [owned]);
    let ids: IdSet = [owned].into_iter().collect();
    assert!(
        require_access_with(&mock, &auth, Permission::AssetUpdate, &ids)
            .await
            .is_ok()
    );
    let ids: IdSet = [owned, foreign].into_iter().collect();
    let error = require_access_with(&mock, &auth, Permission::AssetUpdate, &ids).await;
    let Err(error) = error else {
        panic!("expected an error");
    };
    assert_eq!(
        bad_request_message(error),
        (
            StatusCode::BAD_REQUEST,
            "Not found or no asset.update access".to_owned()
        )
    );
    let error = require_access_with(&mock, &auth, Permission::AlbumAssetCreate, &ids).await;
    let Err(error) = error else {
        panic!("expected an error");
    };
    assert_eq!(
        bad_request_message(error).1,
        "Not found or no albumAsset.create access"
    );
}

#[tokio::test]
async fn person_access_roles() {
    let auth = session_auth(Uuid::new_v4(), false);
    let granted = PersonId {
        owner_id: Uuid::new_v4(),
        person_group_id: Uuid::new_v4(),
    };
    let denied = PersonId {
        owner_id: Uuid::new_v4(),
        person_group_id: Uuid::new_v4(),
    };
    let ids: HashSet<PersonId> = [granted, denied].into_iter().collect();
    let cases: &[(Permission, Option<&[PersonUserRole]>)] = &[
        (Permission::PersonRead, Some(PERSON_READ_ROLES)),
        (Permission::PersonUpdate, Some(PERSON_WRITE_ROLES)),
        (Permission::PersonDelete, Some(PERSON_ADMIN_ROLES)),
        (Permission::PersonMerge, Some(PERSON_ADMIN_ROLES)),
        (Permission::PersonCreate, None),
        (Permission::PersonReassign, None),
        (Permission::AssetRead, None),
    ];
    for (permission, roles) in cases {
        let mock = Mock {
            person_grants: [granted].into_iter().collect(),
            ..Mock::default()
        };
        let allowed = check_person_access_with(&mock, &auth, *permission, &ids).await;
        let Ok(allowed) = allowed else {
            panic!("{permission}: query failed");
        };
        match roles {
            Some(roles) => {
                assert_eq!(allowed, [granted].into_iter().collect(), "{permission}");
                assert_eq!(mock.person_calls(), vec![roles.to_vec()], "{permission}");
            }
            None => {
                assert!(allowed.is_empty(), "{permission}");
                assert!(mock.person_calls().is_empty(), "{permission}");
            }
        }
        let required = require_person_access_with(&mock, &auth, *permission, &ids).await;
        let Err(error) = required else {
            panic!("{permission}: expected denial");
        };
        assert_eq!(
            bad_request_message(error).1,
            format!("Not found or no {permission} access")
        );
    }
    let mock = Mock::default();
    let empty = HashSet::new();
    assert!(
        require_person_access_with(&mock, &auth, Permission::PersonRead, &empty)
            .await
            .is_ok()
    );
    assert!(mock.person_calls().is_empty());
}

#[tokio::test]
async fn live_photo_access() {
    let user_id = Uuid::new_v4();
    let link_id = Uuid::new_v4();
    let video = Uuid::new_v4();

    let auth = session_auth(user_id, false);
    let mock = Mock::default().grant(OWNER, [video]);
    assert!(
        require_live_photo_access_with(&mock, &auth, video)
            .await
            .is_ok()
    );
    let mock = Mock::default();
    let Err(error) = require_live_photo_access_with(&mock, &auth, video).await else {
        panic!("expected denial");
    };
    assert_eq!(
        bad_request_message(error).1,
        "Not found or no asset.update access"
    );

    let auth = link_auth(user_id, link_id, true, true);
    let both = Mock::default()
        .grant(AccessCheck::AssetSharedLink, [video])
        .grant(OWNER, [video]);
    assert!(
        require_live_photo_access_with(&both, &auth, video)
            .await
            .is_ok()
    );
    let mut calls = both.calls();
    calls.sort_by_key(|call| call.subject);
    let mut expected = vec![
        Call {
            check: AccessCheck::AssetSharedLink,
            subject: link_id,
            ids: [video].into_iter().collect(),
        },
        Call {
            check: OWNER,
            subject: user_id,
            ids: [video].into_iter().collect(),
        },
    ];
    expected.sort_by_key(|call| call.subject);
    assert_eq!(calls, expected);

    for mock in [
        Mock::default().grant(AccessCheck::AssetSharedLink, [video]),
        Mock::default().grant(OWNER, [video]),
    ] {
        let Err(error) = require_live_photo_access_with(&mock, &auth, video).await else {
            panic!("expected denial");
        };
        assert_eq!(
            bad_request_message(error).1,
            "Not found or no asset.update permission"
        );
    }
}

#[test]
fn upload_access() {
    let id = Uuid::new_v4();
    assert!(matches!(
        require_upload_access(None),
        Err(ApiError::Http { status: StatusCode::UNAUTHORIZED, ref message }) if message == "Unauthorized"
    ));
    let auth = session_auth(id, false);
    assert!(require_upload_access(Some(&auth)).is_ok());
    let auth = link_auth(id, Uuid::new_v4(), true, false);
    assert!(require_upload_access(Some(&auth)).is_ok());
    let auth = link_auth(id, Uuid::new_v4(), false, true);
    assert!(matches!(
        require_upload_access(Some(&auth)),
        Err(ApiError::Http {
            status: StatusCode::UNAUTHORIZED,
            ..
        })
    ));
}

#[test]
fn quota() {
    let mut auth = session_auth(Uuid::new_v4(), false);
    assert!(require_quota(&auth, i64::MAX / 2).is_ok());
    auth.user.quota_size_in_bytes = Some(100);
    auth.user.quota_usage_in_bytes = 60;
    assert!(require_quota(&auth, 40).is_ok());
    let Err(error) = require_quota(&auth, 41) else {
        panic!("expected quota error");
    };
    assert_eq!(
        bad_request_message(error),
        (StatusCode::BAD_REQUEST, "Quota has been exceeded!".into())
    );
}

#[test]
fn elevated_permission() {
    assert!(require_elevated_permission(&session_auth(Uuid::new_v4(), true)).is_ok());
    for auth in [
        session_auth(Uuid::new_v4(), false),
        api_key_auth(Uuid::new_v4()),
        link_auth(Uuid::new_v4(), Uuid::new_v4(), true, true),
    ] {
        let Err(error) = require_elevated_permission(&auth) else {
            panic!("expected error");
        };
        assert_eq!(
            bad_request_message(error),
            (
                StatusCode::UNAUTHORIZED,
                "Elevated permission is required".into()
            )
        );
    }
}

#[test]
fn granted_and_set_equality() {
    assert!(is_granted(&[Permission::AssetRead], &[Permission::All]));
    assert!(is_granted(
        &[Permission::AssetRead],
        &[Permission::AssetRead, Permission::AlbumRead]
    ));
    assert!(!is_granted(
        &[Permission::AssetRead, Permission::AlbumRead],
        &[Permission::AssetRead]
    ));
    assert!(is_granted(&[], &[]));
    let a: HashSet<u8> = [1, 2].into_iter().collect();
    let b: HashSet<u8> = [2, 1].into_iter().collect();
    let c: HashSet<u8> = [1].into_iter().collect();
    assert!(are_sets_equal(&a, &b));
    assert!(!are_sets_equal(&a, &c));
    assert!(!are_sets_equal(&c, &a));
}
