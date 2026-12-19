use std::collections::HashMap;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use serde_json::Value;

const OCEAN_ZONES: [(&str, f64, f64); 25] = [
    ("Etc/GMT-12", 172.5, 180.0),
    ("Etc/GMT-11", 157.5, 172.5),
    ("Etc/GMT-10", 142.5, 157.5),
    ("Etc/GMT-9", 127.5, 142.5),
    ("Etc/GMT-8", 112.5, 127.5),
    ("Etc/GMT-7", 97.5, 112.5),
    ("Etc/GMT-6", 82.5, 97.5),
    ("Etc/GMT-5", 67.5, 82.5),
    ("Etc/GMT-4", 52.5, 67.5),
    ("Etc/GMT-3", 37.5, 52.5),
    ("Etc/GMT-2", 22.5, 37.5),
    ("Etc/GMT-1", 7.5, 22.5),
    ("Etc/GMT", -7.5, 7.5),
    ("Etc/GMT+1", -22.5, -7.5),
    ("Etc/GMT+2", -37.5, -22.5),
    ("Etc/GMT+3", -52.5, -37.5),
    ("Etc/GMT+4", -67.5, -52.5),
    ("Etc/GMT+5", -82.5, -67.5),
    ("Etc/GMT+6", -97.5, -82.5),
    ("Etc/GMT+7", -112.5, -97.5),
    ("Etc/GMT+8", -127.5, -112.5),
    ("Etc/GMT+9", -142.5, -127.5),
    ("Etc/GMT+10", -157.5, -142.5),
    ("Etc/GMT+11", -172.5, -157.5),
    ("Etc/GMT+12", -180.0, -172.5),
];

const FEATURE_CACHE_LIMIT: usize = 512;

pub fn timezone_at_sea(lon: f64) -> Vec<String> {
    if lon == -180.0 || lon == 180.0 {
        return vec!["Etc/GMT+12".to_owned(), "Etc/GMT-12".to_owned()];
    }
    let mut zones = Vec::new();
    for (tzid, left, right) in OCEAN_ZONES {
        if left <= lon && right >= lon {
            zones.push(tzid.to_owned());
        } else if right < lon {
            break;
        }
    }
    zones
}

#[derive(Debug)]
enum Node {
    Quad(Box<[Option<Node>; 4]>),
    Leaf { pos: u64, len: usize },
    Zones(Vec<usize>),
    Empty,
}

fn parse_node(value: &Value) -> Node {
    match value {
        Value::Array(values) => Node::Zones(
            values
                .iter()
                .filter_map(|value| value.as_u64().and_then(|index| usize::try_from(index).ok()))
                .collect(),
        ),
        Value::Object(map) => {
            if let (Some(pos), Some(len)) = (
                map.get("pos").and_then(Value::as_u64),
                map.get("len").and_then(Value::as_u64),
            ) {
                return Node::Leaf {
                    pos,
                    len: usize::try_from(len).unwrap_or(0),
                };
            }
            let child = |key: &str| map.get(key).map(parse_node);
            Node::Quad(Box::new([child("a"), child("b"), child("c"), child("d")]))
        }
        _ => Node::Empty,
    }
}

type Ring = Vec<[f64; 2]>;
type Polygon = Vec<Ring>;

#[derive(Debug, Clone)]
struct Feature {
    tzid: Option<String>,
    polygons: Vec<Polygon>,
}

struct Pbf<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Pbf<'a> {
    fn read_varint(&mut self) -> Result<u64, String> {
        let mut result: u64 = 0;
        let mut shift = 0;
        loop {
            let byte = *self.buf.get(self.pos).ok_or("unexpected end of buffer")?;
            self.pos += 1;
            result |= u64::from(byte & 0x7f) << shift;
            if byte < 0x80 {
                return Ok(result);
            }
            shift += 7;
            if shift > 63 {
                return Err("varint too long".to_owned());
            }
        }
    }

    fn read_svarint(&mut self) -> Result<i64, String> {
        let value = self.read_varint()?;
        Ok(((value >> 1) as i64) ^ -((value & 1) as i64))
    }

    fn read_len(&mut self) -> Result<usize, String> {
        let len = usize::try_from(self.read_varint()?).map_err(|error| error.to_string())?;
        let end = self.pos + len;
        if end > self.buf.len() {
            return Err("length out of bounds".to_owned());
        }
        Ok(end)
    }

    fn read_string(&mut self) -> Result<String, String> {
        let end = self.read_len()?;
        let text = String::from_utf8_lossy(&self.buf[self.pos..end]).into_owned();
        self.pos = end;
        Ok(text)
    }

    fn skip(&mut self, wire_type: u64) -> Result<(), String> {
        match wire_type {
            0 => {
                self.read_varint()?;
            }
            2 => {
                self.pos = self.read_len()?;
            }
            5 => self.pos += 4,
            1 => self.pos += 8,
            other => return Err(format!("Unimplemented type: {other}")),
        }
        Ok(())
    }
}

