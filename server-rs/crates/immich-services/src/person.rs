pub mod mapper;
pub mod merge;
pub mod sharing;

use std::collections::HashSet;

use immich_core::{ApiError, ApiResult};
use immich_db::repos::face as face_repo;
use immich_db::repos::person::users::{
    self as person_user_repo, PeopleUsersSearch, SharingDirection,
};
use immich_db::repos::person::{
    self as repo, PersonCreate, PersonRow, PersonSearchOptions, PersonUpdate, PersonWithSharingRow,
};
use immich_db::repos::timeline::get_partner_ids;
use immich_openapi::{
    BulkIdErrorReason, GetAllPeopleParams, PeopleDeleteDto, PeopleUpdateDto, Permission,
    PersonCreateDto, PersonUpdateDto,
};
use uuid::Uuid;

use crate::access::{PersonId, require_access, require_person_access};
use crate::auth::Auth;
use crate::ctx::Ctx;
use crate::jobs::{self, JobItem, PersonJob};
use crate::resource::{self, ResourceEvent, paths};

pub use mapper::{
    BulkIdResponseDto, PeopleResponseDto, PersonResponseDto, PersonStatisticsResponseDto,
    map_person, map_person_object, map_person_row,
};

pub const fn person_id(owner_id: Uuid, person_group_id: Uuid) -> PersonId {
    PersonId {
        owner_id,
        person_group_id,
    }
}

pub fn push_unique<T: PartialEq>(items: &mut Vec<T>, item: T) {
    if !items.contains(&item) {
        items.push(item);
    }
}

pub async fn find_or_fail(
    ctx: &Ctx,
    owner_id: Uuid,
    person_group_id: Uuid,
) -> ApiResult<PersonWithSharingRow> {
    repo::get_by_group_id(&ctx.db.api, owner_id, person_group_id)
        .await?
        .ok_or_else(|| ApiError::bad_request("Person not found"))
}

pub async fn get_owner_ids(ctx: &Ctx, person_group_ids: &[Uuid]) -> ApiResult<Vec<Uuid>> {
    let people = repo::get_for_merge_person(&ctx.db.api, person_group_ids).await?;
    Ok(people.into_iter().map(|person| person.owner_id).collect())
}

pub async fn create_new_feature_photo(ctx: &Ctx, people: &[PersonId]) -> ApiResult<()> {
    tracing::debug!(
        "Changing feature photos for {} {}",
        people.len(),
        if people.len() > 1 { "people" } else { "person" }
    );
    let mut items = Vec::new();
    for person in people {
        let Some(face) = face_repo::get_random_face(&ctx.db.api, person.person_group_id).await?
        else {
            continue;
        };
        let update = PersonUpdate {
            face_asset_id: Some(face.id),
            ..PersonUpdate::new(person.owner_id, person.person_group_id)
        };
        repo::update(&ctx.db.api, &update).await?;
        items.push(JobItem::PersonGenerateThumbnail(PersonJob {
            owner_id: person.owner_id,
            person_group_id: person.person_group_id,
        }));
    }
    jobs::queue_all(ctx, items).await
}

pub async fn unlink(path: &str) -> ApiResult<()> {
    match tokio::fs::remove_file(path).await {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            tracing::warn!("File {path} does not exist.");
            Ok(())
        }
        Err(error) => Err(ApiError::internal(error)),
    }
}

pub async fn remove_all_person_groups(
    ctx: &Ctx,
    person_group_ids: &[Uuid],
    owner_id: Option<Uuid>,
) -> ApiResult<()> {
    if person_group_ids.is_empty() {
        return Ok(());
    }
    let people = repo::delete(&ctx.db.api, person_group_ids, owner_id).await?;
    futures::future::try_join_all(people.iter().map(|person| unlink(&person.thumbnail_path)))
        .await?;
    tracing::debug!("Deleted {} people", person_group_ids.len());
    Ok(())
}

pub async fn get_all(
    ctx: &Ctx,
    auth: &Auth,
    dto: GetAllPeopleParams,
) -> ApiResult<PeopleResponseDto> {
    let partner_ids = get_partner_ids(&ctx.db.api, auth.user.id, false).await?;
    let options = PersonSearchOptions {
        user_id: auth.user.id,
        partner_ids,
        with_hidden: dto.with_hidden.unwrap_or(false),
        closest_face_asset_id: dto.closest_asset_id,
        closest_person_id: dto.closest_person_id,
        shared_by_id: dto.shared_by_id,
        shared_with_id: dto.shared_with_id,
        is_favorite: dto.is_favorite,
        is_hidden: dto.is_hidden,
        name: dto.name,
        take: dto.size,
        skip: (dto.page - 1) * dto.size,
    };
    let page = repo::get_all_for_user(&ctx.db.api, &options).await?;
    let mut people = page.people.0;
    let take = usize::try_from(dto.size).unwrap_or(usize::MAX);
    let has_next_page = people.len() > take;
    people.truncate(take);
    Ok(PeopleResponseDto {
        people: people.iter().map(map_person_object).collect(),
        has_next_page,
        total: page.total,
        hidden: page.hidden,
    })
}

