use chrono::{SubsecRound, Utc};
use immich_db::repos::ocr::{self as repo, OcrInsert};
use immich_db::repos::search::tokenize_for_search;
use uuid::Uuid;

use crate::ctx::Ctx;
use crate::jobs::{EntityJob, JobItem, JobResult, JobStatus};
use crate::ml_client::MlClient;
use crate::ml_client::ocr::{OcrOptions, OcrResult};
use crate::server_info::is_ocr_enabled;
use crate::smart_info::JOBS_ASSET_PAGINATION_SIZE;
use crate::system_config::{SystemConfig, get_config};

const LOG_TARGET: &str = "OcrService";

fn ocr_options(config: &SystemConfig) -> OcrOptions<'_> {
    let number = |key: &str| {
        config
            .get(key)
            .and_then(serde_json::Value::as_f64)
            .unwrap_or_default()
    };
    OcrOptions {
        model_name: config.str("machineLearning.ocr.modelName"),
        min_detection_score: number("machineLearning.ocr.minDetectionScore"),
        min_recognition_score: number("machineLearning.ocr.minRecognitionScore"),
        max_resolution: config.i64("machineLearning.ocr.maxResolution"),
    }
}

pub fn parse_ocr_results(result: &OcrResult) -> Result<(Vec<OcrInsert>, String), &'static str> {
    let mut rows = Vec::with_capacity(result.text.len());
    let mut tokens = Vec::new();
    for (index, text) in result.text.iter().enumerate() {
        let offset = index * 8;
        let coordinate =
            |position: usize| result.r#box.get(offset + position).copied().ok_or("box");
        rows.push(OcrInsert {
            x1: coordinate(0)?,
            y1: coordinate(1)?,
            x2: coordinate(2)?,
            y2: coordinate(3)?,
            x3: coordinate(4)?,
            y3: coordinate(5)?,
            x4: coordinate(6)?,
            y4: coordinate(7)?,
            box_score: result.box_score.get(index).copied().ok_or("boxScore")?,
            text_score: result.text_score.get(index).copied().ok_or("textScore")?,
            text: text.clone(),
        });
        tokens.extend(tokenize_for_search(text));
    }
    Ok((rows, tokens.join(" ")))
}

pub async fn handle_queue_ocr(ctx: Ctx, item: JobItem) -> JobResult {
    let JobItem::OcrQueueAll(job) = item else {
        return Ok(JobStatus::Skipped);
    };
    let config = get_config(&ctx, false).await?;
    if !is_ocr_enabled(&config) {
        return Ok(JobStatus::Skipped);
    }

    let force = job.force.unwrap_or(false);
    if force {
        repo::delete_all(&ctx.db.jobs).await?;
    }

    let ids = repo::stream_for_ocr_job(&ctx.db.jobs, force).await?;
    for batch in ids.chunks(JOBS_ASSET_PAGINATION_SIZE) {
        crate::jobs::queue_in(
            &ctx.db.jobs,
            batch.iter().map(|id| JobItem::Ocr(EntityJob::new(*id))),
        )
        .await?;
    }
    Ok(JobStatus::Success)
}

pub async fn handle_ocr(ctx: Ctx, item: JobItem) -> JobResult {
    let JobItem::Ocr(job) = item else {
        return Ok(JobStatus::Skipped);
    };
    let id: Uuid = job.id;
    let config = get_config(&ctx, true).await?;
    if !is_ocr_enabled(&config) {
        return Ok(JobStatus::Skipped);
    }

    let asset = repo::get_for_ocr(&ctx.db.jobs, id).await?;
    let Some((asset, preview_file)) =
        asset.and_then(|asset| asset.preview_file.clone().map(|path| (asset, path)))
    else {
        return Ok(JobStatus::Failed);
    };
    if asset.visibility == "hidden" {
        return Ok(JobStatus::Skipped);
    }

    let result = MlClient::configured(&config)
        .ocr_typed(&preview_file, &ocr_options(&config))
        .await?;
    let (rows, search_text) = parse_ocr_results(&result).map_err(|field| {
        immich_core::ApiError::internal(anyhow::anyhow!(
            "Machine learning response is missing '{field}'"
        ))
    })?;
    repo::upsert(&ctx.db.jobs, id, &rows, &search_text).await?;
    repo::upsert_ocr_at(&ctx.db.jobs, id, Utc::now().trunc_subsecs(3)).await?;
    ctx.events.emit(immich_core::events::Event::asset_ocr_extracted(id, asset.owner_id)).await.map_err(immich_core::ApiError::internal)?;

    tracing::debug!(target: LOG_TARGET, "Processed {} OCR result(s) for {id}", result.text.len());
    Ok(JobStatus::Success)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_like_node() {
        let result = OcrResult {
            text: vec!["Hello world".to_owned(), "東京タワー".to_owned()],
            r#box: (0..16).map(|value| f64::from(value) / 16.0).collect(),
            box_score: vec![0.9, 0.8],
            text_score: vec![0.95, 0.85],
        };
        let (rows, search_text) = parse_ocr_results(&result).expect("parse");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[1].x1, 0.5);
        assert_eq!(rows[1].y4, 15.0 / 16.0);
        assert_eq!(rows[1].box_score, 0.8);
        assert_eq!(rows[0].text, "Hello world");
        assert_eq!(search_text, "Hello world 東京 京タ タワ ワー");
    }

    #[test]
    fn empty_results() {
        let (rows, search_text) = parse_ocr_results(&OcrResult::default()).expect("parse");
        assert!(rows.is_empty());
        assert_eq!(search_text, "");
    }
}
