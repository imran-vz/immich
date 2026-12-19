use std::future::Future;
use std::time::Instant;

use immich_core::enums::ImmichTelemetry;
use immich_core::telemetry::{self, Process};

const JOBS_THREAD_PREFIX: &str = "immich-jobs";

fn process() -> Process {
    match std::thread::current().name() {
        Some(name) if name.starts_with(JOBS_THREAD_PREFIX) => Process::Microservices,
        _ => Process::Api,
    }
}

fn record(class_name: &str, method: &str, start: Instant) {
    telemetry::record_repository_duration(
        process(),
        class_name,
        method,
        start.elapsed().as_secs_f64() * 1000.0,
    );
}

pub async fn timed<T>(class_name: &str, method: &str, future: impl Future<Output = T>) -> T {
    if !telemetry::is_enabled(ImmichTelemetry::Repo) {
        return future.await;
    }
    let start = Instant::now();
    let output = future.await;
    record(class_name, method, start);
    output
}

pub async fn timed_result<T, E>(
    class_name: &str,
    method: &str,
    future: impl Future<Output = Result<T, E>>,
) -> Result<T, E> {
    if !telemetry::is_enabled(ImmichTelemetry::Repo) {
        return future.await;
    }
    let start = Instant::now();
    let output = future.await;
    if output.is_ok() {
        record(class_name, method, start);
    }
    output
}
