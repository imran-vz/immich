pub mod transform;

use immich_core::{ApiError, ApiResult};
use immich_db::repos::asset::{self as asset_repo, EditJson, GetByIdsRelations};
use immich_db::repos::face::{self as repo, FaceInsert, FaceWithPersonRow};
use immich_db::repos::person::PersonObject;
use immich_openapi::{AssetFaceCreateDto, Permission, SourceType};
use serde::Serialize;
use uuid::Uuid;

use crate::access::{PersonId, check_access, require_access, require_person_access};
use crate::asset::transform::{Dimensions, EditAction, get_dimensions};
use crate::auth::Auth;
use crate::ctx::Ctx;
use crate::person::{
    PersonResponseDto, create_new_feature_photo, find_or_fail, get_owner_ids, map_person,
    map_person_object, person_id, push_unique,
};
use crate::resource::{self, ResourceEvent, paths};
use transform::{
    FaceBoundingBox, inverse_transform_face_bounding_box, transform_face_bounding_box,
};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AssetFaceResponseDto {
    pub id: Uuid,
    #[serde(
        rename = "boundingBoxX1",
        serialize_with = "immich_openapi::js::number"
    )]
    pub bounding_box_x1: f64,
    #[serde(
        rename = "boundingBoxY1",
        serialize_with = "immich_openapi::js::number"
    )]
    pub bounding_box_y1: f64,
    #[serde(
        rename = "boundingBoxX2",
        serialize_with = "immich_openapi::js::number"
    )]
    pub bounding_box_x2: f64,
    #[serde(
        rename = "boundingBoxY2",
        serialize_with = "immich_openapi::js::number"
    )]
    pub bounding_box_y2: f64,
    #[serde(rename = "imageWidth", serialize_with = "immich_openapi::js::number")]
    pub image_width: f64,
    #[serde(rename = "imageHeight", serialize_with = "immich_openapi::js::number")]
    pub image_height: f64,
    #[serde(rename = "sourceType")]
    pub source_type: String,
    pub person: Option<PersonResponseDto>,
}

pub fn parse_edits(edits: &[EditJson]) -> Vec<EditAction> {
    edits
        .iter()
        .map(|edit| EditAction::parse(&edit.action, &edit.parameters))
        .collect()
}

pub fn map_face(
    face: &FaceWithPersonRow,
    edits: &[EditAction],
    dimensions: Option<Dimensions>,
) -> AssetFaceResponseDto {
    let row = &face.face;
    let input = FaceBoundingBox {
        x1: f64::from(row.bounding_box_x1),
        y1: f64::from(row.bounding_box_y1),
        x2: f64::from(row.bounding_box_x2),
        y2: f64::from(row.bounding_box_y2),
        image_width: f64::from(row.image_width),
        image_height: f64::from(row.image_height),
    };
    let dimensions = dimensions.unwrap_or(Dimensions {
        width: input.image_width,
        height: input.image_height,
    });
    let output = transform_face_bounding_box(input, edits, dimensions);
    AssetFaceResponseDto {
        id: row.id,
        bounding_box_x1: output.x1,
        bounding_box_y1: output.y1,
        bounding_box_x2: output.x2,
        bounding_box_y2: output.y2,
        image_width: output.image_width,
        image_height: output.image_height,
        source_type: row.source_type.to_string(),
        person: face.person().map(map_person_object),
    }
}

fn face_person_id(person: &PersonObject) -> PersonId {
    person_id(person.owner_id, person.person_group_id)
}

pub async fn get_faces_by_id(
    ctx: &Ctx,
    auth: &Auth,
    asset_id: Uuid,
) -> ApiResult<Vec<AssetFaceResponseDto>> {
    require_access(ctx, auth, Permission::AssetRead, &[asset_id]).await?;
    let faces = repo::get_faces(&ctx.db.api, asset_id, auth.user.id, Some(true)).await?;
    let asset = asset_repo::get_for_faces(&ctx.db.api, asset_id).await?;
    let dimensions = get_dimensions(
        asset.exif_image_width,
        asset.exif_image_height,
        asset.orientation.as_deref(),
    );
    let edits = parse_edits(&asset.edits.0);
    Ok(faces
        .iter()
        .map(|face| map_face(face, &edits, Some(dimensions)))
        .collect())
}

