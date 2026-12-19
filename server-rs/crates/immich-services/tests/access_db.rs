use std::collections::HashSet;

use immich_core::env::Env;
use immich_db::Db;
use immich_openapi::Permission;
use immich_services::access::{self, IdSet, PersonId};
use immich_services::{Auth, AuthApiKey, AuthSession, AuthSharedLink, AuthUser, Ctx};
use sqlx::{AssertSqlSafe, Connection, PgConnection};
use uuid::Uuid;

const TEST_DB_URL: &str = "IMMICH_RS_TEST_DB_URL";
const DEFAULT_ADMIN_URL: &str = "postgres://postgres:postgres@127.0.0.1:5440/postgres";

struct TestDb {
    admin_url: String,
    name: String,
    ctx: Ctx,
}

impl TestDb {
    async fn create(suffix: &str) -> Option<Self> {
        let admin_url = std::env::var(TEST_DB_URL).unwrap_or_else(|_| DEFAULT_ADMIN_URL.to_owned());
        let Ok(mut admin) = PgConnection::connect(&admin_url).await else {
            eprintln!("skipping: cannot connect to {admin_url}");
            return None;
        };
        let name = format!("immich_a4_test_{suffix}");
        let statements = [
            format!("DROP DATABASE IF EXISTS \"{name}\" WITH (FORCE)"),
            format!("CREATE DATABASE \"{name}\""),
        ];
        for statement in statements {
            let result = sqlx::raw_sql(AssertSqlSafe(statement.clone()))
                .execute(&mut admin)
                .await;
            assert!(result.is_ok(), "{statement}: {result:?}");
        }
        let _ = admin.close().await;

        let mut url = match url::Url::parse(&admin_url) {
            Ok(url) => url,
            Err(error) => panic!("{admin_url}: {error}"),
        };
        url.set_path(&format!("/{name}"));
        let env = match Env::from_vars([
            ("DB_URL", url.as_str()),
            ("IMMICH_RS_API_DB_POOL", "4"),
            ("IMMICH_RS_JOBS_DB_POOL", "1"),
        ]) {
            Ok(env) => env,
            Err(error) => panic!("env: {error}"),
        };
        let db = match Db::connect(&env).await {
            Ok(db) => db,
            Err(error) => panic!("connect: {error}"),
        };
        if let Err(error) = immich_db::ledger::apply_baseline(&db.api).await {
            panic!("baseline: {error}");
        }
        Some(Self {
            admin_url,
            name,
            ctx: Ctx::from_db(db, env),
        })
    }

    async fn exec(&self, sql: &str) {
        let result = sqlx::raw_sql(AssertSqlSafe(sql.to_owned()))
            .execute(&self.ctx.db.api)
            .await;
        assert!(result.is_ok(), "{sql}: {result:?}");
    }

    async fn drop_database(self) {
        self.ctx.db.close().await;
        if let Ok(mut admin) = PgConnection::connect(&self.admin_url).await {
            let _ = sqlx::raw_sql(AssertSqlSafe(format!(
                "DROP DATABASE IF EXISTS \"{}\" WITH (FORCE)",
                self.name
            )))
            .execute(&mut admin)
            .await;
            let _ = admin.close().await;
        }
    }
}

fn id() -> Uuid {
    Uuid::new_v4()
}

struct World {
    cg1: Uuid,
    cg2: Uuid,
    owner: Uuid,
    viewer: Uuid,
    editor: Uuid,
    partner: Uuid,
    stranger: Uuid,
    deleted: Uuid,
    timeline: Uuid,
    archive: Uuid,
    hidden: Uuid,
    locked: Uuid,
    trashed: Uuid,
    live_still: Uuid,
    live_video: Uuid,
    deleted_owner_asset: Uuid,
    album: Uuid,
    deleted_album: Uuid,
    no_activity_album: Uuid,
    album_link: Uuid,
    upload_link: Uuid,
    individual_link: Uuid,
    deleted_album_link: Uuid,
    viewer_activity: Uuid,
    owner_activity: Uuid,
    deleted_album_activity: Uuid,
    owner_session: Uuid,
    viewer_session: Uuid,
    memory: Uuid,
    deleted_memory: Uuid,
    notification: Uuid,
    stack: Uuid,
    tag: Uuid,
    workflow: Uuid,
    passkey: Uuid,
    dup_live: Uuid,
    dup_trashed: Uuid,
    file_timeline: Uuid,
    file_locked: Uuid,
    face_timeline: Uuid,
    face_trashed: Uuid,
    pg_owner: Uuid,
    pg_editor: Uuid,
    request: Uuid,
}

