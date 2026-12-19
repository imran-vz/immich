use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};

use immich_core::{ApiError, ApiResult};
use immich_db::repos::map::{self as repo, MapMarkerRow, MapMarkerSearchOptions};
use immich_openapi::{
    GetMapMarkersParams, MapMarkerResponseDto, MapReverseGeocodeResponseDto, ReverseGeocodeParams,
};

use crate::auth::Auth;
use crate::ctx::Ctx;

#[derive(Debug, Default, Clone, PartialEq)]
pub struct CountryNames {
    pub by_alpha2: HashMap<String, String>,
    pub by_alpha3: HashMap<String, String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ReverseGeocodeResult {
    pub country: Option<String>,
    pub state: Option<String>,
    pub city: Option<String>,
}

const LOG_CONTEXT: &str = "MapRepository";

static COUNTRY_NAMES: LazyLock<Mutex<HashMap<PathBuf, Arc<CountryNames>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

pub fn map_marker(row: MapMarkerRow) -> MapMarkerResponseDto {
    MapMarkerResponseDto {
        id: row.id,
        lat: row.lat,
        lon: row.lon,
        city: row.city,
        state: row.state,
        country: row.country,
    }
}

pub async fn get_map_markers(
    ctx: &Ctx,
    auth: &Auth,
    options: GetMapMarkersParams,
) -> ApiResult<Vec<MapMarkerResponseDto>> {
    let user_id = auth.user.id;
    let mut user_ids = vec![user_id];
    if options.with_partners == Some(true) {
        for partner_id in repo::get_partner_ids(&ctx.db.api, user_id).await? {
            if !user_ids.contains(&partner_id) {
                user_ids.push(partner_id);
            }
        }
    }

    let album_ids = if options.with_shared_albums == Some(true) {
        repo::get_album_ids(&ctx.db.api, user_id).await?
    } else {
        Vec::new()
    };

    let search = MapMarkerSearchOptions {
        is_archived: options.is_archived,
        is_favorite: options.is_favorite,
        file_created_after: options.file_created_after.map(Into::into),
        file_created_before: options.file_created_before.map(Into::into),
    };
    let rows = repo::get_map_markers(&ctx.db.api, user_id, &user_ids, &album_ids, &search).await?;
    Ok(rows.into_iter().map(map_marker).collect())
}

pub async fn reverse_geocode(
    ctx: &Ctx,
    dto: ReverseGeocodeParams,
) -> ApiResult<Vec<MapReverseGeocodeResponseDto>> {
    let result = reverse_geocode_point(ctx, dto.lat, dto.lon).await?;
    Ok(vec![MapReverseGeocodeResponseDto {
        city: result.city,
        state: result.state,
        country: result.country,
    }])
}

pub async fn reverse_geocode_point(
    ctx: &Ctx,
    latitude: f64,
    longitude: f64,
) -> ApiResult<ReverseGeocodeResult> {
    let country_names = load_country_names(&ctx.env.resource_paths.geodata.country_info).await?;

    if let Some(place) = repo::reverse_geocode_place(&ctx.db.api, latitude, longitude).await? {
        return Ok(ReverseGeocodeResult {
            country: country_names.by_alpha2.get(&place.country_code).cloned(),
            state: place.admin1_name,
            city: Some(place.name),
        });
    }

    tracing::info!(
        target: LOG_CONTEXT,
        "Empty response from database for city reverse geocoding lat: {latitude}, lon: {longitude}. Likely cause: no nearby large populated place (500+ within {}km). Falling back to country boundaries.",
        repo::REVERSE_GEOCODE_MAX_DISTANCE / 1000.0
    );

    let Some(admin_a3) = repo::reverse_geocode_country(&ctx.db.api, latitude, longitude).await?
    else {
        tracing::info!(
            target: LOG_CONTEXT,
            "Empty response from database for natural earth country reverse geocoding lat: {latitude}, lon: {longitude}"
        );
        return Ok(ReverseGeocodeResult::default());
    };

    Ok(ReverseGeocodeResult {
        country: country_names.by_alpha3.get(&admin_a3).cloned(),
        state: None,
        city: None,
    })
}

pub async fn load_country_names(file_path: &str) -> ApiResult<Arc<CountryNames>> {
    let key = PathBuf::from(file_path);
    if let Some(names) = cached_country_names(&key) {
        return Ok(names);
    }
    let names = Arc::new(read_country_names(&key).await?);
    if let Ok(mut cache) = COUNTRY_NAMES.lock() {
        cache.insert(key, names.clone());
    }
    tracing::info!(
        target: LOG_CONTEXT,
        "Loaded {} country names from {file_path}",
        names.by_alpha2.len()
    );
    Ok(names)
}

fn cached_country_names(key: &Path) -> Option<Arc<CountryNames>> {
    COUNTRY_NAMES.lock().ok()?.get(key).cloned()
}

async fn read_country_names(file_path: &Path) -> ApiResult<CountryNames> {
    let not_found = || {
        ApiError::internal(anyhow::anyhow!(
            "Geodata file {} not found",
            file_path.display()
        ))
    };
    if !tokio::fs::try_exists(file_path).await.unwrap_or(false) {
        return Err(not_found());
    }
    let bytes = tokio::fs::read(file_path)
        .await
        .map_err(ApiError::internal)?;
    Ok(parse_country_names(&String::from_utf8_lossy(&bytes)))
}

pub fn parse_country_names(content: &str) -> CountryNames {
    let mut names = CountryNames::default();
    for line in content.lines() {
        if line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.splitn(6, '\t').take(5).collect();
        let Some(name) = fields.get(4).map(|name| name.trim()) else {
            continue;
        };
        if name.is_empty() {
            continue;
        }
        if let Some(alpha2) = fields.first().filter(|value| !value.is_empty()) {
            names
                .by_alpha2
                .insert((*alpha2).to_owned(), name.to_owned());
        }
        if let Some(alpha3) = fields.get(1).filter(|value| !value.is_empty()) {
            names
                .by_alpha3
                .insert((*alpha3).to_owned(), name.to_owned());
        }
    }
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_country_info() {
        let content = "#ISO\tISO3\tISO-Numeric\tfips\tCountry\tCapital\n\
AU\tAUS\t036\tAS\tAustralia\tCanberra\n\
US\tUSA\t840\tUS\tUnited States\tWashington\n\
XX\t\t000\t\t\t\n\
\tXKX\t0\tKV\t Kosovo \tPristina\n";
        let names = parse_country_names(content);
        assert_eq!(
            names.by_alpha2.get("AU").map(String::as_str),
            Some("Australia")
        );
        assert_eq!(
            names.by_alpha3.get("USA").map(String::as_str),
            Some("United States")
        );
        assert_eq!(
            names.by_alpha3.get("XKX").map(String::as_str),
            Some("Kosovo")
        );
        assert!(!names.by_alpha2.contains_key("XX"));
        assert!(!names.by_alpha2.contains_key(""));
        assert!(!names.by_alpha2.contains_key("#ISO"));
    }
}
