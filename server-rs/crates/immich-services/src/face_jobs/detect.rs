use chrono::{SubsecRound, Utc};
use immich_db::repos::face_jobs::{
    self as repo, ExistingFace, FaceEmbedding, NewFace, SOURCE_TYPE_MACHINE_LEARNING,
};
use uuid::Uuid;

use super::{FacialRecognitionConfig, LOG_TARGET, PAGINATION_SIZE, unexpected, vacuum};
use crate::asset::transform::{Dimensions, EditAction, get_dimensions};
use crate::ctx::Ctx;
use crate::face::transform::{
    FaceBoundingBox, get_output_dimensions, inverse_transform_face_bounding_box, iou,
};
use crate::jobs::{
    BaseJob, DeferrableJob, EntityJob, FacialRecognitionQueueAllJob, JobItem, JobResult, JobStatus,
};
use crate::ml_client::faces::DetectedFace;
use crate::ml_client::{MlClient, MlConfig};
use crate::system_config::get_config;

pub async fn handle_queue_detect_faces(ctx: Ctx, item: JobItem) -> JobResult {
    let JobItem::AssetDetectFacesQueueAll(job) = &item else {
        return unexpected(&item);
    };
    let config = get_config(&ctx, false).await?;
    if FacialRecognitionConfig::from_system_config(&config).is_none() {
        return Ok(JobStatus::Skipped);
    }

    if job.force == Some(true) {
        repo::delete_faces(&ctx.db.jobs, SOURCE_TYPE_MACHINE_LEARNING).await?;
        crate::cleanup::handle_person_cleanup(&ctx).await?;
        vacuum(&ctx, &["asset_face", "person", "face_search"]).await?;
    }

    let ids = repo::stream_for_detect_faces_job(&ctx.db.jobs, job.force).await?;
    for batch in ids.chunks(PAGINATION_SIZE) {
        crate::jobs::queue_in(
            &ctx.db.jobs,
            batch
                .iter()
                .map(|id| JobItem::AssetDetectFaces(EntityJob::new(*id))),
        )
        .await?;
    }

    if job.force.is_none() {
        crate::jobs::queue_in(&ctx.db.jobs, [JobItem::PersonCleanup(BaseJob::default())]).await?;
    }

    Ok(JobStatus::Success)
}

fn existing_box(face: &ExistingFace) -> FaceBoundingBox {
    FaceBoundingBox {
        x1: f64::from(face.bounding_box_x1),
        y1: f64::from(face.bounding_box_y1),
        x2: f64::from(face.bounding_box_x2),
        y2: f64::from(face.bounding_box_y2),
        image_width: f64::from(face.image_width),
        image_height: f64::from(face.image_height),
    }
}