impl World {
    fn new() -> Self {
        Self {
            cg1: id(),
            cg2: id(),
            owner: id(),
            viewer: id(),
            editor: id(),
            partner: id(),
            stranger: id(),
            deleted: id(),
            timeline: id(),
            archive: id(),
            hidden: id(),
            locked: id(),
            trashed: id(),
            live_still: id(),
            live_video: id(),
            deleted_owner_asset: id(),
            album: id(),
            deleted_album: id(),
            no_activity_album: id(),
            album_link: id(),
            upload_link: id(),
            individual_link: id(),
            deleted_album_link: id(),
            viewer_activity: id(),
            owner_activity: id(),
            deleted_album_activity: id(),
            owner_session: id(),
            viewer_session: id(),
            memory: id(),
            deleted_memory: id(),
            notification: id(),
            stack: id(),
            tag: id(),
            workflow: id(),
            passkey: id(),
            dup_live: id(),
            dup_trashed: id(),
            file_timeline: id(),
            file_locked: id(),
            face_timeline: id(),
            face_trashed: id(),
            pg_owner: id(),
            pg_editor: id(),
            request: id(),
        }
    }

    fn asset_sql(&self, asset: Uuid, owner: Uuid, extra: &str, values: &str) -> String {
        format!(
            r#"insert into asset (id, "ownerId", type, "originalPath", "fileCreatedAt", "fileModifiedAt", checksum, "originalFileName", "localDateTime", "checksumAlgorithm"{extra})
values ('{asset}', '{owner}', 'IMAGE', '/{asset}.jpg', now(), now(), uuid_send('{asset}'), '{asset}.jpg', now(), 'sha1'{values});"#
        )
    }

