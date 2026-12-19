use std::collections::HashSet;

use sqlx::PgExecutor;
use uuid::Uuid;

pub type IdSet = HashSet<Uuid>;

fn to_vec(ids: &IdSet) -> Vec<Uuid> {
    ids.iter().copied().collect()
}

async fn select_ids(
    db: impl PgExecutor<'_>,
    sql: &'static str,
    ids: &IdSet,
    subject: Uuid,
) -> Result<IdSet, sqlx::Error> {
    if ids.is_empty() {
        return Ok(IdSet::new());
    }
    let rows: Vec<Uuid> = sqlx::query_scalar(sql)
        .bind(to_vec(ids))
        .bind(subject)
        .fetch_all(db)
        .await?;
    Ok(rows.into_iter().collect())
}

#[derive(Debug, sqlx::FromRow)]
struct LivePhotoRow {
    id: Uuid,
    #[sqlx(rename = "livePhotoVideoId")]
    live_photo_video_id: Option<Uuid>,
}

fn allowed_with_live_photos(rows: Vec<LivePhotoRow>, ids: &IdSet) -> IdSet {
    let mut allowed = IdSet::new();
    for row in rows {
        if ids.contains(&row.id) {
            allowed.insert(row.id);
        }
        if let Some(live) = row.live_photo_video_id
            && ids.contains(&live)
        {
            allowed.insert(live);
        }
    }
    allowed
}

pub mod activity {
    use super::*;

    const CHECK_OWNER_ACCESS: &str = r#"
select
  "activity"."id"
from
  "activity"
where
  "activity"."id" = any($1::uuid[])
  and "activity"."userId" = $2
"#;

    const CHECK_ALBUM_OWNER_ACCESS: &str = r#"
select
  "activity"."id"
from
  "activity"
  inner join "album" on "activity"."albumId" = "album"."id"
  and "album"."deletedAt" is null
  inner join "album_user" on "album"."id" = "album_user"."albumId"
  and "album_user"."role" = 'owner'
  and "album_user"."userId" = $2::uuid
where
  "activity"."id" = any($1::uuid[])
"#;

    const CHECK_CREATE_ACCESS: &str = r#"
select
  "album"."id"
from
  "album"
  inner join "album_user" as "albumUsers" on "albumUsers"."albumId" = "album"."id"
  inner join "user" on "user"."id" = "albumUsers"."userId"
  and "user"."deletedAt" is null
where
  "album"."id" = any($1::uuid[])
  and "album"."isActivityEnabled" = true
  and "user"."id" = $2
  and "album"."deletedAt" is null
"#;

    pub async fn check_owner_access(
        db: impl PgExecutor<'_>,
        user_id: Uuid,
        activity_ids: &IdSet,
    ) -> Result<IdSet, sqlx::Error> {
        select_ids(db, CHECK_OWNER_ACCESS, activity_ids, user_id).await
    }

    pub async fn check_album_owner_access(
        db: impl PgExecutor<'_>,
        user_id: Uuid,
        activity_ids: &IdSet,
    ) -> Result<IdSet, sqlx::Error> {
        select_ids(db, CHECK_ALBUM_OWNER_ACCESS, activity_ids, user_id).await
    }

    pub async fn check_create_access(
        db: impl PgExecutor<'_>,
        user_id: Uuid,
        album_ids: &IdSet,
    ) -> Result<IdSet, sqlx::Error> {
        select_ids(db, CHECK_CREATE_ACCESS, album_ids, user_id).await
    }
}

pub mod album {
    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum AlbumRole {
        Owner,
        Editor,
        Viewer,
    }

    impl AlbumRole {
        pub fn accepted_roles(self) -> &'static [&'static str] {
            match self {
                AlbumRole::Editor => &["editor"],
                AlbumRole::Owner | AlbumRole::Viewer => &["editor", "viewer"],
            }
        }
    }

    const CHECK_OWNER_ACCESS: &str = r#"
select
  "album"."id"
