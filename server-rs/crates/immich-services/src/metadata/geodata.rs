use std::collections::HashMap;
use std::time::Instant;

use chrono::NaiveDate;
use futures::future::try_join_all;
use immich_core::enums::DatabaseLock;
use immich_core::error::{ApiError, ApiResult};
use immich_db::repos::job as job_repo;
use immich_db::repos::metadata::{self as repo, GeodataPlace, NaturalEarthCountry};
use immich_db::repos::system_metadata;
use immich_openapi::QueueName;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::vendored::js;
use crate::ctx::Ctx;

const LOG_TARGET: &str = "MapRepository";
const SERVICE_LOG_TARGET: &str = "MetadataService";
const REVERSE_GEOCODING_STATE: &str = "reverse-geocoding-state";
const CITIES_FILE: &str = "cities500.txt";
const BATCH_SIZE: usize = 5000;
const MAX_PARALLEL_INSERTS: usize = 9;

fn internal(error: impl std::fmt::Display) -> ApiError {
    ApiError::internal(anyhow::anyhow!("{error}"))
}

async fn read_lines(path: &str) -> ApiResult<Vec<String>> {
    let content = tokio::fs::read(path).await.map_err(|error| {
        tracing::error!(target: LOG_TARGET, "Geodata file {path} not found");
        internal(format!("Geodata file {path} not found: {error}"))
    })?;
    let text = String::from_utf8_lossy(&content);
    let mut lines: Vec<String> = text
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line).to_owned())
        .collect();
    if lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    Ok(lines)
}

async fn load_admin(path: &str) -> ApiResult<HashMap<String, String>> {
    let mut map = HashMap::new();
    for line in read_lines(path).await? {
        let mut parts = line.split('\t');
        let key = parts.next().unwrap_or_default().to_owned();
        let value = parts
            .next()
            .map_or_else(|| "undefined".to_owned(), str::to_owned);
        map.insert(key, value);
    }
    Ok(map)
}

pub fn parse_place(
    line: &str,
    admin1: &HashMap<String, String>,
    admin2: &HashMap<String, String>,
) -> Option<GeodataPlace> {
    let fields: Vec<&str> = line.split('\t').collect();
    let field = |index: usize| fields.get(index).copied().unwrap_or("undefined");
    if (field(7) == "PPLX" && field(8) != "AU") || field(7) == "PPLH" {
        return None;
    }
    let id = js::parse_int(field(0));
    let to_number = |value: &str| js::string_to_number(value);
    Some(GeodataPlace {
        id: if id.is_finite() { id as i32 } else { 0 },
        name: field(1).to_owned(),
        alternate_names: field(3).to_owned(),
        latitude: to_number(field(4)),
        longitude: to_number(field(5)),
        country_code: field(8).to_owned(),
        admin1_code: field(10).to_owned(),
        admin2_code: field(11).to_owned(),
        modification_date: NaiveDate::parse_from_str(field(18), "%Y-%m-%d").ok(),
        admin1_name: admin1.get(&format!("{}.{}", field(8), field(10))).cloned(),
        admin2_name: admin2
            .get(&format!("{}.{}.{}", field(8), field(10), field(11)))
            .cloned(),
    })
}

async fn load_cities500(
    pool: &PgPool,
    path: &str,
    admin1: &HashMap<String, String>,
    admin2: &HashMap<String, String>,
) -> ApiResult<()> {
    let lines = read_lines(path)
        .await
        .map_err(|_| internal(format!("Geodata file {path} not found")))?;
    tracing::info!(target: LOG_TARGET, "Starting geodata import");
    let start = Instant::now();
    let mut count = 0usize;
    let mut buffer: Vec<GeodataPlace> = Vec::with_capacity(BATCH_SIZE);
    let mut pending: Vec<Vec<GeodataPlace>> = Vec::new();
    for line in &lines {
        let Some(place) = parse_place(line, admin1, admin2) else {
            continue;
        };
        buffer.push(place);
        if buffer.len() >= BATCH_SIZE {
            pending.push(std::mem::take(&mut buffer));
            if pending.len() >= MAX_PARALLEL_INSERTS {
                let batches = std::mem::take(&mut pending);
                try_join_all(
                    batches
                        .iter()
                        .map(|batch| repo::insert_geodata_places(pool, batch)),
                )
                .await?;
                for batch in &batches {
                    count += batch.len();
                    if count.is_multiple_of(10_000) {
                        tracing::info!(target: LOG_TARGET, "{count} geodata records imported");
                    }
                }
            }
        }
    }
    if !buffer.is_empty() {
        repo::insert_geodata_places(pool, &buffer).await?;
        count += buffer.len();
    }
    try_join_all(
        pending
            .iter()
            .map(|batch| repo::insert_geodata_places(pool, batch)),
    )
    .await?;
    count += pending.iter().map(Vec::len).sum::<usize>();

    let seconds = start.elapsed().as_secs_f64();
    let per_second = if seconds > 0.0 {
        js::round(count as f64 / seconds)
    } else {
        0.0
    };
    tracing::info!(
        target: LOG_TARGET,
        "Successfully imported {count} geodata records in {seconds:.2}s ({per_second} records/second)"
    );
    Ok(())
}

