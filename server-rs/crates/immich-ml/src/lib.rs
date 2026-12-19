pub mod cache;
pub mod clip;
pub mod config;
pub mod constants;
pub mod download;
pub mod face;
pub mod geometry;
pub mod image;
pub mod json;
pub mod model;
pub mod numeric;
pub mod ocr;
pub mod schemas;
pub mod server;
pub mod session;

pub use config::Settings;

pub async fn run() -> anyhow::Result<()> {
    let settings = Settings::from_process()
        .map_err(|error| anyhow::anyhow!("{}: {}", error.name, error.message))?;
    server::serve(settings, server::ServeOptions::default()).await
}
