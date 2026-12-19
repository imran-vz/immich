use immich_core::enums::{LogFormat, LogLevel};
use immich_core::logging::{self, LogOptions};

#[test]
fn reload_handle_changes_level_at_runtime() {
    let handle = logging::init(&LogOptions {
        level: Some(LogLevel::Log),
        format: LogFormat::Console,
        color: false,
    });
    let Ok(handle) = handle else {
        panic!("init failed")
    };
    assert_eq!(handle.level(), Some(LogLevel::Log));
    assert!(!handle.is_level_enabled(LogLevel::Debug));
    assert!(!tracing::enabled!(target: "immich_core::test", tracing::Level::DEBUG));

    assert!(handle.set_level(Some(LogLevel::Verbose)).is_ok());
    assert_eq!(handle.level(), Some(LogLevel::Verbose));
    assert!(tracing::enabled!(target: "immich_core::test", tracing::Level::TRACE));
    assert!(!tracing::enabled!(target: "hyper::proto", tracing::Level::DEBUG));
    tracing::info!(target: "DatabaseService", "visible at verbose");

    assert!(handle.set_level(Some(LogLevel::Fatal)).is_ok());
    assert!(!tracing::enabled!(target: "immich_core::test", tracing::Level::ERROR));
    immich_core::fatal!(target: "DatabaseService", "fatal is still visible");

    assert!(handle.set_level(None).is_ok());
    assert_eq!(handle.effective_level(), LogLevel::Fatal);
    assert!(!handle.is_level_enabled(LogLevel::Fatal));
}
