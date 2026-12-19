use std::fmt::Write as _;
use std::path::PathBuf;

#[path = "build_telemetry.rs"]
mod build_telemetry;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?);
    build_telemetry::generate(&manifest_dir, &PathBuf::from(std::env::var("OUT_DIR")?))?;
    let migrations_dir = manifest_dir.join("migrations_rs");
    println!("cargo:rerun-if-changed={}", migrations_dir.display());

    let mut entries: Vec<PathBuf> = std::fs::read_dir(&migrations_dir)?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "sql"))
        .collect();
    entries.sort();

    let mut source = String::from("pub const RS_MIGRATIONS: &[(&str, &str)] = &[\n");
    for path in entries {
        println!("cargo:rerun-if-changed={}", path.display());
        let name = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .ok_or_else(|| format!("invalid migration file name: {}", path.display()))?;
        writeln!(
            source,
            "    ({name:?}, include_str!({:?})),",
            path.display().to_string()
        )?;
    }
    source.push_str("];\n");

    let out = PathBuf::from(std::env::var("OUT_DIR")?).join("rs_migrations.rs");
    std::fs::write(out, source)?;
    Ok(())
}