from
  "album"
  inner join "album_user" on "album"."id" = "album_user"."albumId"
  and "album_user"."role" = 'owner'
  and "album_user"."userId" = $2
where
  "album"."id" = any($1::uuid[])
  and "album"."deletedAt" is null
"#;

    const CHECK_SHARED_ALBUM_ACCESS: &str = r#"
select
  "album"."id"
from
  "album"
  inner join "album_user" on "album_user"."albumId" = "album"."id"
  inner join "user" on "user"."id" = "album_user"."userId"
  and "user"."deletedAt" is null
where
  "album"."id" = any($1::uuid[])
  and "album"."deletedAt" is null
  and "user"."id" = $2
  and "album_user"."role" = any($3::text[]::album_user_role_enum[])
"#;

    const CHECK_SHARED_LINK_ACCESS: &str = r#"
select
  "shared_link"."albumId"
from
  "shared_link"
where
  "shared_link"."id" = $2
  and "shared_link"."albumId" = any($1::uuid[])
"#;

    pub async fn check_owner_access(
        db: impl PgExecutor<'_>,
        user_id: Uuid,
        album_ids: &IdSet,
    ) -> Result<IdSet, sqlx::Error> {
        select_ids(db, CHECK_OWNER_ACCESS, album_ids, user_id).await
    }

    pub async fn check_shared_album_access(
        db: impl PgExecutor<'_>,
        user_id: Uuid,
        album_ids: &IdSet,
        access: AlbumRole,
    ) -> Result<IdSet, sqlx::Error> {
        if album_ids.is_empty() {
            return Ok(IdSet::new());
        }
        let rows: Vec<Uuid> = sqlx::query_scalar(CHECK_SHARED_ALBUM_ACCESS)
            .bind(to_vec(album_ids))
            .bind(user_id)
            .bind(access.accepted_roles())
            .fetch_all(db)
            .await?;
        Ok(rows.into_iter().collect())
    }

    pub async fn check_shared_link_access(
        db: impl PgExecutor<'_>,
        shared_link_id: Uuid,
        album_ids: &IdSet,
    ) -> Result<IdSet, sqlx::Error> {
        if album_ids.is_empty() {
            return Ok(IdSet::new());
        }
        let rows: Vec<Option<Uuid>> = sqlx::query_scalar(CHECK_SHARED_LINK_ACCESS)
            .bind(to_vec(album_ids))
            .bind(shared_link_id)
            .fetch_all(db)
            .await?;
        Ok(rows.into_iter().flatten().collect())
    }
}

pub mod asset {
    use super::*;

    const CHECK_ALBUM_ACCESS: &str = r#"
with
  "target" as (
    select
      $1::uuid[] as "ids"
  )
select
  "asset"."id",
  "asset"."livePhotoVideoId"
from
  "album"
  inner join "album_asset" as "albumAssets" on "album"."id" = "albumAssets"."albumId"
  inner join "asset" on "asset"."id" = "albumAssets"."assetId"
  and "asset"."deletedAt" is null
  left join "album_user" as "albumUsers" on "albumUsers"."albumId" = "album"."id"
  left join "user" on "user"."id" = "albumUsers"."userId"
  and "user"."deletedAt" is null
  cross join "target"
where
  (
    "asset"."id" = any (target.ids)
    or "asset"."livePhotoVideoId" = any (target.ids)
  )
  and "user"."id" = $2
  and "album"."deletedAt" is null
"#;

    const CHECK_OWNER_ACCESS: &str = r#"
select
  "asset"."id"
from
  "asset"
where
  "asset"."id" = any($1::uuid[])
  and "asset"."ownerId" = $2
"#;

    const CHECK_OWNER_ACCESS_UNLOCKED: &str = r#"
select
  "asset"."id"
from
  "asset"
where
  "asset"."id" = any($1::uuid[])
  and "asset"."ownerId" = $2
  and "asset"."visibility" != 'locked'
"#;