#[derive(Debug, Clone)]
enum PropValue {
    Text(String),
    Other,
}

struct Decoder {
    keys: Vec<String>,
    values: Vec<PropValue>,
    dim: usize,
    e: f64,
    lengths: Option<Vec<u64>>,
}

impl Decoder {
    fn decode(buf: &[u8]) -> Result<Vec<Feature>, String> {
        let mut decoder = Decoder {
            keys: Vec::new(),
            values: Vec::new(),
            dim: 2,
            e: 1e6,
            lengths: None,
        };
        let mut pbf = Pbf { buf, pos: 0 };
        let mut features = Vec::new();
        while pbf.pos < buf.len() {
            let val = pbf.read_varint()?;
            let tag = val >> 3;
            let start = pbf.pos;
            match tag {
                1 => {
                    let key = pbf.read_string()?;
                    decoder.keys.push(key);
                }
                2 => decoder.dim = usize::try_from(pbf.read_varint()?).unwrap_or(2),
                3 => {
                    let exponent = pbf.read_varint()?;
                    decoder.e = 10f64.powi(i32::try_from(exponent).unwrap_or(6));
                }
                4 => {
                    let end = pbf.read_len()?;
                    while pbf.pos < end {
                        let val = pbf.read_varint()?;
                        let inner_start = pbf.pos;
                        match val >> 3 {
                            1 => features.push(decoder.read_feature(&mut pbf)?),
                            13 => {
                                let value = decoder.read_value(&mut pbf)?;
                                decoder.values.push(value);
                            }
                            15 => {
                                decoder.read_props(&mut pbf)?;
                            }
                            _ => {}
                        }
                        if pbf.pos == inner_start {
                            pbf.skip(val & 7)?;
                        }
                    }
                }
                5 => features.push(decoder.read_feature(&mut pbf)?),
                _ => {}
            }
            if pbf.pos == start {
                pbf.skip(val & 7)?;
            }
        }
        Ok(features)
    }

    fn read_value(&mut self, pbf: &mut Pbf<'_>) -> Result<PropValue, String> {
        let end = pbf.read_len()?;
        let mut value = PropValue::Other;
        while pbf.pos < end {
            let val = pbf.read_varint()?;
            match val >> 3 {
                1 => value = PropValue::Text(pbf.read_string()?),
                2 => {
                    pbf.pos += 8;
                    value = PropValue::Other;
                }
                3..=5 => {
                    pbf.read_varint()?;
                    value = PropValue::Other;
                }
                6 => {
                    pbf.read_string()?;
                    value = PropValue::Other;
                }
                _ => pbf.skip(val & 7)?,
            }
        }
        Ok(value)
    }

    fn read_props(&mut self, pbf: &mut Pbf<'_>) -> Result<Vec<(String, PropValue)>, String> {
        let end = pbf.read_len()?;
        let mut props = Vec::new();
        while pbf.pos < end {
            let key_index = usize::try_from(pbf.read_varint()?).unwrap_or(usize::MAX);
            let value_index = usize::try_from(pbf.read_varint()?).unwrap_or(usize::MAX);
            let key = self.keys.get(key_index).cloned().unwrap_or_default();
            let value = self
                .values
                .get(value_index)
                .cloned()
                .unwrap_or(PropValue::Other);
            props.push((key, value));
        }
        self.values.clear();
        Ok(props)
    }

    fn read_feature(&mut self, pbf: &mut Pbf<'_>) -> Result<Feature, String> {
        let end = pbf.read_len()?;
        let mut feature = Feature {
            tzid: None,
            polygons: Vec::new(),
        };
        while pbf.pos < end {
            let val = pbf.read_varint()?;
            let start = pbf.pos;
            match val >> 3 {
                1 => feature.polygons = self.read_geometry(pbf)?,
                11 => {
                    pbf.read_string()?;
                }
                12 => {
                    pbf.read_varint()?;
                }
                13 => {
                    let value = self.read_value(pbf)?;
                    self.values.push(value);
                }
                14 | 15 => {
                    for (key, value) in self.read_props(pbf)? {
                        if key == "tzid"
                            && let PropValue::Text(text) = value
                        {
                            feature.tzid = Some(text);
                        }
                    }
                }
                _ => {}
            }
            if pbf.pos == start {
                pbf.skip(val & 7)?;
            }
        }
        Ok(feature)
    }

