use std::path::PathBuf;

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default());
    let spec = manifest.join("../../../open-api/immich-openapi-specs.json");
    println!("cargo::rerun-if-changed={}", spec.display());
    let version = std::fs::read_to_string(&spec)
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .and_then(|value| {
            value
                .pointer("/info/version")
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned)
        })
        .unwrap_or_else(|| "0.0.0".to_owned());
    println!("cargo::rustc-env=IMMICH_SERVER_VERSION={version}");
}