pub async fn get_by_id(
    ctx: &Ctx,
    auth: &Auth,
    person_group_id: Uuid,
) -> ApiResult<PersonResponseDto> {
    require_person_access(
        ctx,
        auth,
        Permission::PersonRead,
        &[person_id(auth.user.id, person_group_id)],
    )
    .await?;
    Ok(map_person(
        &find_or_fail(ctx, auth.user.id, person_group_id).await?,
    ))
}

pub async fn get_statistics(
    ctx: &Ctx,
    auth: &Auth,
    person_group_id: Uuid,
) -> ApiResult<PersonStatisticsResponseDto> {
    require_person_access(
        ctx,
        auth,
        Permission::PersonRead,
        &[person_id(auth.user.id, person_group_id)],
    )
    .await?;
    let partner_ids = get_partner_ids(&ctx.db.api, auth.user.id, false).await?;
    let assets =
        repo::get_statistics(&ctx.db.api, person_group_id, auth.user.id, &partner_ids).await?;
    Ok(PersonStatisticsResponseDto { assets })
}

pub async fn create(ctx: &Ctx, auth: &Auth, dto: PersonCreateDto) -> ApiResult<PersonResponseDto> {
    let group = repo::create_group(&ctx.db.api, auth.user.id).await?;
    let person = repo::create(
        &ctx.db.api,
        &PersonCreate {
            owner_id: auth.user.id,
            person_group_id: group.id,
            name: dto.name.map(Option::unwrap_or_default),
            birth_date: dto.birth_date,
            is_hidden: dto.is_hidden,
            is_favorite: dto.is_favorite,
            color: dto.color,
            face_asset_id: None,
        },
    )
    .await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user.id],
            changed: vec![paths::people(), paths::search_person()],
            deleted: Vec::new(),
        },
    );
    Ok(map_person(&person))
}

#[derive(Debug, Clone, Default)]
pub struct UpdatePerson {
    pub user_id: Option<Uuid>,
    pub name: Option<String>,
    pub birth_date: Option<Option<String>>,
    pub is_hidden: Option<bool>,
    pub is_favorite: Option<bool>,
    pub color: Option<Option<String>>,
    pub feature_face_asset_id: Option<Uuid>,
}

impl From<PersonUpdateDto> for UpdatePerson {
    fn from(dto: PersonUpdateDto) -> Self {
        Self {
            user_id: dto.user_id,
            name: dto.name.map(Option::unwrap_or_default),
            birth_date: dto.birth_date,
            is_hidden: dto.is_hidden,
            is_favorite: dto.is_favorite,
            color: dto.color,
            feature_face_asset_id: dto.feature_face_asset_id,
        }
    }
}

pub async fn update(
    ctx: &Ctx,
    auth: &Auth,
    person_group_id: Uuid,
    dto: PersonUpdateDto,
) -> ApiResult<PersonResponseDto> {
    let (person, user_ids) = update_person(ctx, auth, person_group_id, dto.into()).await?;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids,
            changed: vec![paths::person(person_group_id), paths::search_person()],
            deleted: Vec::new(),
        },
    );
    Ok(map_person(&person))
}

pub async fn update_all(
    ctx: &Ctx,
    auth: &Auth,
    dto: PeopleUpdateDto,
) -> ApiResult<Vec<BulkIdResponseDto>> {
    let mut results = Vec::new();
    let mut user_ids = Vec::new();
    for item in dto.people {
        let id = item.id;
        let update = UpdatePerson {
            user_id: item.user_id,
            name: item.name.map(Option::unwrap_or_default),
            birth_date: item.birth_date,
            is_hidden: item.is_hidden,
            is_favorite: item.is_favorite,
            color: None,
            feature_face_asset_id: item.feature_face_asset_id,
        };
        match update_person(ctx, auth, id, update).await {
            Ok((_, updated)) => {
                for user_id in updated {
                    push_unique(&mut user_ids, user_id);
                }
                results.push(BulkIdResponseDto::success(id));
            }
            Err(error) => {
                if !matches!(error, ApiError::Http { .. }) {
                    tracing::error!("Unable to update {id} : {error}");
                }
                results.push(BulkIdResponseDto::failure(id, BulkIdErrorReason::Unknown));
            }
        }
    }
    if !user_ids.is_empty() {
        resource::send(
            ctx,
            ResourceEvent {
                user_ids,
                changed: vec![paths::people(), paths::search_person()],
                deleted: Vec::new(),
            },
        );
    }
    Ok(results)
}