    fn read_geometry(&mut self, pbf: &mut Pbf<'_>) -> Result<Vec<Polygon>, String> {
        let end = pbf.read_len()?;
        let mut geometry_type = 0u64;
        let mut polygons = Vec::new();
        while pbf.pos < end {
            let val = pbf.read_varint()?;
            let start = pbf.pos;
            match val >> 3 {
                1 => geometry_type = pbf.read_varint()?,
                2 => {
                    let packed_end = pbf.read_len()?;
                    let mut lengths = Vec::new();
                    while pbf.pos < packed_end {
                        lengths.push(pbf.read_varint()?);
                    }
                    self.lengths = Some(lengths);
                }
                3 => match geometry_type {
                    4 => polygons = vec![self.read_multi_line(pbf, true)?],
                    5 => polygons = self.read_multi_polygon(pbf)?,
                    _ => {
                        pbf.pos = pbf.read_len()?;
                    }
                },
                4 => {
                    self.read_geometry(pbf)?;
                }
                13 => {
                    let value = self.read_value(pbf)?;
                    self.values.push(value);
                }
                15 => {
                    self.read_props(pbf)?;
                }
                _ => {}
            }
            if pbf.pos == start {
                pbf.skip(val & 7)?;
            }
        }
        Ok(polygons)
    }

    fn read_line_part(
        &self,
        pbf: &mut Pbf<'_>,
        end: usize,
        len: Option<u64>,
        closed: bool,
    ) -> Result<Ring, String> {
        let mut coords: Ring = Vec::new();
        let mut prev = vec![0i64; self.dim];
        let mut count = 0u64;
        while match len {
            Some(len) => count < len,
            None => pbf.pos < end,
        } {
            let mut point = [0.0f64; 2];
            for (d, slot) in prev.iter_mut().enumerate() {
                *slot += pbf.read_svarint()?;
                if d < 2 {
                    point[d] = *slot as f64 / self.e;
                }
            }
            coords.push(point);
            count += 1;
        }
        if closed && let Some(first) = coords.first().copied() {
            coords.push(first);
        }
        Ok(coords)
    }

    fn read_multi_line(&mut self, pbf: &mut Pbf<'_>, closed: bool) -> Result<Polygon, String> {
        let end = pbf.read_len()?;
        let Some(lengths) = self.lengths.take() else {
            return Ok(vec![self.read_line_part(pbf, end, None, closed)?]);
        };
        let mut rings = Vec::new();
        for len in lengths {
            rings.push(self.read_line_part(pbf, end, Some(len), closed)?);
        }
        Ok(rings)
    }

    fn read_multi_polygon(&mut self, pbf: &mut Pbf<'_>) -> Result<Vec<Polygon>, String> {
        let end = pbf.read_len()?;
        let Some(lengths) = self.lengths.take() else {
            return Ok(vec![vec![self.read_line_part(pbf, end, None, true)?]]);
        };
        let mut polygons = Vec::new();
        let mut j = 1usize;
        let count = lengths.first().copied().unwrap_or(0);
        for _ in 0..count {
            let ring_count = usize::try_from(lengths.get(j).copied().unwrap_or(0)).unwrap_or(0);
            let mut rings = Vec::new();
            for k in 0..ring_count {
                let len = lengths.get(j + 1 + k).copied().unwrap_or(0);
                rings.push(self.read_line_part(pbf, end, Some(len), true)?);
            }
            j += ring_count + 1;
            polygons.push(rings);
        }
        Ok(polygons)
    }
}

fn orient2d_js(ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    -robust::orient2d(
        robust::Coord { x: ax, y: ay },
        robust::Coord { x: bx, y: by },
        robust::Coord { x: 0.0, y: 0.0 },
    )
}

enum PipResult {
    Inside,
    Outside,
    Boundary,
}

