use std::collections::{HashMap, HashSet};

use immich_core::{ApiError, ApiResult};
use immich_db::repos::face::{self as face_repo, ReassignFaces};
use immich_db::repos::person::{self as repo, PersonRow, PersonUpdate};
use immich_openapi::{BulkIdErrorReason, Permission};
use uuid::Uuid;

use super::mapper::{BulkIdResponseDto, format_date};
use super::{person_id, person_key, push_unique, remove_all_person_groups};
use crate::access::{PersonId, check_person_access};
use crate::auth::Auth;
use crate::ctx::Ctx;
use crate::resource::{self, ResourceEvent, paths};

fn display_name(name: &str, id: Uuid) -> String {
    if name.is_empty() {
        id.to_string()
    } else {
        name.to_owned()
    }
}

async fn merge_one(
    ctx: &Ctx,
    owner_id: Uuid,
    id: Uuid,
    target_id: Uuid,
    source: &PersonRow,
    targets: &mut HashMap<Uuid, PersonRow>,
) -> ApiResult<bool> {
    let Some(target) = targets.get(&owner_id).cloned() else {
        let moved = repo::update_group_id(&ctx.db.api, owner_id, id, target_id).await?;
        targets.insert(owner_id, moved);
        return Ok(false);
    };

    let name = (!source.name.is_empty() && target.name.is_empty()).then(|| source.name.clone());
    let birth_date = match (source.birth_date, target.birth_date) {
        (Some(date), None) => Some(Some(format_date(date))),
        _ => None,
    };
    let mut target = target;
    if name.is_some() || birth_date.is_some() {
        let update = PersonUpdate {
            name,
            birth_date,
            ..PersonUpdate::new(owner_id, target_id)
        };
        target = repo::update(&ctx.db.api, &update).await?.person;
        targets.insert(owner_id, target.clone());
    }

    face_repo::reassign_faces(
        &ctx.db.api,
        &ReassignFaces {
            old_person_group_id: Some(id),
            face_ids: None,
            owner_id: Some(owner_id),
            new_person_group_id: target_id,
        },
    )
    .await?;
    remove_all_person_groups(ctx, &[id], Some(owner_id)).await?;
    tracing::info!(
        "Merged {} into {}",
        display_name(&source.name, id),
        display_name(&target.name, target_id)
    );
    Ok(true)
}

pub async fn merge_people(
    ctx: &Ctx,
    auth: &Auth,
    ids: &[Uuid],
) -> ApiResult<Vec<BulkIdResponseDto>> {
    if ids.len() < 2 {
        return Err(ApiError::bad_request(
            "At least two people are required for merging",
        ));
    }
    let unique: HashSet<Uuid> = ids.iter().copied().collect();
    if unique.len() != ids.len() {
        return Err(ApiError::bad_request(
            "Cannot merge a person into themselves",
        ));
    }

    let requested: Vec<PersonId> = ids.iter().map(|id| person_id(auth.user.id, *id)).collect();
    let allowed = check_person_access(ctx, auth, Permission::PersonMerge, &requested).await?;
    let allowed_ids: HashSet<Uuid> = allowed.iter().map(|item| item.person_group_id).collect();

    let mut results: Vec<BulkIdResponseDto> = ids
        .iter()
        .map(|id| {
            BulkIdResponseDto::failure(
                *id,
                if allowed_ids.contains(id) {
                    BulkIdErrorReason::NotFound
                } else {
                    BulkIdErrorReason::NoPermission
                },
            )
        })
        .collect();
    let set_result = |results: &mut Vec<BulkIdResponseDto>, result: BulkIdResponseDto| {
        if let Some(slot) = results.iter_mut().find(|item| item.id == result.id) {
            *slot = result;
        }
    };

    let ordered_ids: Vec<Uuid> = ids
        .iter()
        .copied()
        .filter(|id| allowed_ids.contains(id))
        .collect();
    let Some((&target_id, source_ids)) = ordered_ids.split_first() else {
        repo::delete_empty_groups(&ctx.db.api).await?;
        return Ok(results);
    };

    let people = repo::get_for_merge_person(&ctx.db.api, &ordered_ids).await?;
    let lookup: HashMap<PersonId, PersonRow> = people
        .iter()
        .map(|person| (person_key(person), person.clone()))
        .collect();
    let mut owner_ids = vec![auth.user.id];
    for person in &people {
        push_unique(&mut owner_ids, person.owner_id);
    }
    let mut targets: HashMap<Uuid, PersonRow> = people
        .iter()
        .filter(|person| person.person_group_id == target_id)
        .map(|person| (person.owner_id, person.clone()))
        .collect();
    let mut merged: Vec<(Uuid, Uuid)> = Vec::new();

    if targets.contains_key(&auth.user.id) {
        set_result(&mut results, BulkIdResponseDto::success(target_id));
    }

    for &id in source_ids {
        for &owner_id in &owner_ids {
            let is_auth_user = owner_id == auth.user.id;
            let Some(source) = lookup.get(&person_id(owner_id, id)) else {
                continue;
            };
            if !is_auth_user
                && let Some(target) = targets.get(&owner_id)
                && ((!target.name.is_empty() && !source.name.is_empty())
                    || (target.birth_date.is_some() && source.birth_date.is_some()))
            {
                continue;
            }

            match merge_one(ctx, owner_id, id, target_id, source, &mut targets).await {
                Ok(reassigned) => {
                    merged.push((owner_id, id));
                    if reassigned && is_auth_user {
                        set_result(&mut results, BulkIdResponseDto::success(id));
                    }
                }
                Err(error) => {
                    tracing::error!("Unable to merge {id} into {target_id}: {error}");
                    if is_auth_user {
                        set_result(
                            &mut results,
                            BulkIdResponseDto::failure(id, BulkIdErrorReason::Unknown),
                        );
                    }
                }
            }
        }
    }

    repo::delete_empty_groups(&ctx.db.api).await?;

    if !merged.is_empty() {
        resource::send(
            ctx,
            ResourceEvent {
                user_ids: owner_ids.clone(),
                changed: vec![paths::people(), paths::search_person()],
                deleted: Vec::new(),
            },
        );
        resource::send(
            ctx,
            ResourceEvent {
                user_ids: vec![auth.user.id],
                changed: vec![paths::faces()],
                deleted: Vec::new(),
            },
        );
    }

    let mut groups: Vec<(Uuid, Vec<Uuid>)> = Vec::new();
    for (owner_id, id) in merged {
        match groups.iter_mut().find(|(owner, _)| *owner == owner_id) {
            Some((_, ids)) => ids.push(id),
            None => groups.push((owner_id, vec![id])),
        }
    }
    for (owner_id, ids) in groups {
        resource::send(
            ctx,
            ResourceEvent {
                user_ids: vec![owner_id],
                changed: Vec::new(),
                deleted: ids.iter().map(paths::person).collect(),
            },
        );
    }

    Ok(results)
}