fn to_int(value: f64) -> i32 {
    value as i32
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FaceChanges {
    pub faces_to_add: Vec<NewFace>,
    pub face_ids_to_remove: Vec<Uuid>,
    pub embeddings: Vec<FaceEmbedding>,
}

pub fn match_detected_faces(
    asset_id: Uuid,
    existing: &[ExistingFace],
    detected: &[DetectedFace],
    image: Dimensions,
    edits: &[EditAction],
    original: Dimensions,
    mut new_id: impl FnMut() -> Uuid,
) -> FaceChanges {
    let edited = get_output_dimensions(edits, original);
    let mut ml_face_ids: Vec<Uuid> = existing
        .iter()
        .filter(|face| face.source_type == SOURCE_TYPE_MACHINE_LEARNING)
        .map(|face| face.id)
        .collect();
    let mut changes = FaceChanges::default();

    for face in detected {
        let detected_box = inverse_transform_face_bounding_box(
            FaceBoundingBox {
                x1: face.bounding_box.x1,
                y1: face.bounding_box.y1,
                x2: face.bounding_box.x2,
                y2: face.bounding_box.y2,
                image_width: image.width,
                image_height: image.height,
            },
            edits,
            edited,
            original,
        );
        let matches: Vec<&ExistingFace> = existing
            .iter()
            .filter(|candidate| iou(&existing_box(candidate), &detected_box) > 0.5)
            .collect();
        let matched = matches
            .iter()
            .find(|candidate| candidate.source_type != SOURCE_TYPE_MACHINE_LEARNING)
            .or_else(|| matches.first())
            .copied();

        match matched {
            Some(matched) => {
                let position = ml_face_ids.iter().position(|id| *id == matched.id);
                match position {
                    Some(index) => {
                        ml_face_ids.remove(index);
                    }
                    None => changes.embeddings.push(FaceEmbedding {
                        face_id: matched.id,
                        embedding: face.embedding.clone(),
                    }),
                }
            }
            None => {
                let face_id = new_id();
                changes.faces_to_add.push(NewFace {
                    id: face_id,
                    asset_id,
                    image_width: to_int(detected_box.image_width),
                    image_height: to_int(detected_box.image_height),
                    bounding_box_x1: to_int(detected_box.x1),
                    bounding_box_y1: to_int(detected_box.y1),
                    bounding_box_x2: to_int(detected_box.x2),
                    bounding_box_y2: to_int(detected_box.y2),
                });
                changes.embeddings.push(FaceEmbedding {
                    face_id,
                    embedding: face.embedding.clone(),
                });
            }
        }
    }
    changes.face_ids_to_remove = ml_face_ids;
    changes
}

pub async fn handle_detect_faces(ctx: Ctx, item: JobItem) -> JobResult {
    let JobItem::AssetDetectFaces(job) = &item else {
        return unexpected(&item);
    };
    let id = job.id;
    let config = get_config(&ctx, true).await?;
    let Some(facial_recognition) = FacialRecognitionConfig::from_system_config(&config) else {
        return Ok(JobStatus::Skipped);
    };

    let Some(asset) = repo::get_for_detect_faces_job(&ctx.db.jobs, id).await? else {
        return Ok(JobStatus::Failed);
    };
    let Some(preview_file) = asset.preview_file.as_ref().map(|file| &file.0) else {
        return Ok(JobStatus::Failed);
    };

    if asset.visibility == "hidden" {
        return Ok(JobStatus::Skipped);
    }

    let client = MlClient::global();
    client.setup(MlConfig::from_system_config(&config));
    let detection = client
        .detect_faces_typed(
            &preview_file.path,
            &facial_recognition.model_name,
            facial_recognition.min_score,
        )
        .await?;
    tracing::debug!(
        target: LOG_TARGET,
        "{} faces detected in {}",
        detection.faces.len(),
        preview_file.path
    );

    let edits: Vec<EditAction> = if preview_file.is_edited {
        asset
            .edits
            .0
            .iter()
            .map(|edit| EditAction::parse(&edit.action, &edit.parameters))
            .collect()
    } else {
        Vec::new()
    };
    let exif = &asset.exif_info.0;
    let original = get_dimensions(
        exif.exif_image_width,
        exif.exif_image_height,
        exif.orientation.as_deref(),
    );

    let changes = match_detected_faces(
        asset.id,
        &asset.faces.0,
        &detection.faces,
        Dimensions {
            width: detection.image_width,
            height: detection.image_height,
        },
        &edits,
        original,
        Uuid::new_v4,
    );

    if !changes.faces_to_add.is_empty()
        || !changes.face_ids_to_remove.is_empty()
        || !changes.embeddings.is_empty()
    {
        repo::refresh_faces(
            &ctx.db.jobs,
            &changes.faces_to_add,
            &changes.face_ids_to_remove,
            &changes.embeddings,
        )
        .await?;
    }

    if !changes.face_ids_to_remove.is_empty() {
        tracing::info!(
            target: LOG_TARGET,
            "Removed {} faces below detection threshold in asset {id}",
            changes.face_ids_to_remove.len()
        );
    }

    if !changes.faces_to_add.is_empty() {
        tracing::info!(
            target: LOG_TARGET,
            "Detected {} new faces in asset {id}",
            changes.faces_to_add.len()
        );
        let jobs = std::iter::once(JobItem::FacialRecognitionQueueAll(
            FacialRecognitionQueueAllJob {
                force: Some(false),
                nightly: None,
                cluster_group_id: None,
            },
        ))
        .chain(changes.faces_to_add.iter().map(|face| {
            JobItem::FacialRecognition(DeferrableJob {
                id: face.id,
                ..DeferrableJob::default()
            })
        }));
        crate::jobs::queue_in(&ctx.db.jobs, jobs).await?;
    } else if !changes.embeddings.is_empty() {
        tracing::info!(
            target: LOG_TARGET,
            "Added {} face embeddings for asset {id}",
            changes.embeddings.len()
        );
    }

    repo::upsert_faces_recognized_at(&ctx.db.jobs, asset.id, Utc::now().trunc_subsecs(3)).await?;

    Ok(JobStatus::Success)
}