fn point_in_polygon(x: f64, y: f64, polygon: &Polygon) -> PipResult {
    let mut k = 0u64;
    for contour in polygon {
        let Some(first) = contour.first() else {
            continue;
        };
        let mut u1 = first[0] - x;
        let mut v1 = first[1] - y;
        for next in contour.iter().skip(1) {
            let u2 = next[0] - x;
            let v2 = next[1] - y;
            if v1 == 0.0 && v2 == 0.0 {
                if (u2 <= 0.0 && u1 >= 0.0) || (u1 <= 0.0 && u2 >= 0.0) {
                    return PipResult::Boundary;
                }
            } else if (v2 >= 0.0 && v1 <= 0.0) || (v2 <= 0.0 && v1 >= 0.0) {
                let f = orient2d_js(u1, u2, v1, v2);
                if f == 0.0 {
                    return PipResult::Boundary;
                }
                if (f > 0.0 && v2 > 0.0 && v1 <= 0.0) || (f < 0.0 && v2 <= 0.0 && v1 > 0.0) {
                    k += 1;
                }
            }
            v1 = v2;
            u1 = u2;
        }
    }
    if k.is_multiple_of(2) {
        PipResult::Outside
    } else {
        PipResult::Inside
    }
}

fn feature_contains(feature: &Feature, lon: f64, lat: f64) -> bool {
    feature
        .polygons
        .iter()
        .any(|polygon| !matches!(point_in_polygon(lon, lat, polygon), PipResult::Outside))
}

pub struct GeoTzData {
    timezones: Vec<String>,
    lookup: Node,
    features_path: PathBuf,
    cache: Mutex<HashMap<String, Arc<Vec<Feature>>>>,
}

impl std::fmt::Debug for GeoTzData {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GeoTzData")
            .field("timezones", &self.timezones.len())
            .field("features_path", &self.features_path)
            .finish()
    }
}