    const CHECK_PARTNER_ACCESS: &str = r#"
select
  "asset"."id"
from
  "partner"
  inner join "user" as "sharedBy" on "sharedBy"."id" = "partner"."sharedById"
  and "sharedBy"."deletedAt" is null
  inner join "asset" on "asset"."ownerId" = "sharedBy"."id"
  and "asset"."deletedAt" is null
where
  "partner"."sharedWithId" = $2
  and (
    "asset"."visibility" = 'timeline'
    or "asset"."visibility" = 'hidden'
  )
  and "asset"."id" = any($1::uuid[])
"#;

    const CHECK_SHARED_LINK_ACCESS: &str = r#"
with
  "target" as (
    select
      $1::uuid[] as "ids"
  ),
  "link" as (
    select
      "shared_link"."id",
      "shared_link"."albumId"
    from
      "shared_link"
    where
      "shared_link"."id" = $2
  )
select
  "asset"."id",
  "asset"."livePhotoVideoId"
from
  "asset"
  cross join "target"
  inner join lateral (
    select
      1 as "match"
    from
      "link"
      inner join "shared_link_asset" on "shared_link_asset"."sharedLinkId" = "link"."id"
    where
      "shared_link_asset"."assetId" = "asset"."id"
    union all
    select
      1 as "match"
    from
      "link"
      inner join "album" on "album"."id" = "link"."albumId"
      and "album"."deletedAt" is null
      inner join "album_asset" on "album_asset"."albumId" = "album"."id"
    where
      "album_asset"."assetId" = "asset"."id"
    limit
      1
  ) as "membership" on true
where
  "asset"."deletedAt" is null
  and (
    "asset"."id" = any ("target"."ids")
    or "asset"."livePhotoVideoId" = any ("target"."ids")
  )
"#;

    async fn select_live_photo_rows(
        db: impl PgExecutor<'_>,
        sql: &'static str,
        ids: &IdSet,
        subject: Uuid,
    ) -> Result<IdSet, sqlx::Error> {
        if ids.is_empty() {
            return Ok(IdSet::new());
        }
        let rows: Vec<LivePhotoRow> = sqlx::query_as(sql)
            .bind(to_vec(ids))
            .bind(subject)
            .fetch_all(db)
            .await?;
        Ok(allowed_with_live_photos(rows, ids))
    }

    pub async fn check_album_access(
        db: impl PgExecutor<'_>,
        user_id: Uuid,
        asset_ids: &IdSet,
    ) -> Result<IdSet, sqlx::Error> {
        select_live_photo_rows(db, CHECK_ALBUM_ACCESS, asset_ids, user_id).await
    }

    pub async fn check_owner_access(
        db: impl PgExecutor<'_>,
        user_id: Uuid,
        asset_ids: &IdSet,
        has_elevated_permission: bool,
    ) -> Result<IdSet, sqlx::Error> {
        let sql = if has_elevated_permission {
            CHECK_OWNER_ACCESS
        } else {
            CHECK_OWNER_ACCESS_UNLOCKED
        };
        select_ids(db, sql, asset_ids, user_id).await
    }

    pub async fn check_partner_access(
        db: impl PgExecutor<'_>,
        user_id: Uuid,
        asset_ids: &IdSet,
    ) -> Result<IdSet, sqlx::Error> {
        select_ids(db, CHECK_PARTNER_ACCESS, asset_ids, user_id).await
    }

    pub async fn check_shared_link_access(
        db: impl PgExecutor<'_>,
        shared_link_id: Uuid,
        asset_ids: &IdSet,
    ) -> Result<IdSet, sqlx::Error> {
        select_live_photo_rows(db, CHECK_SHARED_LINK_ACCESS, asset_ids, shared_link_id).await
    }
}

pub mod asset_file {
    use super::*;

    const CHECK_OWNER_ACCESS: &str = r#"
select
  "asset_file"."id"
from
  "asset_file"
  inner join "asset" on "asset"."id" = "asset_file"."assetId"
where
  "asset"."ownerId" = $2
  and "asset_file"."id" = any($1::uuid[])
"#;

