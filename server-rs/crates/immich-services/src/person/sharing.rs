use std::collections::HashSet;

use immich_core::{ApiError, ApiResult};
use immich_db::repos::cluster_group as cluster_group_repo;
use immich_db::repos::person::users::{
    self as repo, PeopleUsersSearch, PersonUserInsert, PersonUserKey, SharingDirection,
};
use immich_openapi::{
    GetUsersForPeopleParams, PeopleUsersUpsertDto, Permission, PersonUsersDeleteDto,
    SharingDirection as SharingDirectionDto,
};
use uuid::Uuid;

use super::mapper::{PersonUsersResponseItem, map_person_users};
use super::person_id;
use crate::access::require_person_access;
use crate::auth::Auth;
use crate::ctx::Ctx;
use crate::resource::{self, ResourceEvent, paths};

const fn direction(value: SharingDirectionDto) -> SharingDirection {
    match value {
        SharingDirectionDto::SharedBy => SharingDirection::SharedBy,
        SharingDirectionDto::SharedWith => SharingDirection::SharedWith,
    }
}

fn send_people_changed(ctx: &Ctx, user_ids: Vec<Uuid>) {
    resource::send(
        ctx,
        ResourceEvent {
            user_ids,
            changed: vec![paths::people(), paths::search_person()],
            deleted: Vec::new(),
        },
    );
}

pub async fn get_users_for_people(
    ctx: &Ctx,
    auth: &Auth,
    dto: GetUsersForPeopleParams,
) -> ApiResult<Vec<PersonUsersResponseItem>> {
    let shares = repo::search_people_users(
        &ctx.db.api,
        auth.user.id,
        &PeopleUsersSearch {
            person_id: dto.person_id,
            direction: dto.direction.map(direction),
            shared_by_id: dto.shared_by_id,
            shared_with_id: dto.shared_with_id,
            role: dto.role.map(|role| role.as_str().to_owned()),
        },
    )
    .await?;
    Ok(map_person_users(&shares))
}

pub async fn upsert_people_users(
    ctx: &Ctx,
    auth: &Auth,
    dto: PeopleUsersUpsertDto,
) -> ApiResult<()> {
    if dto.shared_with_ids.contains(&auth.user.id) {
        return Err(ApiError::bad_request("Cannot share a person with yourself"));
    }

    if let Some(person_ids) = &dto.person_ids {
        let ids: Vec<_> = person_ids
            .iter()
            .map(|id| person_id(auth.user.id, *id))
            .collect();
        require_person_access(ctx, auth, Permission::PersonUpdate, &ids).await?;
    }

    let cluster_group_id = cluster_group_repo::get_user_cluster_group_id(&ctx.db.api, auth.user.id)
        .await?
        .ok_or_else(|| ApiError::bad_request("User not found"))?;
    let members =
        cluster_group_repo::get_users(&ctx.db.api, cluster_group_id, auth.user.id).await?;
    let member_ids: HashSet<Uuid> = members.iter().map(|member| member.id).collect();
    if dto
        .shared_with_ids
        .iter()
        .any(|id| !member_ids.contains(id))
    {
        return Err(ApiError::bad_request(
            "All users must be in the same cluster group",
        ));
    }

    let shared_by_id = auth.user.id;
    let role = dto.role.as_str();
    let shares = match &dto.person_ids {
        Some(person_ids) => {
            let mut items = Vec::new();
            for shared_with_id in &dto.shared_with_ids {
                for person_group_id in person_ids {
                    items.push(PersonUserInsert {
                        person_group_id: *person_group_id,
                        shared_by_id,
                        shared_with_id: *shared_with_id,
                        role: role.to_owned(),
                    });
                }
            }
            repo::create_all(&ctx.db.api, &items).await?
        }
        None => {
            repo::create_all_for_owner(&ctx.db.api, shared_by_id, &dto.shared_with_ids, role)
                .await?
        }
    };

    if !shares.is_empty() {
        send_people_changed(
            ctx,
            shares
                .iter()
                .flat_map(|share| [share.shared_by_id, share.shared_with_id])
                .collect(),
        );
    }
    Ok(())
}

pub async fn remove_users_from_people(
    ctx: &Ctx,
    auth: &Auth,
    dto: PersonUsersDeleteDto,
) -> ApiResult<()> {
    let ids: Vec<_> = dto
        .iter()
        .map(|item| person_id(item.shared_by_id.unwrap_or(auth.user.id), item.person_id))
        .collect();
    require_person_access(ctx, auth, Permission::PersonUpdate, &ids).await?;

    let removed: HashSet<(Uuid, Uuid)> = dto
        .iter()
        .map(|item| (item.person_id, item.shared_with_id))
        .collect();
    let shares = repo::search_people_users(
        &ctx.db.api,
        auth.user.id,
        &PeopleUsersSearch {
            direction: Some(SharingDirection::SharedBy),
            ..PeopleUsersSearch::default()
        },
    )
    .await?;
    let removed_user_ids: Vec<Uuid> = shares
        .iter()
        .filter(|share| removed.contains(&(share.person_id, share.shared_with_id)))
        .map(|share| share.shared_with_id)
        .collect();

    let keys: Vec<PersonUserKey> = dto
        .iter()
        .map(|item| PersonUserKey {
            person_id: item.person_id,
            shared_with_id: item.shared_with_id,
        })
        .collect();
    repo::delete_all(&ctx.db.api, auth.user.id, &keys).await?;

    if !removed_user_ids.is_empty() {
        let mut user_ids = vec![auth.user.id];
        user_ids.extend(removed_user_ids);
        send_people_changed(ctx, user_ids);
    }
    Ok(())
}