impl GeoTzData {
    pub fn load(folder: &Path) -> Result<Self, String> {
        let index_path = folder.join("timezones-1970.geojson.index.json");
        let features_path = folder.join("timezones-1970.geojson.geo.dat");
        let file = File::open(&index_path)
            .map_err(|error| format!("{}: {error}", index_path.display()))?;
        let index: Value = serde_json::from_reader(std::io::BufReader::new(file))
            .map_err(|error| error.to_string())?;
        if !features_path.exists() {
            return Err(format!("{} does not exist", features_path.display()));
        }
        let timezones = index
            .get("timezones")
            .and_then(Value::as_array)
            .map(|values| {
                values
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        let lookup = index.get("lookup").map_or(Node::Empty, parse_node);
        Ok(Self {
            timezones,
            lookup,
            features_path,
            cache: Mutex::new(HashMap::new()),
        })
    }

    fn load_features(
        &self,
        quad_pos: &str,
        pos: u64,
        len: usize,
    ) -> Result<Arc<Vec<Feature>>, String> {
        {
            let cache = match self.cache.lock() {
                Ok(cache) => cache,
                Err(poisoned) => poisoned.into_inner(),
            };
            if let Some(features) = cache.get(quad_pos) {
                return Ok(features.clone());
            }
        }
        let mut buf = vec![0u8; len];
        {
            use std::io::{Read, Seek, SeekFrom};
            let mut file = File::open(&self.features_path).map_err(|error| error.to_string())?;
            file.seek(SeekFrom::Start(pos))
                .map_err(|error| error.to_string())?;
            file.read_exact(&mut buf)
                .map_err(|_| format!("tried to read {len} bytes from geo.dat"))?;
        }
        let features = Arc::new(Decoder::decode(&buf)?);
        let mut cache = match self.cache.lock() {
            Ok(cache) => cache,
            Err(poisoned) => poisoned.into_inner(),
        };
        if cache.len() >= FEATURE_CACHE_LIMIT {
            cache.clear();
        }
        cache.insert(quad_pos.to_owned(), features.clone());
        Ok(features)
    }

    pub fn find(&self, lat: f64, lon: f64) -> Result<Vec<String>, String> {
        let original_lon = lon;
        if lat.is_nan() || !(-90.0..=90.0).contains(&lat) {
            return Err(format!("Invalid latitude: {lat}"));
        }
        if lon.is_nan() || !(-180.0..=180.0).contains(&lon) {
            return Err(format!("Invalid longitude: {lon}"));
        }
        if lat == 90.0 {
            return Ok(OCEAN_ZONES
                .iter()
                .map(|(tzid, _, _)| (*tzid).to_owned())
                .collect());
        }
        let lat = lat.clamp(-89.9999, 89.9999);
        let lon = lon.clamp(-179.9999, 179.9999);
        let (mut top, mut bottom, mut left, mut right) =
            (89.9999f64, -89.9999f64, -179.9999f64, 179.9999f64);
        let (mut mid_lat, mut mid_lon) = (0.0f64, 0.0f64);
        let mut quad_pos = String::new();
        let mut node = &self.lookup;
        loop {
            let (index, name) = if lat >= mid_lat && lon >= mid_lon {
                bottom = mid_lat;
                left = mid_lon;
                (0, 'a')
            } else if lat >= mid_lat && lon < mid_lon {
                bottom = mid_lat;
                right = mid_lon;
                (1, 'b')
            } else if lat < mid_lat && lon < mid_lon {
                top = mid_lat;
                right = mid_lon;
                (2, 'c')
            } else {
                top = mid_lat;
                left = mid_lon;
                (3, 'd')
            };
            let Node::Quad(children) = node else {
                return Err("Unexpected data type".to_owned());
            };
            quad_pos.push(name);
            let Some(child) = children[index].as_ref() else {
                return Ok(timezone_at_sea(original_lon));
            };
            match child {
                Node::Leaf { pos, len } if *len > 0 => {
                    let features = self.load_features(&quad_pos, *pos, *len)?;
                    let found: Vec<String> = features
                        .iter()
                        .filter(|feature| feature_contains(feature, lon, lat))
                        .map(|feature| feature.tzid.clone().unwrap_or_default())
                        .collect();
                    return Ok(if found.is_empty() {
                        timezone_at_sea(original_lon)
                    } else {
                        found
                    });
                }
                Node::Zones(indexes) if !indexes.is_empty() => {
                    return Ok(indexes
                        .iter()
                        .map(|index| self.timezones.get(*index).cloned().unwrap_or_default())
                        .collect());
                }
                Node::Quad(_) => {}
                Node::Leaf { .. } | Node::Zones(_) | Node::Empty => {
                    return Err("Unexpected data type".to_owned());
                }
            }
            node = child;
            mid_lat = (top + bottom) / 2.0;
            mid_lon = (left + right) / 2.0;
        }
    }
}

static DATA: OnceLock<Option<Arc<GeoTzData>>> = OnceLock::new();

pub fn data_folder(build_geodata_cities: &str) -> PathBuf {
    if let Ok(path) = std::env::var("GEO_TZ_DATA_PATH")
        && !path.is_empty()
    {
        return PathBuf::from(path);
    }
    Path::new(build_geodata_cities)
        .parent()
        .and_then(Path::parent)
        .map_or_else(
            || PathBuf::from("/build/geo-tz"),
            |build| build.join("geo-tz"),
        )
}

pub fn init(folder: &Path) -> Option<Arc<GeoTzData>> {
    DATA.get_or_init(|| match GeoTzData::load(folder) {
        Ok(data) => Some(Arc::new(data)),
        Err(error) => {
            tracing::warn!(target: "MetadataRepository", "Unable to load geo-tz data, timezones will not be derived from GPS coordinates without GeolocationTimeZone: {error}");
            None
        }
    })
    .clone()
}

pub fn get() -> Option<Arc<GeoTzData>> {
    DATA.get().cloned().flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data() -> Option<GeoTzData> {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.build/geo-tz");
        GeoTzData::load(&folder).ok()
    }

    #[test]
    fn finds_ocean_zones() {
        assert_eq!(timezone_at_sea(-30.0), vec!["Etc/GMT+2".to_owned()]);
        assert_eq!(
            timezone_at_sea(7.5),
            vec!["Etc/GMT-1".to_owned(), "Etc/GMT".to_owned()]
        );
    }

    #[test]
    fn finds_land_zones() {
        let Some(data) = data() else {
            return;
        };
        let find = |lat: f64, lon: f64| data.find(lat, lon).unwrap_or_default();
        assert_eq!(find(40.7128, -74.006), vec!["America/New_York".to_owned()]);
        assert_eq!(find(48.8566, 2.3522), vec!["Europe/Paris".to_owned()]);
        assert_eq!(
            find(-33.8688, 151.2093),
            vec!["Australia/Sydney".to_owned()]
        );
        assert_eq!(find(35.6762, 139.6503), vec!["Asia/Tokyo".to_owned()]);
        assert_eq!(find(0.0, -30.0), vec!["Etc/GMT+2".to_owned()]);
        assert_eq!(find(27.7172, 85.324), vec!["Asia/Kathmandu".to_owned()]);
    }
}