    const CHECK_OWNER_ACCESS_UNLOCKED: &str = r#"
select
  "asset_file"."id"
from
  "asset_file"
  inner join "asset" on "asset"."id" = "asset_file"."assetId"
where
  "asset"."visibility" != 'locked'
  and "asset"."ownerId" = $2
  and "asset_file"."id" = any($1::uuid[])
"#;

    pub async fn check_owner_access(
        db: impl PgExecutor<'_>,
        user_id: Uuid,
        file_ids: &IdSet,
        has_elevated_permission: bool,
    ) -> Result<IdSet, sqlx::Error> {
        let sql = if has_elevated_permission {
            CHECK_OWNER_ACCESS
        } else {
            CHECK_OWNER_ACCESS_UNLOCKED
        };
        select_ids(db, sql, file_ids, user_id).await
    }
}

pub mod auth_device {
    use super::*;

    const CHECK_OWNER_ACCESS: &str = r#"
select
  "session"."id"
from
  "session"
where
  "session"."userId" = $2
  and "session"."id" = any($1::uuid[])
"#;

    pub async fn check_owner_access(
        db: impl PgExecutor<'_>,
        user_id: Uuid,
        device_ids: &IdSet,
    ) -> Result<IdSet, sqlx::Error> {
        select_ids(db, CHECK_OWNER_ACCESS, device_ids, user_id).await
    }
}

pub mod duplicate {
    use super::*;

    const CHECK_OWNER_ACCESS: &str = r#"
select
  "asset"."duplicateId"
from
  "asset"
where
  "asset"."duplicateId" = any($1::uuid[])
  and "asset"."ownerId" = $2
  and "asset"."deletedAt" is null
"#;

    pub async fn check_owner_access(
        db: impl PgExecutor<'_>,
        user_id: Uuid,
        duplicate_ids: &IdSet,
    ) -> Result<IdSet, sqlx::Error> {
        select_ids(db, CHECK_OWNER_ACCESS, duplicate_ids, user_id).await
    }
}

pub mod notification {
    use super::*;

    const CHECK_OWNER_ACCESS: &str = r#"
select
  "notification"."id"
from
  "notification"
where
  "notification"."id" = any($1::uuid[])
  and "notification"."userId" = $2
"#;

    pub async fn check_owner_access(
        db: impl PgExecutor<'_>,
        user_id: Uuid,
        notification_ids: &IdSet,
    ) -> Result<IdSet, sqlx::Error> {
        select_ids(db, CHECK_OWNER_ACCESS, notification_ids, user_id).await
    }
}

pub mod session {
    use super::*;

    const CHECK_OWNER_ACCESS: &str = r#"
select
  "session"."id"
from
  "session"
where
  "session"."id" = any($1::uuid[])
  and "session"."userId" = $2
"#;

    pub async fn check_owner_access(
        db: impl PgExecutor<'_>,
        user_id: Uuid,
        session_ids: &IdSet,
    ) -> Result<IdSet, sqlx::Error> {
        select_ids(db, CHECK_OWNER_ACCESS, session_ids, user_id).await
    }
}

pub mod stack {
    use super::*;

    const CHECK_OWNER_ACCESS: &str = r#"
select
  "stack"."id"
from
  "stack"
where
  "stack"."id" = any($1::uuid[])
  and "stack"."ownerId" = $2
"#;

    pub async fn check_owner_access(
        db: impl PgExecutor<'_>,
        user_id: Uuid,
        stack_ids: &IdSet,
    ) -> Result<IdSet, sqlx::Error> {
        select_ids(db, CHECK_OWNER_ACCESS, stack_ids, user_id).await
    }
}

pub mod timeline {
    use super::*;

    const CHECK_PARTNER_ACCESS: &str = r#"
select
  "partner"."sharedById"
from
  "partner"
where
  "partner"."sharedById" = any($1::uuid[])
  and "partner"."sharedWithId" = $2
"#;

    pub async fn check_partner_access(
        db: impl PgExecutor<'_>,
        user_id: Uuid,
        partner_ids: &IdSet,
    ) -> Result<IdSet, sqlx::Error> {
        select_ids(db, CHECK_PARTNER_ACCESS, partner_ids, user_id).await
    }
}

