use chrono::{DateTime, SubsecRound, Utc};
use immich_core::ApiResult;
use immich_core::enums::{DatabaseLock, SystemMetadataKey, VectorIndex};
use immich_db::repos::face::{self as face_repo, ReassignFaces};
use immich_db::repos::face_jobs::{
    self as repo, FaceEmbeddingSearch, GetAllFacesOptions, PersonGroupFilter,
    SOURCE_TYPE_MACHINE_LEARNING,
};
use immich_db::repos::job as job_repo;
use immich_db::repos::person::{self as person_repo, PersonCreate};
use immich_db::repos::system_metadata;
use immich_openapi::QueueName;
use serde_json::{Value, json};

use super::{
    FacialRecognitionConfig, LOG_TARGET, PAGINATION_SIZE, unexpected, vacuum,
    wait_for_queue_completion,
};
use crate::ctx::Ctx;
use crate::jobs::{
    DeferrableJob, FacialRecognitionQueueAllJob, JobItem, JobResult, JobStatus, PersonJob,
};
use crate::system_config::get_config;

pub fn is_nightly_up_to_date(last_run: Option<&str>, latest_face_date: Option<&str>) -> bool {
    match (last_run, latest_face_date) {
        (Some(last_run), Some(latest)) => {
            !last_run.is_empty() && !latest.is_empty() && last_run > latest
        }
        _ => false,
    }
}

pub async fn handle_queue_recognize_faces(ctx: Ctx, item: JobItem) -> JobResult {
    let JobItem::FacialRecognitionQueueAll(job) = &item else {
        return unexpected(&item);
    };
    let job = job.clone();
    ctx.db
        .with_lock(DatabaseLock::FacialRecognition, || {
            queue_recognize_faces(&ctx, job)
        })
        .await
}

async fn prewarm_face_index(ctx: &Ctx) -> ApiResult<()> {
    let extension =
        immich_db::boot::detect_vector_extension(&ctx.db.jobs, ctx.env.database.vector_extension)
            .await?;
    immich_db::boot::prewarm(&ctx.db.jobs, extension, VectorIndex::Face).await?;
    Ok(())
}

async fn queue_recognize_faces(ctx: &Ctx, job: FacialRecognitionQueueAllJob) -> JobResult {
    let FacialRecognitionQueueAllJob {
        force,
        nightly,
        cluster_group_id,
    } = job;
    let force = force == Some(true);
    let config = get_config(ctx, false).await?;
    if FacialRecognitionConfig::from_system_config(&config).is_none() {
        return Ok(JobStatus::Skipped);
    }

    wait_for_queue_completion(
        ctx,
        &[QueueName::ThumbnailGeneration, QueueName::FaceDetection],
    )
    .await?;

    if nightly == Some(true) {
        let state = system_metadata::get(
            &ctx.db.jobs,
            SystemMetadataKey::FacialRecognitionState.as_str(),
        )
        .await?;
        let latest_face_date = repo::get_latest_face_date(&ctx.db.jobs).await?;
        let last_run = state
            .as_ref()
            .and_then(|state| state.get("lastRun"))
            .and_then(Value::as_str);
        if is_nightly_up_to_date(last_run, latest_face_date.as_deref()) {
            tracing::debug!(
                target: LOG_TARGET,
                "Skipping facial recognition nightly since no face has been added since the last run"
            );
            return Ok(JobStatus::Skipped);
        }
    }

    let waiting = job_repo::get_job_counts(&ctx.db.jobs, &[QueueName::FacialRecognition.as_str()])
        .await?
        .first()
        .map(|counts| counts.waiting)
        .unwrap_or(0);

    if force {
        repo::unassign_faces(&ctx.db.jobs, SOURCE_TYPE_MACHINE_LEARNING, cluster_group_id).await?;
        crate::cleanup::handle_person_cleanup(ctx).await?;
        vacuum(ctx, &["asset_face", "person"]).await?;
    } else if waiting > 0 {
        let noun = if waiting > 1 { "jobs are" } else { "job is" };
        tracing::debug!(
            target: LOG_TARGET,
            "Skipping facial recognition queueing because {waiting} {noun} already queued"
        );
        return Ok(JobStatus::Skipped);
    }

    prewarm_face_index(ctx).await?;

    let last_run = Utc::now().format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string();

    let options = if force {
        GetAllFacesOptions {
            cluster_group_id,
            source_type: cluster_group_id.map(|_| SOURCE_TYPE_MACHINE_LEARNING),
            ..GetAllFacesOptions::default()
        }
    } else {
        GetAllFacesOptions {
            person_group_id: PersonGroupFilter::Unassigned,
            cluster_group_id,
            source_type: Some(SOURCE_TYPE_MACHINE_LEARNING),
            ..GetAllFacesOptions::default()
        }
    };
    let faces = repo::get_all_faces(&ctx.db.jobs, &options).await?;
    for batch in faces.chunks(PAGINATION_SIZE) {
        crate::jobs::queue_in(
            &ctx.db.jobs,
            batch.iter().map(|id| {
                JobItem::FacialRecognition(DeferrableJob {
                    id: *id,
                    deferred: Some(false),
                    ..DeferrableJob::default()
                })
            }),
        )
        .await?;
    }

    system_metadata::set(
        &ctx.db.jobs,
        SystemMetadataKey::FacialRecognitionState.as_str(),
        &json!({ "lastRun": last_run }),
    )
    .await?;

    Ok(JobStatus::Success)
}