fn to_i32(value: f64) -> ApiResult<i32> {
    if value.fract() == 0.0 && value >= f64::from(i32::MIN) && value <= f64::from(i32::MAX) {
        Ok(value as i32)
    } else {
        Err(ApiError::internal(anyhow::anyhow!(
            "invalid input syntax for type integer: \"{value}\""
        )))
    }
}

fn positive_or_zero(value: Option<i64>) -> f64 {
    value.map_or(0.0, |value| value as f64)
}

pub async fn create_face(ctx: &Ctx, auth: &Auth, dto: AssetFaceCreateDto) -> ApiResult<()> {
    require_access(ctx, auth, Permission::AssetUpdate, &[dto.asset_id]).await?;
    require_person_access(
        ctx,
        auth,
        Permission::PersonRead,
        &[person_id(auth.user.id, dto.person_id)],
    )
    .await?;

    let relations = GetByIdsRelations {
        edits: true,
        exif_info: true,
        ..GetByIdsRelations::default()
    };
    let asset = asset_repo::get_by_id(&ctx.db.api, dto.asset_id, &relations).await?;
    let person = find_or_fail(ctx, auth.user.id, dto.person_id).await?;
    let asset = asset.ok_or_else(|| ApiError::not_found("Asset not found"))?;

    let edits = parse_edits(asset.edits());
    let exif = asset.exif();
    let width = asset.asset.width.filter(|value| *value != 0);
    let height = asset.asset.height.filter(|value| *value != 0);
    let exif_width = exif
        .and_then(|exif| exif.exif_image_width)
        .filter(|value| *value != 0);
    let exif_height = exif
        .and_then(|exif| exif.exif_image_height)
        .filter(|value| *value != 0);
    if !edits.is_empty()
        && (width.is_none() || height.is_none() || exif_width.is_none() || exif_height.is_none())
    {
        return Err(ApiError::bad_request(
            "Asset does not have valid dimensions",
        ));
    }

    let original = match exif {
        Some(exif) => get_dimensions(
            exif.exif_image_width
                .and_then(|value| i32::try_from(value).ok()),
            exif.exif_image_height
                .and_then(|value| i32::try_from(value).ok()),
            exif.orientation.as_deref(),
        ),
        None => Dimensions {
            width: 0.0,
            height: 0.0,
        },
    };
    let edited = Dimensions {
        width: positive_or_zero(asset.asset.width.map(i64::from)),
        height: positive_or_zero(asset.asset.height.map(i64::from)),
    };
    let input = FaceBoundingBox {
        x1: dto.x as f64,
        y1: dto.y as f64,
        x2: (dto.x + dto.width) as f64,
        y2: (dto.y + dto.height) as f64,
        image_width: dto.image_width as f64,
        image_height: dto.image_height as f64,
    };
    let output = inverse_transform_face_bounding_box(input, &edits, edited, original);

    repo::create_asset_face(
        &ctx.db.api,
        &FaceInsert {
            asset_id: dto.asset_id,
            person_group_id: Some(person.person.person_group_id),
            image_width: to_i32(output.image_width)?,
            image_height: to_i32(output.image_height)?,
            bounding_box_x1: to_i32(output.x1)?,
            bounding_box_y1: to_i32(output.y1)?,
            bounding_box_x2: to_i32(output.x2)?,
            bounding_box_y2: to_i32(output.y2)?,
            source_type: SourceType::Manual.as_str(),
        },
    )
    .await?;

    if person.person.face_asset_id.is_none() {
        create_new_feature_photo(
            ctx,
            &[person_id(
                person.person.owner_id,
                person.person.person_group_id,
            )],
        )
        .await?;
    }

    let group_id = person.person.person_group_id;
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: get_owner_ids(ctx, &[group_id]).await?,
            changed: vec![paths::person(group_id)],
            deleted: Vec::new(),
        },
    );
    send_faces_changed(ctx, auth);
    Ok(())
}

fn send_faces_changed(ctx: &Ctx, auth: &Auth) {
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: vec![auth.user.id],
            changed: vec![paths::faces()],
            deleted: Vec::new(),
        },
    );
}

pub async fn delete_face(ctx: &Ctx, auth: &Auth, id: Uuid, force: bool) -> ApiResult<()> {
    require_access(ctx, auth, Permission::FaceDelete, &[id]).await?;
    let face = repo::get_face_for_facial_recognition_job(&ctx.db.api, id).await?;
    if force {
        repo::delete_asset_face(&ctx.db.api, id).await?;
    } else {
        repo::soft_delete_asset_faces(&ctx.db.api, id).await?;
    }
    let Some(face) = face else {
        return Ok(());
    };
    if let Some(group_id) = face.person_group_id {
        resource::send(
            ctx,
            ResourceEvent {
                user_ids: get_owner_ids(ctx, &[group_id]).await?,
                changed: vec![paths::person(group_id)],
                deleted: Vec::new(),
            },
        );
    }
    send_faces_changed(ctx, auth);
    Ok(())
}