pub mod memory {
    use super::*;

    const CHECK_OWNER_ACCESS: &str = r#"
select
  "memory"."id"
from
  "memory"
where
  "memory"."id" = any($1::uuid[])
  and "memory"."ownerId" = $2
  and "memory"."deletedAt" is null
"#;

    pub async fn check_owner_access(
        db: impl PgExecutor<'_>,
        user_id: Uuid,
        memory_ids: &IdSet,
    ) -> Result<IdSet, sqlx::Error> {
        select_ids(db, CHECK_OWNER_ACCESS, memory_ids, user_id).await
    }
}

pub mod cluster_group {
    use super::*;

    const CHECK_INVITE_ACCESS: &str = r#"
select
  "cluster_group_request"."clusterGroupId"
from
  "cluster_group_request"
where
  "cluster_group_request"."clusterGroupId" = any($1::uuid[])
  and "cluster_group_request"."userId" = $2
"#;

    const CHECK_OWNER_ACCESS: &str = r#"
select
  "user"."clusterGroupId"
from
  "user"
where
  "user"."clusterGroupId" = any($1::uuid[])
  and "user"."id" = $2
"#;

    pub async fn check_invite_access(
        db: impl PgExecutor<'_>,
        user_id: Uuid,
        cluster_group_ids: &IdSet,
    ) -> Result<IdSet, sqlx::Error> {
        select_ids(db, CHECK_INVITE_ACCESS, cluster_group_ids, user_id).await
    }

    pub async fn check_owner_access(
        db: impl PgExecutor<'_>,
        user_id: Uuid,
        cluster_group_ids: &IdSet,
    ) -> Result<IdSet, sqlx::Error> {
        select_ids(db, CHECK_OWNER_ACCESS, cluster_group_ids, user_id).await
    }
}

pub mod cluster_group_request {
    use super::*;

    const CHECK_OWNER_ACCESS: &str = r#"
select
  "cluster_group_request"."id"
from
  "cluster_group_request"
where
  "cluster_group_request"."id" = any($1::uuid[])
  and "cluster_group_request"."userId" = $2
"#;

    const CHECK_GROUP_ACCESS: &str = r#"
select
  "cluster_group_request"."id"
from
  "cluster_group_request"
where
  "cluster_group_request"."id" = any($1::uuid[])
  and "cluster_group_request"."clusterGroupId" = (
    select
      "user"."clusterGroupId"
    from
      "user"
    where
      "user"."id" = $2
  )
"#;

    pub async fn check_owner_access(
        db: impl PgExecutor<'_>,
        user_id: Uuid,
        cluster_group_request_ids: &IdSet,
    ) -> Result<IdSet, sqlx::Error> {
        select_ids(db, CHECK_OWNER_ACCESS, cluster_group_request_ids, user_id).await
    }

    pub async fn check_group_access(
        db: impl PgExecutor<'_>,
        user_id: Uuid,
        cluster_group_request_ids: &IdSet,
    ) -> Result<IdSet, sqlx::Error> {
        select_ids(db, CHECK_GROUP_ACCESS, cluster_group_request_ids, user_id).await
    }
}

pub mod passkey {
    use super::*;

    const CHECK_OWNER_ACCESS: &str = r#"
select
  "passkey"."id"
from
  "passkey"
where
  "passkey"."id" = any($1::uuid[])
  and "passkey"."userId" = $2
"#;

    pub async fn check_owner_access(
        db: impl PgExecutor<'_>,
        user_id: Uuid,
        passkey_ids: &IdSet,
    ) -> Result<IdSet, sqlx::Error> {
        select_ids(db, CHECK_OWNER_ACCESS, passkey_ids, user_id).await
    }
}

pub mod person {
    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, sqlx::FromRow)]
    pub struct PersonId {
        #[sqlx(rename = "ownerId")]
        pub owner_id: Uuid,
        #[sqlx(rename = "personGroupId")]
        pub person_group_id: Uuid,
    }

    const CHECK_ACCESS: &str = r#"