pub async fn handle_recognize_faces(ctx: Ctx, item: JobItem) -> JobResult {
    let JobItem::FacialRecognition(job) = &item else {
        return unexpected(&item);
    };
    let job = job.clone();
    ctx.db
        .with_lock(DatabaseLock::FacialRecognition, || {
            recognize_face(&ctx, job)
        })
        .await
}

fn parse_js_date(value: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|date| date.with_timezone(&Utc).trunc_subsecs(3))
}

async fn recognize_face(ctx: &Ctx, job: DeferrableJob) -> JobResult {
    let id = job.id;
    let deferred = job.deferred == Some(true);
    let config = get_config(ctx, true).await?;
    let Some(facial_recognition) = FacialRecognitionConfig::from_system_config(&config) else {
        return Ok(JobStatus::Skipped);
    };

    let face = face_repo::get_face_for_facial_recognition_job(&ctx.db.jobs, id).await?;
    let Some((face, asset)) = face.and_then(|face| {
        let asset = face.asset.clone()?;
        Some((face, asset.0))
    }) else {
        tracing::warn!(target: LOG_TARGET, "Face {id} not found");
        return Ok(JobStatus::Failed);
    };

    if face.source_type.as_str() != SOURCE_TYPE_MACHINE_LEARNING {
        tracing::warn!(
            target: LOG_TARGET,
            "Skipping face {id} due to source {}",
            face.source_type
        );
        return Ok(JobStatus::Skipped);
    }

    let Some(embedding) = face
        .face_search
        .as_ref()
        .map(|search| search.0.embedding.clone())
        .filter(|embedding| !embedding.is_empty())
    else {
        tracing::warn!(target: LOG_TARGET, "Face {id} does not have an embedding");
        return Ok(JobStatus::Failed);
    };

    if face.person_group_id.is_some() {
        tracing::debug!(target: LOG_TARGET, "Face {id} already has a person assigned");
        return Ok(JobStatus::Skipped);
    }

    let owner_id = asset.owner_id;
    let cluster_group_id = asset.cluster_group_id;
    let min_birth_date = parse_js_date(&asset.file_created_at);
    let matches = repo::search_faces(
        &ctx.db.jobs,
        &FaceEmbeddingSearch {
            cluster_group_id,
            embedding: &embedding,
            num_results: facial_recognition.min_faces,
            max_distance: facial_recognition.max_distance,
            has_person: false,
            min_birth_date,
        },
    )
    .await?;

    if facial_recognition.min_faces > 1 && matches.len() <= 1 {
        tracing::debug!(target: LOG_TARGET, "Face {id} only matched the face itself, skipping");
        return Ok(JobStatus::Skipped);
    }

    tracing::debug!(target: LOG_TARGET, "Face {id} has {} matches", matches.len());

    let is_core = i64::try_from(matches.len()).unwrap_or(i64::MAX) >= facial_recognition.min_faces
        && asset.visibility == "timeline";
    if !is_core && !deferred {
        tracing::debug!(target: LOG_TARGET, "Deferring non-core face {id} for later processing");
        crate::jobs::queue_in(
            &ctx.db.jobs,
            [JobItem::FacialRecognition(DeferrableJob {
                id,
                deferred: Some(true),
                ..DeferrableJob::default()
            })],
        )
        .await?;
        return Ok(JobStatus::Skipped);
    }

    let mut person_group_id = matches.iter().find_map(|found| found.person_group_id);
    if person_group_id.is_none() {
        let with_person = repo::search_faces(
            &ctx.db.jobs,
            &FaceEmbeddingSearch {
                cluster_group_id,
                embedding: &embedding,
                num_results: 1,
                max_distance: facial_recognition.max_distance,
                has_person: true,
                min_birth_date,
            },
        )
        .await?;
        person_group_id = with_person.first().and_then(|found| found.person_group_id);
    }

    if person_group_id.is_none() && is_core {
        let group = person_repo::create_group(&ctx.db.jobs, owner_id).await?;
        person_group_id = Some(group.id);
        tracing::info!(target: LOG_TARGET, "Created person group {} for face {id}", group.id);
    }

    if let Some(person_group_id) = person_group_id {
        let person = person_repo::get_by_group_id(&ctx.db.jobs, owner_id, person_group_id).await?;
        if let Some(person) = person {
            tracing::debug!(
                target: LOG_TARGET,
                "Face {id} matched person {}",
                person.person.person_group_id
            );
        } else {
            person_repo::create(
                &ctx.db.jobs,
                &PersonCreate {
                    owner_id,
                    person_group_id,
                    face_asset_id: Some(face.id),
                    ..PersonCreate::default()
                },
            )
            .await?;
            tracing::info!(
                target: LOG_TARGET,
                "Created person for face {id} in group {person_group_id}"
            );
            crate::jobs::queue_in(
                &ctx.db.jobs,
                [JobItem::PersonGenerateThumbnail(PersonJob {
                    owner_id,
                    person_group_id,
                })],
            )
            .await?;
        }

        tracing::debug!(
            target: LOG_TARGET,
            "Assigning face {id} to person group {person_group_id}"
        );
        face_repo::reassign_faces(
            &ctx.db.jobs,
            &ReassignFaces {
                face_ids: Some(vec![id]),
                new_person_group_id: person_group_id,
                ..ReassignFaces::default()
            },
        )
        .await?;
    }

    Ok(JobStatus::Success)
}