async fn import_geodata(ctx: &Ctx) -> ApiResult<()> {
    let paths = &ctx.env.resource_paths.geodata;
    let (admin1, admin2) = tokio::try_join!(load_admin(&paths.admin1), load_admin(&paths.admin2))?;
    let pool = &ctx.db.api;
    repo::prepare_geodata_places(pool).await?;
    load_cities500(pool, &paths.cities500, &admin1, &admin2).await?;
    try_join_all(
        repo::GEODATA_INDEX_STATEMENTS
            .iter()
            .map(|statement| repo::execute_statement(pool, statement)),
    )
    .await?;
    Ok(())
}

fn number_text(value: &Value) -> String {
    match value {
        Value::Number(number) => js::number_to_string(number.as_f64().unwrap_or(f64::NAN)),
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

pub fn natural_earth_rows(geojson: &Value) -> Option<Vec<NaturalEarthCountry>> {
    if geojson.get("type").and_then(Value::as_str) != Some("FeatureCollection") {
        return None;
    }
    let features = geojson.get("features")?.as_array()?;
    let mut rows = Vec::new();
    for feature in features {
        let geometry = feature.get("geometry");
        let kind = geometry
            .and_then(|geometry| geometry.get("type"))
            .and_then(Value::as_str);
        let properties = feature.get("properties");
        let property = |key: &str| {
            properties
                .and_then(|properties| properties.get(key))
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned()
        };
        let entries = geometry
            .and_then(|geometry| geometry.get("coordinates"))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for entry in entries {
            let coordinates = if kind == Some("MultiPolygon") {
                entry.get(0).cloned().unwrap_or(Value::Null)
            } else {
                entry
            };
            let points: Vec<String> = coordinates
                .as_array()
                .map(|points| {
                    points
                        .iter()
                        .map(|point| {
                            format!(
                                "({},{})",
                                point.get(0).map(number_text).unwrap_or_default(),
                                point.get(1).map(number_text).unwrap_or_default()
                            )
                        })
                        .collect()
                })
                .unwrap_or_default();
            rows.push(NaturalEarthCountry {
                admin: property("ADMIN"),
                admin_a3: property("ADM0_A3"),
                kind: property("TYPE"),
                coordinates: format!("({})", points.join(", ")),
            });
            if kind == Some("Polygon") {
                break;
            }
        }
    }
    Some(rows)
}

async fn import_natural_earth_countries(ctx: &Ctx) -> ApiResult<()> {
    let path = &ctx.env.resource_paths.geodata.natural_earth_countries_path;
    let content = tokio::fs::read(path).await?;
    let geojson: Value = serde_json::from_slice(&content).map_err(internal)?;
    let Some(rows) = natural_earth_rows(&geojson) else {
        tracing::error!(target: LOG_TARGET, "Invalid GeoJSON FeatureCollection");
        return Ok(());
    };
    repo::replace_natural_earth_countries(&ctx.db.api, &rows).await?;
    Ok(())
}

async fn map_init(ctx: &Ctx) -> ApiResult<()> {
    tracing::info!(target: LOG_TARGET, "Initializing metadata repository");
    let geodata_date = tokio::fs::read_to_string(&ctx.env.resource_paths.geodata.date_file).await?;
    let state = system_metadata::get(&ctx.db.api, REVERSE_GEOCODING_STATE).await?;
    let last_update = state
        .as_ref()
        .and_then(|state| state.get("lastUpdate"))
        .and_then(Value::as_str);
    if last_update == Some(geodata_date.as_str()) {
        return Ok(());
    }

    tokio::try_join!(import_geodata(ctx), import_natural_earth_countries(ctx))?;

    system_metadata::set(
        &ctx.db.api,
        REVERSE_GEOCODING_STATE,
        &json!({ "lastUpdate": geodata_date, "lastImportFileName": CITIES_FILE }),
    )
    .await?;
    tracing::info!(target: LOG_TARGET, "Geodata import completed");
    Ok(())
}

pub async fn init(ctx: &Ctx) -> ApiResult<()> {
    tracing::info!(target: SERVICE_LOG_TARGET, "Initializing metadata service");
    let queue = QueueName::MetadataExtraction.as_str();
    let result = async {
        job_repo::pause(&ctx.db.api, queue).await?;
        ctx.db
            .with_lock(DatabaseLock::GeodataImport, || map_init(ctx))
            .await?;
        job_repo::resume(&ctx.db.api, queue).await?;
        Ok::<(), ApiError>(())
    }
    .await;
    match result {
        Ok(()) => {
            tracing::info!(target: SERVICE_LOG_TARGET, "Initialized local reverse geocoder");
            Ok(())
        }
        Err(error) => {
            tracing::error!(target: SERVICE_LOG_TARGET, "Unable to initialize reverse geocoding: {error}");
            Err(internal(format!("Metadata service init failed: {error}")))
        }
    }
}
