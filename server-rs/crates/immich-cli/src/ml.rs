use std::process::ExitCode;

use immich_core::enums::{LogFormat, LogLevel};
use immich_core::logging::{self, LogOptions};
use immich_ml::Settings;

fn log_level(level: &str) -> LogLevel {
    match level.trim().to_ascii_lowercase().as_str() {
        "trace" | "verbose" => LogLevel::Verbose,
        "debug" => LogLevel::Debug,
        "warn" | "warning" => LogLevel::Warn,
        "error" => LogLevel::Error,
        "critical" | "fatal" => LogLevel::Fatal,
        _ => LogLevel::Log,
    }
}

pub async fn run(exit_on_stdin_close: bool) -> ExitCode {
    let settings = match Settings::from_process() {
        Ok(settings) => settings,
        Err(error) => {
            eprintln!(
                "Invalid machine learning setting {}: {}",
                error.name, error.message
            );
            return ExitCode::FAILURE;
        }
    };
    logging::set_app_name("ml");
    if let Err(error) = logging::init(&LogOptions {
        level: Some(log_level(&settings.log_level)),
        format: LogFormat::Console,
        color: !settings.no_color,
    }) {
        eprintln!("Failed to initialise logging: {error}");
    }
    let options = immich_ml::server::ServeOptions {
        exit_on_stdin_close,
    };
    match immich_ml::server::serve(settings, options).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error:#}");
            tracing::error!(target: "MachineLearning", "{error:#}");
            ExitCode::FAILURE
        }
    }
}