pub async fn update_person(
    ctx: &Ctx,
    auth: &Auth,
    person_group_id: Uuid,
    dto: UpdatePerson,
) -> ApiResult<(PersonWithSharingRow, Vec<Uuid>)> {
    let target_owner_id = dto.user_id.unwrap_or(auth.user.id);
    let has_shared_properties = dto.name.is_some() || dto.birth_date.is_some();
    let has_personal_properties = dto.is_hidden.is_some()
        || dto.is_favorite.is_some()
        || dto.color.is_some()
        || dto.feature_face_asset_id.is_some();

    if target_owner_id != auth.user.id && has_personal_properties {
        return Err(ApiError::bad_request(
            "Only name and birthDate can be updated for other users",
        ));
    }

    require_person_access(
        ctx,
        auth,
        Permission::PersonUpdate,
        &[person_id(target_owner_id, person_group_id)],
    )
    .await?;

    if dto.user_id.is_none() && has_shared_properties {
        repo::update_for_writable_owners(
            &ctx.db.api,
            auth.user.id,
            person_group_id,
            dto.name.as_deref(),
            dto.birth_date.as_ref().map(Option::as_deref),
        )
        .await?;
    }

    let mut face_id = None;
    if let Some(asset_id) = dto.feature_face_asset_id {
        require_access(ctx, auth, Permission::AssetRead, &[asset_id]).await?;
        let face = face_repo::get_for_feature_face_update(&ctx.db.api, person_group_id, asset_id)
            .await?
            .ok_or_else(|| {
                ApiError::bad_request("Invalid assetId for feature face or asset is offline")
            })?;
        face_id = Some(face);
    }

    let person = repo::update(
        &ctx.db.api,
        &PersonUpdate {
            owner_id: target_owner_id,
            person_group_id,
            face_asset_id: face_id,
            name: dto.name.clone(),
            birth_date: dto.birth_date.clone(),
            is_hidden: dto.is_hidden,
            is_favorite: dto.is_favorite,
            color: dto.color.clone(),
            thumbnail_path: None,
        },
    )
    .await?;

    if dto.feature_face_asset_id.is_some() {
        jobs::queue(
            ctx,
            JobItem::PersonGenerateThumbnail(PersonJob {
                owner_id: target_owner_id,
                person_group_id,
            }),
        )
        .await?;
    }

    if !has_shared_properties {
        let owner_id = person.person.owner_id;
        return Ok((person, vec![owner_id]));
    }

    let writable_owner_ids: Vec<Uuid> = if dto.user_id.is_some() {
        Vec::new()
    } else {
        person
            .sharing
            .shared_by
            .0
            .iter()
            .filter(|user| user.role != "read")
            .map(|user| user.id)
            .collect()
    };
    let search = PeopleUsersSearch {
        person_id: Some(person_group_id),
        direction: Some(SharingDirection::SharedBy),
        ..PeopleUsersSearch::default()
    };
    let shares =
        futures::future::try_join_all(writable_owner_ids.iter().map(|owner_id| {
            person_user_repo::search_people_users(&ctx.db.api, *owner_id, &search)
        }))
        .await?;

    let mut user_ids = vec![person.person.owner_id];
    user_ids.extend(person.sharing.shared_with.0.iter().map(|user| user.id));
    user_ids.extend(writable_owner_ids.iter().copied());
    user_ids.extend(shares.iter().flatten().map(|share| share.shared_with_id));
    Ok((person, user_ids))
}

fn parse_owner_id(auth: &Auth, user_id: Option<&str>) -> ApiResult<Uuid> {
    match user_id {
        None => Ok(auth.user.id),
        Some(text) => Uuid::parse_str(text).map_err(ApiError::internal),
    }
}

pub async fn delete(ctx: &Ctx, auth: &Auth, id: Uuid, user_id: Option<String>) -> ApiResult<()> {
    delete_all(
        ctx,
        auth,
        PeopleDeleteDto {
            ids: vec![id],
            user_id,
        },
    )
    .await
}

pub async fn delete_all(ctx: &Ctx, auth: &Auth, dto: PeopleDeleteDto) -> ApiResult<()> {
    let owner_id = parse_owner_id(auth, dto.user_id.as_deref())?;
    let ids: Vec<PersonId> = dto.ids.iter().map(|id| person_id(owner_id, *id)).collect();
    require_person_access(ctx, auth, Permission::PersonDelete, &ids).await?;

    let group_ids: HashSet<Uuid> = dto.ids.iter().copied().collect();
    let shares = person_user_repo::search_people_users(
        &ctx.db.api,
        owner_id,
        &PeopleUsersSearch {
            direction: Some(SharingDirection::SharedBy),
            ..PeopleUsersSearch::default()
        },
    )
    .await?;
    let shared_with_ids = shares
        .iter()
        .filter(|share| group_ids.contains(&share.person_id))
        .map(|share| share.shared_with_id);

    remove_all_person_groups(ctx, &dto.ids, Some(owner_id)).await?;
    repo::delete_empty_groups(&ctx.db.api).await?;

    let mut user_ids = vec![owner_id];
    user_ids.extend(shared_with_ids);
    resource::send(
        ctx,
        ResourceEvent {
            user_ids,
            changed: vec![paths::search_person()],
            deleted: dto.ids.iter().map(paths::person).collect(),
        },
    );
    Ok(())
}

pub fn person_key(person: &PersonRow) -> PersonId {
    person_id(person.owner_id, person.person_group_id)
}