    fn sql(&self) -> String {
        let w = self;
        let mut sql = format!(
            r#"
insert into cluster_group (id) values ('{cg1}'), ('{cg2}');
insert into "user" (id, email, "clusterGroupId", "deletedAt") values
  ('{owner}', 'owner@test', '{cg1}', null),
  ('{viewer}', 'viewer@test', '{cg1}', null),
  ('{editor}', 'editor@test', '{cg1}', null),
  ('{partner}', 'partner@test', '{cg1}', null),
  ('{stranger}', 'stranger@test', '{cg2}', null),
  ('{deleted}', 'deleted@test', '{cg1}', now());
"#,
            cg1 = w.cg1,
            cg2 = w.cg2,
            owner = w.owner,
            viewer = w.viewer,
            editor = w.editor,
            partner = w.partner,
            stranger = w.stranger,
            deleted = w.deleted,
        );
        sql.push_str(&w.asset_sql(w.live_video, w.owner, ", visibility", ", 'hidden'"));
        sql.push_str(&w.asset_sql(w.timeline, w.owner, "", ""));
        sql.push_str(&w.asset_sql(w.archive, w.owner, ", visibility", ", 'archive'"));
        sql.push_str(&w.asset_sql(w.hidden, w.owner, ", visibility", ", 'hidden'"));
        sql.push_str(&w.asset_sql(w.locked, w.owner, ", visibility", ", 'locked'"));
        sql.push_str(&w.asset_sql(w.trashed, w.owner, r#", "deletedAt""#, ", now()"));
        sql.push_str(&w.asset_sql(
            w.live_still,
            w.owner,
            r#", "livePhotoVideoId""#,
            &format!(", '{}'", w.live_video),
        ));
        sql.push_str(&w.asset_sql(w.deleted_owner_asset, w.deleted, "", ""));
        sql.push_str(&format!(
            r#"
update asset set "duplicateId" = '{dup_live}' where id = '{timeline}';
update asset set "duplicateId" = '{dup_trashed}' where id = '{trashed}';
insert into album (id, "deletedAt", "isActivityEnabled") values
  ('{album}', null, true),
  ('{deleted_album}', now(), true),
  ('{no_activity_album}', null, false);
insert into album_user ("albumId", "userId", role) values
  ('{album}', '{owner}', 'owner'),
  ('{album}', '{viewer}', 'viewer'),
  ('{album}', '{editor}', 'editor'),
  ('{album}', '{deleted}', 'editor'),
  ('{deleted_album}', '{owner}', 'owner'),
  ('{deleted_album}', '{viewer}', 'viewer'),
  ('{no_activity_album}', '{owner}', 'owner'),
  ('{no_activity_album}', '{viewer}', 'viewer');
insert into album_asset ("albumId", "assetId") values
  ('{album}', '{timeline}'),
  ('{album}', '{archive}'),
  ('{album}', '{trashed}'),
  ('{album}', '{live_still}'),
  ('{deleted_album}', '{hidden}');
insert into partner ("sharedById", "sharedWithId") values
  ('{owner}', '{partner}'),
  ('{deleted}', '{partner}');
insert into shared_link (id, "userId", key, type, "albumId", "allowUpload", "allowDownload") values
  ('{album_link}', '{owner}', uuid_send('{album_link}'), 'ALBUM', '{album}', false, false),
  ('{upload_link}', '{owner}', uuid_send('{upload_link}'), 'ALBUM', '{album}', true, true),
  ('{individual_link}', '{owner}', uuid_send('{individual_link}'), 'INDIVIDUAL', null, false, true),
  ('{deleted_album_link}', '{owner}', uuid_send('{deleted_album_link}'), 'ALBUM', '{deleted_album}', false, true);
insert into shared_link_asset ("sharedLinkId", "assetId") values
  ('{individual_link}', '{hidden}'),
  ('{individual_link}', '{trashed}');
insert into activity (id, "albumId", "userId", "isLiked") values
  ('{viewer_activity}', '{album}', '{viewer}', true),
  ('{owner_activity}', '{album}', '{owner}', true),
  ('{deleted_album_activity}', '{deleted_album}', '{viewer}', true);
insert into session (id, token, "userId") values
  ('{owner_session}', uuid_send('{owner_session}'), '{owner}'),
  ('{viewer_session}', uuid_send('{viewer_session}'), '{viewer}');
insert into memory (id, "ownerId", type, data, "memoryAt", "deletedAt") values
  ('{memory}', '{owner}', 'on_this_day', '{{}}', now(), null),
  ('{deleted_memory}', '{owner}', 'on_this_day', '{{}}', now(), now());
insert into notification (id, "userId", title) values ('{notification}', '{owner}', 'hello');
insert into stack (id, "primaryAssetId", "ownerId") values ('{stack}', '{timeline}', '{owner}');
insert into tag (id, "userId", value) values ('{tag}', '{owner}', 'tag');
insert into workflow (id, "ownerId", trigger) values ('{workflow}', '{owner}', 'AssetCreate');
insert into passkey (id, "credentialId", "publicKey", transports, "deviceType", "userId") values
  ('{passkey}', 'credential', '\x00', '{{}}', 'singleDevice', '{owner}');
insert into asset_file (id, "assetId", type, path) values
  ('{file_timeline}', '{timeline}', 'thumbnail', '/thumb'),
  ('{file_locked}', '{locked}', 'thumbnail', '/thumb-locked');
insert into asset_face (id, "assetId") values
  ('{face_timeline}', '{timeline}'),
  ('{face_trashed}', '{trashed}');
insert into person_group (id, "clusterGroupId") values ('{pg_owner}', '{cg1}'), ('{pg_editor}', '{cg1}');
insert into person ("ownerId", "personGroupId") values ('{owner}', '{pg_owner}'), ('{editor}', '{pg_editor}');
insert into person_user ("personGroupId", "sharedById", "sharedWithId", role) values
  ('{pg_owner}', '{owner}', '{viewer}', 'read'),
  ('{pg_owner}', '{owner}', '{editor}', 'admin');
insert into cluster_group_request (id, "clusterGroupId", "userId") values ('{request}', '{cg1}', '{stranger}');
"#,
            dup_live = w.dup_live,
            dup_trashed = w.dup_trashed,
            timeline = w.timeline,
            trashed = w.trashed,
            archive = w.archive,
            hidden = w.hidden,
            locked = w.locked,
            live_still = w.live_still,
            album = w.album,
            deleted_album = w.deleted_album,
            no_activity_album = w.no_activity_album,
            owner = w.owner,
            viewer = w.viewer,
            editor = w.editor,
            deleted = w.deleted,
            partner = w.partner,
            stranger = w.stranger,
            album_link = w.album_link,
            upload_link = w.upload_link,
            individual_link = w.individual_link,
            deleted_album_link = w.deleted_album_link,
            viewer_activity = w.viewer_activity,
            owner_activity = w.owner_activity,
            deleted_album_activity = w.deleted_album_activity,
            owner_session = w.owner_session,
            viewer_session = w.viewer_session,
            memory = w.memory,
            deleted_memory = w.deleted_memory,
            notification = w.notification,
            stack = w.stack,
            tag = w.tag,
            workflow = w.workflow,
            passkey = w.passkey,
            file_timeline = w.file_timeline,
            file_locked = w.file_locked,
            face_timeline = w.face_timeline,
            face_trashed = w.face_trashed,
            pg_owner = w.pg_owner,
            pg_editor = w.pg_editor,
            cg1 = w.cg1,
            request = w.request,
        ));
        sql
    }

    fn owner_assets(&self) -> Vec<Uuid> {
        vec![
            self.timeline,
            self.archive,
            self.hidden,
            self.locked,
            self.trashed,
            self.live_still,
            self.live_video,
        ]
    }
}

fn auth_user(id: Uuid) -> AuthUser {
    AuthUser {
        id,
        is_admin: false,
        name: String::new(),
        email: String::new(),
        quota_usage_in_bytes: 0,
        quota_size_in_bytes: None,
    }
}

fn session(id: Uuid, elevated: bool) -> Auth {
    Auth {
        user: auth_user(id),
        api_key: None,
        shared_link: None,
        session: Some(AuthSession {
            id: Uuid::new_v4(),
            has_elevated_permission: elevated,
            explicit: true,
        }),
    }
}

fn api_key(id: Uuid) -> Auth {
    Auth {
        user: auth_user(id),
        api_key: Some(AuthApiKey {
            id: Uuid::new_v4(),
            permissions: vec![Permission::All],
        }),
        shared_link: None,
        session: None,
    }
}

fn link(owner: Uuid, link_id: Uuid, album_id: Option<Uuid>, upload: bool, download: bool) -> Auth {
    Auth {
        user: auth_user(owner),
        api_key: None,
        session: None,
        shared_link: Some(AuthSharedLink {
            id: link_id,
            expires_at: None,
            user_id: owner,
            album_id,
            show_exif: true,
            allow_upload: upload,
            allow_download: download,
            password: None,
        }),
    }
}

fn set(ids: &[Uuid]) -> IdSet {
    ids.iter().copied().collect()
}

async fn check(ctx: &Ctx, auth: &Auth, permission: Permission, ids: &[Uuid]) -> IdSet {
    match access::check_access(ctx, auth, permission, ids).await {
        Ok(allowed) => allowed,
        Err(error) => panic!("{permission}: {error}"),
    }
}

macro_rules! assert_access {
    ($ctx:expr, $auth:expr, $permission:expr, $ids:expr, $expected:expr) => {{
        let allowed = check($ctx, $auth, $permission, $ids).await;
        assert_eq!(
            allowed,
            set($expected),
            "{} for {:?}",
            $permission,
            $auth.user.id
        );
    }};
}

async fn setup(suffix: &str) -> Option<(TestDb, World)> {
    let db = TestDb::create(suffix).await?;
    let world = World::new();
    db.exec(&world.sql()).await;
    Some((db, world))
}

#[tokio::test]
async fn asset_access_families() {
    let Some((db, w)) = setup("assets").await else {
        return;
    };
    let ctx = &db.ctx;
    let all = w.owner_assets();
    let unlocked: Vec<Uuid> = all.iter().copied().filter(|id| *id != w.locked).collect();

    for permission in [
        Permission::AssetRead,
        Permission::AssetView,
        Permission::AssetDownload,
    ] {
        assert_access!(ctx, &session(w.owner, false), permission, &all, &unlocked);
        assert_access!(ctx, &session(w.owner, true), permission, &all, &all);
        assert_access!(ctx, &api_key(w.owner), permission, &all, &unlocked);
        assert_access!(
            ctx,
            &session(w.viewer, false),
            permission,
            &all,
            &[w.timeline, w.archive, w.live_still, w.live_video]
        );
        assert_access!(
            ctx,
            &session(w.partner, false),
            permission,
            &all,
            &[w.timeline, w.hidden, w.live_still, w.live_video]
        );
        assert_access!(ctx, &session(w.stranger, false), permission, &all, &[]);
        assert_access!(ctx, &session(w.deleted, false), permission, &all, &[]);
        assert_access!(
            ctx,
            &session(w.partner, false),
            permission,
            &[w.deleted_owner_asset],
            &[]
        );
    }

    assert_access!(
        ctx,
        &session(w.owner, true),
        Permission::AssetShare,
        &all,
        &unlocked
    );
    assert_access!(
        ctx,
        &session(w.viewer, false),
        Permission::AssetShare,
        &[w.live_video],
        &[w.live_video]
    );

    for permission in [
        Permission::AssetUpdate,
        Permission::AssetDelete,
        Permission::AssetCopy,
        Permission::AssetEditGet,
        Permission::AssetEditCreate,
        Permission::AssetEditDelete,
    ] {
        assert_access!(ctx, &session(w.owner, false), permission, &all, &unlocked);
        assert_access!(ctx, &session(w.owner, true), permission, &all, &all);
        assert_access!(ctx, &session(w.viewer, false), permission, &all, &[]);
        assert_access!(ctx, &session(w.partner, false), permission, &all, &[]);
    }

    for permission in [
        Permission::AssetFileRead,
        Permission::AssetFileDelete,
        Permission::AssetFileDownload,
    ] {
        let files = [w.file_timeline, w.file_locked];
        assert_access!(
            ctx,
            &session(w.owner, false),
            permission,
            &files,
            &[w.file_timeline]
        );
        assert_access!(ctx, &session(w.owner, true), permission, &files, &files);
        assert_access!(ctx, &session(w.viewer, true), permission, &files, &[]);
    }

    for permission in [Permission::DuplicateRead, Permission::DuplicateDelete] {
        let dups = [w.dup_live, w.dup_trashed];
        assert_access!(
            ctx,
            &session(w.owner, false),
            permission,
            &dups,
            &[w.dup_live]
        );
        assert_access!(ctx, &session(w.viewer, false), permission, &dups, &[]);
    }

    for permission in [
        Permission::FaceDelete,
        Permission::PersonCreate,
        Permission::PersonReassign,
    ] {
        let faces = [w.face_timeline, w.face_trashed];
        assert_access!(
            ctx,
            &session(w.owner, false),
            permission,
            &faces,
            &[w.face_timeline]
        );
        assert_access!(ctx, &session(w.viewer, false), permission, &faces, &[]);
    }

    for permission in [
        Permission::AssetUpload,
        Permission::ArchiveRead,
        Permission::TimelineDownload,
    ] {
        assert_access!(
            ctx,
            &session(w.owner, false),
            permission,
            &[w.owner, w.viewer],
            &[w.owner]
        );
    }

    assert_access!(
        ctx,
        &session(w.partner, false),
        Permission::TimelineRead,
        &[w.partner, w.owner, w.deleted, w.stranger],
        &[w.partner, w.owner, w.deleted]
    );
    assert_access!(
        ctx,
        &session(w.owner, false),
        Permission::TimelineRead,
        &[w.owner, w.partner],
        &[w.owner]
    );
    assert_access!(
        ctx,
        &session(w.partner, false),
        Permission::PartnerUpdate,
        &[w.owner, w.stranger],
        &[w.owner]
    );
    assert_access!(
        ctx,
        &session(w.owner, false),
        Permission::PartnerUpdate,
        &[w.partner],
        &[]
    );

    assert!(
        access::require_access(
            ctx,
            &session(w.owner, false),
            Permission::AssetRead,
            &unlocked
        )
        .await
        .is_ok()
    );
    let denied =
        access::require_access(ctx, &session(w.owner, false), Permission::AssetRead, &all).await;
    match denied {
        Err(error) => assert_eq!(
            error.to_string(),
            "400 Bad Request: Not found or no asset.read access"
        ),
        Ok(()) => panic!("locked asset should be denied"),
    }

    db.drop_database().await;
}

#[tokio::test]
async fn album_and_activity_access() {
    let Some((db, w)) = setup("albums").await else {
        return;
    };
    let ctx = &db.ctx;
    let albums = [w.album, w.deleted_album, w.no_activity_album];

    for permission in [Permission::AlbumRead, Permission::AlbumDownload] {
        assert_access!(
            ctx,
            &session(w.owner, false),
            permission,
            &albums,
            &[w.album, w.no_activity_album]
        );
        assert_access!(
            ctx,
            &session(w.viewer, false),
            permission,
            &albums,
            &[w.album, w.no_activity_album]
        );
        assert_access!(
            ctx,
            &session(w.editor, false),
            permission,
            &albums,
            &[w.album]
        );
        assert_access!(ctx, &session(w.deleted, false), permission, &albums, &[]);
        assert_access!(ctx, &session(w.stranger, false), permission, &albums, &[]);
    }

    for permission in [
        Permission::AlbumUpdate,
        Permission::AlbumShare,
        Permission::AlbumAssetCreate,
        Permission::AlbumAssetDelete,
    ] {
        assert_access!(
            ctx,
            &session(w.owner, false),
            permission,
            &albums,
            &[w.album, w.no_activity_album]
        );
        assert_access!(ctx, &session(w.viewer, false), permission, &albums, &[]);
        assert_access!(
            ctx,
            &session(w.editor, false),
            permission,
            &albums,
            &[w.album]
        );
    }

    assert_access!(
        ctx,
        &session(w.owner, false),
        Permission::AlbumDelete,
        &albums,
        &[w.album, w.no_activity_album]
    );
    assert_access!(
        ctx,
        &session(w.editor, false),
        Permission::AlbumDelete,
        &albums,
        &[]
    );

    assert_access!(
        ctx,
        &session(w.viewer, false),
        Permission::ActivityCreate,
        &albums,
        &[w.album]
    );
    assert_access!(
        ctx,
        &session(w.owner, false),
        Permission::ActivityCreate,
        &albums,
        &[w.album]
    );
    assert_access!(
        ctx,
        &session(w.deleted, false),
        Permission::ActivityCreate,
        &albums,
        &[]
    );

    let activities = [
        w.viewer_activity,
        w.owner_activity,
        w.deleted_album_activity,
    ];
    assert_access!(
        ctx,
        &session(w.owner, false),
        Permission::ActivityDelete,
        &activities,
        &[w.viewer_activity, w.owner_activity]
    );
    assert_access!(
        ctx,
        &session(w.viewer, false),
        Permission::ActivityDelete,
        &activities,
        &[w.viewer_activity, w.deleted_album_activity]
    );
    assert_access!(
        ctx,
        &session(w.editor, false),
        Permission::ActivityDelete,
        &activities,
        &[]
    );

    let denied = access::require_access(
        ctx,
        &session(w.viewer, false),
        Permission::AlbumUpdate,
        &[w.album],
    )
    .await;
    match denied {
        Err(error) => assert_eq!(
            error.to_string(),
            "400 Bad Request: Not found or no album.update access"
        ),
        Ok(()) => panic!("viewer cannot update"),
    }

    db.drop_database().await;
}

#[tokio::test]
async fn shared_link_access() {
    let Some((db, w)) = setup("links").await else {
        return;
    };
    let ctx = &db.ctx;
    let all = w.owner_assets();
    let album_link = link(w.owner, w.album_link, Some(w.album), false, false);
    let upload_link = link(w.owner, w.upload_link, Some(w.album), true, true);
    let individual = link(w.owner, w.individual_link, None, false, true);
    let deleted_album_link = link(
        w.owner,
        w.deleted_album_link,
        Some(w.deleted_album),
        false,
        true,
    );
    let in_album = [w.timeline, w.archive, w.live_still, w.live_video];

    for permission in [Permission::AssetRead, Permission::AssetView] {
        assert_access!(ctx, &album_link, permission, &all, &in_album);
        assert_access!(ctx, &individual, permission, &all, &[w.hidden]);
        assert_access!(ctx, &deleted_album_link, permission, &all, &[]);
    }
    assert_access!(ctx, &album_link, Permission::AssetDownload, &all, &[]);
    assert_access!(
        ctx,
        &upload_link,
        Permission::AssetDownload,
        &all,
        &in_album
    );
    assert_access!(
        ctx,
        &individual,
        Permission::AssetDownload,
        &all,
        &[w.hidden]
    );

    assert_access!(ctx, &album_link, Permission::AssetUpload, &all, &[]);
    assert_access!(ctx, &upload_link, Permission::AssetUpload, &all, &all);

    let albums = [w.album, w.deleted_album];
    assert_access!(ctx, &album_link, Permission::AlbumRead, &albums, &[w.album]);
    assert_access!(ctx, &album_link, Permission::AlbumDownload, &albums, &[]);
    assert_access!(
        ctx,
        &upload_link,
        Permission::AlbumDownload,
        &albums,
        &[w.album]
    );
    assert_access!(ctx, &album_link, Permission::AlbumAssetCreate, &albums, &[]);
    assert_access!(
        ctx,
        &upload_link,
        Permission::AlbumAssetCreate,
        &albums,
        &[w.album]
    );
    assert_access!(ctx, &individual, Permission::AlbumRead, &albums, &[]);
    assert_access!(
        ctx,
        &deleted_album_link,
        Permission::AlbumRead,
        &albums,
        &[w.deleted_album]
    );

    for permission in [
        Permission::AssetUpdate,
        Permission::AssetShare,
        Permission::AlbumUpdate,
        Permission::TimelineRead,
        Permission::TagRead,
    ] {
        assert_access!(ctx, &upload_link, permission, &all, &[]);
    }

    assert!(
        access::require_live_photo_access(ctx, &upload_link, w.live_video)
            .await
            .is_ok()
    );
    assert!(
        access::require_live_photo_access(ctx, &session(w.owner, false), w.live_video)
            .await
            .is_ok()
    );
    let denied = access::require_live_photo_access(ctx, &individual, w.live_video).await;
    match denied {
        Err(error) => assert_eq!(
            error.to_string(),
            "400 Bad Request: Not found or no asset.update permission"
        ),
        Ok(()) => panic!("individual link does not contain the video"),
    }
    let denied =
        access::require_live_photo_access(ctx, &session(w.viewer, false), w.live_video).await;
    match denied {
        Err(error) => assert_eq!(
            error.to_string(),
            "400 Bad Request: Not found or no asset.update access"
        ),
        Ok(()) => panic!("viewer does not own the video"),
    }

    db.drop_database().await;
}

#[tokio::test]
async fn owner_scoped_resources() {
    let Some((db, w)) = setup("owned").await else {
        return;
    };
    let ctx = &db.ctx;
    let owner = session(w.owner, false);
    let viewer = session(w.viewer, false);

    let cases: Vec<(Vec<Permission>, Vec<Uuid>, Vec<Uuid>)> = vec![
        (
            vec![
                Permission::MemoryRead,
                Permission::MemoryUpdate,
                Permission::MemoryDelete,
            ],
            vec![w.memory, w.deleted_memory],
            vec![w.memory],
        ),
        (
            vec![
                Permission::NotificationRead,
                Permission::NotificationUpdate,
                Permission::NotificationDelete,
            ],
            vec![w.notification],
            vec![w.notification],
        ),
        (
            vec![
                Permission::SessionRead,
                Permission::SessionUpdate,
                Permission::SessionDelete,
                Permission::SessionLock,
                Permission::AuthDeviceDelete,
            ],
            vec![w.owner_session, w.viewer_session],
            vec![w.owner_session],
        ),
        (
            vec![
                Permission::StackRead,
                Permission::StackUpdate,
                Permission::StackDelete,
            ],
            vec![w.stack],
            vec![w.stack],
        ),
        (
            vec![
                Permission::TagAsset,
                Permission::TagRead,
                Permission::TagUpdate,
                Permission::TagDelete,
            ],
            vec![w.tag],
            vec![w.tag],
        ),
        (
            vec![
                Permission::WorkflowRead,
                Permission::WorkflowUpdate,
                Permission::WorkflowDelete,
                Permission::WorkflowLogs,
            ],
            vec![w.workflow],
            vec![w.workflow],
        ),
        (
            vec![
                Permission::PasskeyRead,
                Permission::PasskeyUpdate,
                Permission::PasskeyDelete,
            ],
            vec![w.passkey],
            vec![w.passkey],
        ),
    ];
    for (permissions, ids, expected) in &cases {
        for permission in permissions {
            assert_access!(ctx, &owner, *permission, ids, expected);
            let viewer_expected: Vec<Uuid> = if *permission == Permission::SessionRead
                || *permission == Permission::SessionUpdate
                || *permission == Permission::SessionDelete
                || *permission == Permission::SessionLock
                || *permission == Permission::AuthDeviceDelete
            {
                vec![w.viewer_session]
            } else {
                vec![]
            };
            assert_access!(ctx, &viewer, *permission, ids, &viewer_expected);
        }
    }

    let stranger = session(w.stranger, false);
    let groups = [w.cg1, w.cg2];
    assert_access!(ctx, &owner, Permission::ClusterGroupRead, &groups, &[w.cg1]);
    assert_access!(
        ctx,
        &stranger,
        Permission::ClusterGroupRead,
        &groups,
        &[w.cg1, w.cg2]
    );
    for permission in [
        Permission::ClusterGroupAdmin,
        Permission::ClusterGroupLeave,
        Permission::ClusterGroupRequestCreate,
    ] {
        assert_access!(ctx, &owner, permission, &groups, &[w.cg1]);
        assert_access!(ctx, &stranger, permission, &groups, &[w.cg2]);
    }
    let requests = [w.request];
    assert_access!(
        ctx,
        &stranger,
        Permission::ClusterGroupRequestRead,
        &requests,
        &requests
    );
    assert_access!(
        ctx,
        &owner,
        Permission::ClusterGroupRequestRead,
        &requests,
        &[]
    );
    assert_access!(
        ctx,
        &stranger,
        Permission::ClusterGroupRequestDelete,
        &requests,
        &requests
    );
    assert_access!(
        ctx,
        &owner,
        Permission::ClusterGroupRequestDelete,
        &requests,
        &requests
    );
    assert_access!(
        ctx,
        &session(w.deleted, false),
        Permission::ClusterGroupRequestDelete,
        &requests,
        &requests
    );

    let owner_person = PersonId {
        owner_id: w.owner,
        person_group_id: w.pg_owner,
    };
    let editor_person = PersonId {
        owner_id: w.editor,
        person_group_id: w.pg_editor,
    };
    let viewer_copy = PersonId {
        owner_id: w.viewer,
        person_group_id: w.pg_owner,
    };
    let bogus = PersonId {
        owner_id: w.stranger,
        person_group_id: w.pg_editor,
    };
    let people = [owner_person, editor_person, viewer_copy, bogus];
    let person_cases: Vec<(Uuid, Permission, Vec<PersonId>)> = vec![
        (w.owner, Permission::PersonRead, vec![owner_person]),
        (w.owner, Permission::PersonDelete, vec![owner_person]),
        (
            w.viewer,
            Permission::PersonRead,
            vec![owner_person, viewer_copy],
        ),
        (w.viewer, Permission::PersonUpdate, vec![viewer_copy]),
        (w.viewer, Permission::PersonMerge, vec![viewer_copy]),
        (
            w.editor,
            Permission::PersonRead,
            vec![owner_person, editor_person],
        ),
        (
            w.editor,
            Permission::PersonUpdate,
            vec![owner_person, editor_person],
        ),
        (
            w.editor,
            Permission::PersonDelete,
            vec![owner_person, editor_person],
        ),
        (
            w.editor,
            Permission::PersonMerge,
            vec![owner_person, editor_person],
        ),
        (w.editor, Permission::PersonCreate, vec![]),
        (w.stranger, Permission::PersonRead, vec![]),
    ];
    for (user, permission, expected) in person_cases {
        let allowed = match access::check_person_access(
            ctx,
            &session(user, false),
            permission,
            &people,
        )
        .await
        {
            Ok(allowed) => allowed,
            Err(error) => panic!("{permission}: {error}"),
        };
        let expected: HashSet<PersonId> = expected.into_iter().collect();
        assert_eq!(allowed, expected, "{permission} for {user}");
    }
    let denied = access::require_person_access(
        ctx,
        &session(w.viewer, false),
        Permission::PersonUpdate,
        &[owner_person],
    )
    .await;
    match denied {
        Err(error) => assert_eq!(
            error.to_string(),
            "400 Bad Request: Not found or no person.update access"
        ),
        Ok(()) => panic!("viewer cannot update shared person"),
    }

    db.drop_database().await;
}