select
  "personGroupId",
  "ownerId"
from
  (
    select
      unnest($1::uuid[]) as "personGroupId",
      unnest($2::uuid[]) as "ownerId"
  ) as "people"
where
  (
    exists (
      select
        *
      from
        "person"
      where
        "people"."personGroupId" = "person"."personGroupId"
        and "people"."ownerId" = "person"."ownerId"
        and "person"."ownerId" = $3
    )
    or exists (
      select
        *
      from
        "person_user"
      where
        "person_user"."sharedWithId" = $3
        and "person_user"."role" = any($4::text[]::person_user_role_enum[])
        and "people"."personGroupId" = "person_user"."personGroupId"
        and "people"."ownerId" = "person_user"."sharedById"
    )
  )
"#;

    const CHECK_FACE_OWNER_ACCESS: &str = r#"
select
  "asset_face"."id"
from
  "asset_face"
  left join "asset" on "asset"."id" = "asset_face"."assetId"
  and "asset"."deletedAt" is null
where
  "asset_face"."id" = any($1::uuid[])
  and "asset"."ownerId" = $2
"#;

    pub async fn check_access(
        db: impl PgExecutor<'_>,
        user_id: Uuid,
        person_ids: &HashSet<PersonId>,
        roles: &[&str],
    ) -> Result<HashSet<PersonId>, sqlx::Error> {
        if person_ids.is_empty() || roles.is_empty() {
            return Ok(HashSet::new());
        }
        let (person_group_ids, owner_ids): (Vec<Uuid>, Vec<Uuid>) = person_ids
            .iter()
            .map(|id| (id.person_group_id, id.owner_id))
            .unzip();
        let rows: Vec<PersonId> = sqlx::query_as(CHECK_ACCESS)
            .bind(person_group_ids)
            .bind(owner_ids)
            .bind(user_id)
            .bind(roles)
            .fetch_all(db)
            .await?;
        Ok(rows.into_iter().collect())
    }

    pub async fn check_face_owner_access(
        db: impl PgExecutor<'_>,
        user_id: Uuid,
        asset_face_ids: &IdSet,
    ) -> Result<IdSet, sqlx::Error> {
        select_ids(db, CHECK_FACE_OWNER_ACCESS, asset_face_ids, user_id).await
    }
}

pub mod partner {
    use super::*;

    const CHECK_UPDATE_ACCESS: &str = r#"
select
  "partner"."sharedById"
from
  "partner"
where
  "partner"."sharedById" = any($1::uuid[])
  and "partner"."sharedWithId" = $2
"#;

    pub async fn check_update_access(
        db: impl PgExecutor<'_>,
        user_id: Uuid,
        partner_ids: &IdSet,
    ) -> Result<IdSet, sqlx::Error> {
        select_ids(db, CHECK_UPDATE_ACCESS, partner_ids, user_id).await
    }
}

pub mod tag {
    use super::*;

    const CHECK_OWNER_ACCESS: &str = r#"
select
  "tag"."id"
from
  "tag"
where
  "tag"."id" = any($1::uuid[])
  and "tag"."userId" = $2
"#;

    pub async fn check_owner_access(
        db: impl PgExecutor<'_>,
        user_id: Uuid,
        tag_ids: &IdSet,
    ) -> Result<IdSet, sqlx::Error> {
        select_ids(db, CHECK_OWNER_ACCESS, tag_ids, user_id).await
    }
}

pub mod workflow {
    use super::*;

    const CHECK_OWNER_ACCESS: &str = r#"
select
  "workflow"."id"
from
  "workflow"
where
  "workflow"."id" = any($1::uuid[])
  and "workflow"."ownerId" = $2
"#;

    pub async fn check_owner_access(
        db: impl PgExecutor<'_>,
        user_id: Uuid,
        workflow_ids: &IdSet,
    ) -> Result<IdSet, sqlx::Error> {
        select_ids(db, CHECK_OWNER_ACCESS, workflow_ids, user_id).await
    }
}