pub async fn reassign_faces_by_id(
    ctx: &Ctx,
    auth: &Auth,
    person_group_id: Uuid,
    face_id: Uuid,
) -> ApiResult<PersonResponseDto> {
    require_person_access(
        ctx,
        auth,
        Permission::PersonUpdate,
        &[person_id(auth.user.id, person_group_id)],
    )
    .await?;
    require_access(ctx, auth, Permission::PersonCreate, &[face_id]).await?;
    let face = repo::get_face_by_id(&ctx.db.api, face_id, auth.user.id)
        .await?
        .ok_or_else(|| ApiError::internal(anyhow::anyhow!("no result")))?;
    let person = find_or_fail(ctx, auth.user.id, person_group_id).await?;

    repo::reassign_face(&ctx.db.api, face.face.id, person.person.person_group_id).await?;
    if person.person.face_asset_id.is_none() {
        create_new_feature_photo(
            ctx,
            &[person_id(
                person.person.owner_id,
                person.person.person_group_id,
            )],
        )
        .await?;
    }
    if let Some(face_person) = face.person()
        && face_person.face_asset_id == Some(face.face.id)
    {
        create_new_feature_photo(ctx, &[face_person_id(face_person)]).await?;
    }

    let mut group_ids = vec![person_group_id];
    if let Some(old) = face.face.person_group_id {
        push_unique(&mut group_ids, old);
    }
    resource::send(
        ctx,
        ResourceEvent {
            user_ids: get_owner_ids(ctx, &group_ids).await?,
            changed: group_ids.iter().map(paths::person).collect(),
            deleted: Vec::new(),
        },
    );
    send_faces_changed(ctx, auth);

    Ok(map_person(
        &find_or_fail(ctx, auth.user.id, person_group_id).await?,
    ))
}

pub async fn reassign_faces(
    ctx: &Ctx,
    auth: &Auth,
    person_group_id: Uuid,
    data: &[immich_openapi::AssetFaceUpdateItem],
) -> ApiResult<Vec<PersonResponseDto>> {
    let mut ids = vec![person_id(auth.user.id, person_group_id)];
    ids.extend(
        data.iter()
            .map(|item| person_id(item.user_id.unwrap_or(auth.user.id), item.person_id)),
    );
    require_person_access(ctx, auth, Permission::PersonUpdate, &ids).await?;

    let person = find_or_fail(ctx, auth.user.id, person_group_id).await?;
    let mut result = Vec::new();
    let mut changed_group_ids: Vec<Uuid> = Vec::new();
    let mut change_feature_photo: Vec<PersonId> = Vec::new();
    for item in data {
        let faces = repo::get_faces_by_ids(
            &ctx.db.api,
            &[(item.asset_id, item.person_id)],
            auth.user.id,
        )
        .await?;
        for face in &faces {
            let allowed =
                check_access(ctx, auth, Permission::PersonCreate, &[face.face.id]).await?;
            if allowed.len() != 1 {
                continue;
            }
            if person.person.face_asset_id.is_none() {
                push_unique(
                    &mut change_feature_photo,
                    person_id(person.person.owner_id, person.person.person_group_id),
                );
            }
            if let Some(face_person) = face.person()
                && face_person.face_asset_id == Some(face.face.id)
            {
                push_unique(&mut change_feature_photo, face_person_id(face_person));
            }
            repo::reassign_face(&ctx.db.api, face.face.id, person.person.person_group_id).await?;
            push_unique(&mut changed_group_ids, person.person.person_group_id);
            push_unique(&mut changed_group_ids, item.person_id);
        }
        result.push(map_person(&person));
    }
    if !change_feature_photo.is_empty() {
        create_new_feature_photo(ctx, &change_feature_photo).await?;
    }
    if !changed_group_ids.is_empty() {
        resource::send(
            ctx,
            ResourceEvent {
                user_ids: get_owner_ids(ctx, &changed_group_ids).await?,
                changed: vec![paths::people()],
                deleted: Vec::new(),
            },
        );
        send_faces_changed(ctx, auth);
    }
    Ok(result)
}
