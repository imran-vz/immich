use std::fmt::Write as _;
use std::net::{Ipv4Addr, Ipv6Addr};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::Instant;

use axum::Router;
use axum::http::header::CONTENT_TYPE;
use axum::response::IntoResponse;
use tokio::net::TcpListener;

use crate::enums::ImmichTelemetry;
use crate::env::TelemetryEnv;

const LOG_TARGET: &str = "Telemetry";
const SERVICE_NAME: &str = "immich";
const NESTJS_SCOPE: &[(&str, &str)] = &[("otel_scope_name", "nestjs-otel")];
const HOST_SCOPE: &[(&str, &str)] = &[
    ("otel_scope_name", "host-metrics"),
    ("otel_scope_version", "0.38.3"),
];
const NO_REGISTERED_METRICS: &str = "# no registered metrics";
const DESCRIPTION_MISSING: &str = "description missing";
const USERS_TOTAL: &str = "immich.users.total";
const CLOCK_TICK_MS: f64 = 10.0;
const MILLISECOND: f64 = 1.0 / 1e3;
const MICROSECOND: f64 = 1.0 / 1e6;

pub const HISTOGRAM_BOUNDARIES: [f64; 21] = [
    0.1, 0.25, 0.5, 0.75, 1.0, 2.5, 5.0, 7.5, 10.0, 25.0, 50.0, 75.0, 100.0, 250.0, 500.0, 750.0,
    1000.0, 2500.0, 5000.0, 7500.0, 10_000.0,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Process {
    Api,
    Microservices,
}

impl Process {
    fn executable_name(self) -> &'static str {
        match self {
            Process::Api => "immich-api",
            Process::Microservices => "immich",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Counter,
    Gauge,
    Histogram,
}

impl Kind {
    fn prometheus_type(self) -> &'static str {
        match self {
            Kind::Counter => "counter",
            Kind::Gauge => "gauge",
            Kind::Histogram => "histogram",
        }
    }
}

#[derive(Debug, Clone)]
enum Data {
    Sum(f64),
    Histogram {
        count: u64,
        sum: f64,
        counts: [u64; HISTOGRAM_BOUNDARIES.len() + 1],
    },
}

#[derive(Debug, Clone)]
struct Instrument {
    name: String,
    kind: Kind,
    help: Option<String>,
    unit: Option<String>,
    data: Data,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct CpuTimes {
    user: f64,
    nice: f64,
    system: f64,
    idle: f64,
    irq: f64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct ProcessCpu {
    user_us: f64,
    system_us: f64,
}

#[derive(Debug, Clone, PartialEq)]
struct NetworkStats {
    iface: String,
    rx_bytes: f64,
    rx_dropped: f64,
    rx_errors: f64,
    tx_bytes: f64,
    tx_dropped: f64,
    tx_errors: f64,
}

#[derive(Debug)]
struct HostState {
    os_time: Instant,
    cpus: Vec<CpuTimes>,
    process_time: Instant,
    process_cpu: ProcessCpu,
}

impl HostState {
    fn new() -> Self {
        let now = Instant::now();
        Self {
            os_time: now,
            cpus: host::cpu_times().unwrap_or_default(),
            process_time: now,
            process_cpu: host::process_cpu().unwrap_or_default(),
        }
    }
}

#[derive(Debug)]
struct Registry {
    process: Process,
    instance_id: String,
    instruments: Mutex<Vec<Instrument>>,
    host: Mutex<HostState>,
}

impl Registry {
    fn new(process: Process) -> Self {
        Self {
            process,
            instance_id: uuid::Uuid::new_v4().to_string(),
            instruments: Mutex::new(Vec::new()),
            host: Mutex::new(HostState::new()),
        }
    }

    fn instruments(&self) -> MutexGuard<'_, Vec<Instrument>> {
        self.instruments
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn add(&self, name: &str, kind: Kind, value: f64) {
        let mut instruments = self.instruments();
        if let Some(instrument) = instruments
            .iter_mut()
            .find(|instrument| instrument.name == name && instrument.kind == kind)
        {
            if let Data::Sum(total) = &mut instrument.data {
                *total += value;
            }
            return;
        }
        instruments.push(Instrument {
            name: name.to_owned(),
            kind,
            help: None,
            unit: None,
            data: Data::Sum(value),
        });
    }

    fn set_gauge(&self, name: &str, value: f64) {
        let mut instruments = self.instruments();
        instruments
            .retain(|instrument| !(instrument.name == name && instrument.kind == Kind::Gauge));
        instruments.push(Instrument {
            name: name.to_owned(),
            kind: Kind::Gauge,
            help: None,
            unit: None,
            data: Data::Sum(value),
        });
    }

    fn record(&self, name: &str, help: &str, unit: &str, value: f64) {
        let bucket = HISTOGRAM_BOUNDARIES
            .iter()
            .position(|boundary| value <= *boundary)
            .unwrap_or(HISTOGRAM_BOUNDARIES.len());
        let mut instruments = self.instruments();
        let index = match instruments
            .iter()
            .position(|instrument| instrument.name == name && instrument.kind == Kind::Histogram)
        {
            Some(index) => index,
            None => {
                instruments.push(Instrument {
                    name: name.to_owned(),
                    kind: Kind::Histogram,
                    help: Some(help.to_owned()),
                    unit: Some(unit.to_owned()),
                    data: Data::Histogram {
                        count: 0,
                        sum: 0.0,
                        counts: [0; HISTOGRAM_BOUNDARIES.len() + 1],
                    },
                });
                instruments.len() - 1
            }
        };
        if let Some(Instrument {
            data: Data::Histogram { count, sum, counts },
            ..
        }) = instruments.get_mut(index)
        {
            *count += 1;
            *sum += value;
            if let Some(slot) = counts.get_mut(bucket) {
                *slot += 1;
            }
        }
    }
}

#[derive(Debug)]
struct Telemetry {
    metrics: Vec<ImmichTelemetry>,
    version: String,
    api: Registry,
    microservices: Registry,
}

impl Telemetry {
    fn registry(&self, process: Process) -> &Registry {
        match process {
            Process::Api => &self.api,
            Process::Microservices => &self.microservices,
        }
    }

    fn enabled(&self, group: ImmichTelemetry) -> bool {
        self.metrics.contains(&group)
    }
}

static TELEMETRY: OnceLock<Telemetry> = OnceLock::new();

pub fn init(env: &TelemetryEnv, version: &str) -> bool {
    if env.metrics.is_empty() {
        return false;
    }
    TELEMETRY.get_or_init(|| Telemetry {
        metrics: env.metrics.clone(),
        version: version.to_owned(),
        api: Registry::new(Process::Api),
        microservices: Registry::new(Process::Microservices),
    });
    true
}

pub fn is_enabled(group: ImmichTelemetry) -> bool {
    TELEMETRY
        .get()
        .is_some_and(|telemetry| telemetry.enabled(group))
}

fn with_group(process: Process, group: ImmichTelemetry, apply: impl FnOnce(&Registry)) {
    if let Some(telemetry) = TELEMETRY.get().filter(|telemetry| telemetry.enabled(group)) {
        apply(telemetry.registry(process));
    }
}

pub fn add_to_counter(process: Process, group: ImmichTelemetry, name: &str, value: f64) {
    with_group(process, group, |registry| {
        registry.add(name, Kind::Counter, value)
    });
}

pub fn add_to_gauge(process: Process, group: ImmichTelemetry, name: &str, value: f64) {
    with_group(process, group, |registry| {
        registry.add(name, Kind::Gauge, value)
    });
}

pub fn add_to_histogram(
    process: Process,
    group: ImmichTelemetry,
    name: &str,
    help: &str,
    unit: &str,
    value: f64,
) {
    with_group(process, group, |registry| {
        registry.record(name, help, unit, value)
    });
}

pub fn record_repository_duration(
    process: Process,
    class_name: &str,
    method: &str,
    elapsed_ms: f64,
) {
    let (name, help) = repository_metric(class_name, method);
    add_to_histogram(
        process,
        ImmichTelemetry::Repo,
        &name,
        &help,
        "ms",
        elapsed_ms,
    );
}

pub fn repository_metric(class_name: &str, method: &str) -> (String, String) {
    let property = snake_case(method);
    let words = words(class_name);
    let mut class_snake = String::new();
    for (index, word) in words.iter().enumerate() {
        if index > 0 {
            let lower = word.to_lowercase();
            let is_suffix = matches!(
                lower.as_str(),
                "repository" | "controller" | "provider" | "service" | "module"
            );
            class_snake.push(if is_suffix { '.' } else { '_' });
        }
        class_snake.push_str(&word.to_lowercase());
    }
    let start_case = words
        .iter()
        .map(|word| {
            let mut chars = word.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_uppercase().chain(chars).collect()
            })
        })
        .collect::<Vec<_>>()
        .join(" ");
    (
        format!("immich.{class_snake}.{property}.duration"),
        format!(
            "The elapsed time in ms for the {start_case} to {}",
            property.to_lowercase()
        ),
    )
}

pub fn on_users_bootstrap(count: i64) {
    with_group(Process::Api, ImmichTelemetry::Api, |registry| {
        registry.set_gauge(USERS_TOTAL, count as f64);
    });
}

pub fn on_user_create() {
    add_to_gauge(Process::Api, ImmichTelemetry::Api, USERS_TOTAL, 1.0);
}

pub fn on_user_trash() {
    add_to_gauge(Process::Api, ImmichTelemetry::Api, USERS_TOTAL, -1.0);
}

pub fn on_user_restore() {
    add_to_gauge(Process::Api, ImmichTelemetry::Api, USERS_TOTAL, 1.0);
}

pub fn on_job_start(queue: &str) {
    let metric = format!("immich.queues.{}.active", snake_case(queue));
    add_to_gauge(Process::Microservices, ImmichTelemetry::Job, &metric, 1.0);
}

pub fn on_job_success(job_name: &str, status: &str) {
    if !matches!(status, "success" | "failed" | "skipped") {
        return;
    }
    let metric = format!("immich.jobs.{}.{status}", snake_case(job_name));
    add_to_counter(Process::Microservices, ImmichTelemetry::Job, &metric, 1.0);
}

pub fn on_job_error(job_name: &str) {
    let metric = format!("immich.jobs.{}.failed", snake_case(job_name));
    add_to_counter(Process::Microservices, ImmichTelemetry::Job, &metric, 1.0);
}

pub fn on_job_complete(queue: &str) {
    let queue = snake_case(queue);
    add_to_gauge(
        Process::Microservices,
        ImmichTelemetry::Job,
        &format!("immich.queues.{queue}.active"),
        -1.0,
    );
    add_to_counter(
        Process::Microservices,
        ImmichTelemetry::Job,
        &format!("immich.queues.{queue}.completed"),
        1.0,
    );
}

pub fn on_queue_start(queue: &str) {
    let metric = format!("immich.queues.{}.started", snake_case(queue));
    add_to_counter(Process::Api, ImmichTelemetry::Job, &metric, 1.0);
}

fn words(input: &str) -> Vec<String> {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Class {
        Upper,
        Lower,
        Digit,
    }
    let classify = |c: char| {
        if c.is_ascii_digit() {
            Some(Class::Digit)
        } else if c.is_uppercase() {
            Some(Class::Upper)
        } else if c.is_alphabetic() {
            Some(Class::Lower)
        } else {
            None
        }
    };
    let mut result = Vec::new();
    for chunk in input.split(|c: char| classify(c).is_none()) {
        let chars: Vec<char> = chunk.chars().collect();
        let mut current = String::new();
        for (index, &c) in chars.iter().enumerate() {
            let class = classify(c);
            let previous = index
                .checked_sub(1)
                .and_then(|i| chars.get(i))
                .and_then(|&p| classify(p));
            let next = chars.get(index + 1).and_then(|&n| classify(n));
            let boundary = match (previous, class) {
                (None, _) => false,
                (Some(Class::Digit), Some(Class::Digit)) => false,
                (Some(Class::Digit), _) | (_, Some(Class::Digit)) => true,
                (Some(Class::Lower), Some(Class::Upper)) => true,
                (Some(Class::Upper), Some(Class::Upper)) => next == Some(Class::Lower),
                _ => false,
            };
            if boundary && !current.is_empty() {
                result.push(std::mem::take(&mut current));
            }
            current.push(c);
        }
        if !current.is_empty() {
            result.push(current);
        }
    }
    result
}

pub fn snake_case(input: &str) -> String {
    words(input)
        .iter()
        .map(|word| word.to_lowercase())
        .collect::<Vec<_>>()
        .join("_")
}

fn sanitize_name(name: &str) -> String {
    let mut sanitized = String::with_capacity(name.len());
    for c in name.chars() {
        let c = if c.is_ascii_alphanumeric() || c == '_' {
            c
        } else {
            '_'
        };
        if c == '_' && sanitized.ends_with('_') {
            continue;
        }
        sanitized.push(c);
    }
    if sanitized.starts_with(|c: char| c.is_ascii_digit()) {
        sanitized.insert(0, '_');
    }
    sanitized
}

fn prometheus_name(name: &str, kind: Kind) -> String {
    let name = sanitize_name(name);
    if kind == Kind::Counter && !name.ends_with("_total") {
        format!("{name}_total")
    } else {
        name
    }
}

fn escape(value: &str) -> String {
    value.replace('\\', "\\\\").replace('\n', "\\n")
}

fn escape_label(value: &str) -> String {
    escape(value).replace('"', "\\\"")
}

fn value_string(value: f64) -> String {
    if value == f64::INFINITY {
        "+Inf".to_owned()
    } else if value == f64::NEG_INFINITY {
        "-Inf".to_owned()
    } else {
        immich_openapi::js::number_to_string(value)
    }
}

fn sample(
    out: &mut String,
    name: &str,
    labels: &[(&str, String)],
    scope: &[(&str, &str)],
    value: f64,
) {
    out.push_str(name);
    let mut first = true;
    let pairs = labels
        .iter()
        .map(|(key, value)| (*key, value.as_str()))
        .chain(scope.iter().copied());
    for (key, label) in pairs {
        out.push(if first { '{' } else { ',' });
        first = false;
        let _ = write!(out, "{}=\"{}\"", sanitize_name(key), escape_label(label));
    }
    if !first {
        out.push('}');
    }
    let _ = writeln!(out, " {}", value_string(value));
}

struct Family<'a> {
    name: String,
    help: &'a str,
    unit: Option<&'a str>,
    kind: Kind,
    points: Vec<(Vec<(&'static str, String)>, f64)>,
}

fn header(out: &mut String, name: &str, help: &str, unit: Option<&str>, kind: Kind) {
    let _ = writeln!(out, "# HELP {name} {}", escape(help));
    if let Some(unit) = unit.filter(|unit| !unit.is_empty()) {
        let _ = writeln!(out, "# UNIT {name} {}", escape(unit));
    }
    let _ = writeln!(out, "# TYPE {name} {}", kind.prometheus_type());
}

fn push_block(out: &mut String, block: &str) {
    out.push_str(block.trim());
    out.push('\n');
}

fn serialize_family(out: &mut String, family: &Family<'_>, scope: &[(&str, &str)]) {
    let mut block = String::new();
    header(
        &mut block,
        &family.name,
        family.help,
        family.unit,
        family.kind,
    );
    for (labels, value) in &family.points {
        sample(&mut block, &family.name, labels, scope, *value);
    }
    push_block(out, &block);
}

fn serialize_instrument(out: &mut String, instrument: &Instrument) {
    let name = prometheus_name(&instrument.name, instrument.kind);
    let help = instrument.help.as_deref().unwrap_or(DESCRIPTION_MISSING);
    let mut block = String::new();
    header(
        &mut block,
        &name,
        help,
        instrument.unit.as_deref(),
        instrument.kind,
    );
    match &instrument.data {
        Data::Sum(value) => sample(&mut block, &name, &[], NESTJS_SCOPE, *value),
        Data::Histogram { count, sum, counts } => {
            sample(
                &mut block,
                &format!("{name}_count"),
                &[],
                NESTJS_SCOPE,
                *count as f64,
            );
            sample(&mut block, &format!("{name}_sum"), &[], NESTJS_SCOPE, *sum);
            let mut cumulative = 0u64;
            for (index, bucket) in counts.iter().enumerate() {
                cumulative += bucket;
                let le = HISTOGRAM_BOUNDARIES
                    .get(index)
                    .map_or_else(|| "+Inf".to_owned(), |boundary| value_string(*boundary));
                let scope: Vec<(&str, &str)> = NESTJS_SCOPE
                    .iter()
                    .copied()
                    .chain(std::iter::once(("le", le.as_str())))
                    .collect();
                sample(
                    &mut block,
                    &format!("{name}_bucket"),
                    &[],
                    &scope,
                    cumulative as f64,
                );
            }
        }
    }
    push_block(out, &block);
}

fn resource(telemetry: &Telemetry, registry: &Registry) -> Vec<(&'static str, String)> {
    let args: Vec<String> = std::env::args().collect();
    let mut labels = vec![("os_type", host::os_type().to_owned())];
    if let Some(version) = host::os_version() {
        labels.push(("os_version", version));
    }
    if let Some(name) = host::host_name() {
        labels.push(("host_name", name));
    }
    labels.push(("host_arch", host::arch().to_owned()));
    labels.push(("process_pid", std::process::id().to_string()));
    labels.push((
        "process_executable_name",
        registry.process.executable_name().to_owned(),
    ));
    if let Ok(path) = std::env::current_exe() {
        labels.push((
            "process_executable_path",
            path.to_string_lossy().into_owned(),
        ));
    }
    labels.push((
        "process_command_args",
        serde_json::to_string(&args).unwrap_or_default(),
    ));
    labels.push(("process_runtime_name", "rust".to_owned()));
    labels.push(("process_runtime_description", "Rust".to_owned()));
    if let Some(command) = args.first() {
        labels.push(("process_command", command.clone()));
    }
    if let Some(owner) = host::process_owner() {
        labels.push(("process_owner", owner));
    }
    labels.push(("service_instance_id", registry.instance_id.clone()));
    labels.push(("service_name", SERVICE_NAME.to_owned()));
    labels.push(("service_version", telemetry.version.clone()));
    labels
}

fn host_families(registry: &Registry) -> Vec<Family<'static>> {
    let mut state = registry.host.lock().unwrap_or_else(PoisonError::into_inner);
    let mut cpu_time = Vec::new();
    let mut cpu_utilization = Vec::new();
    let mut cpu_count = state.cpus.len();
    if let Some(cpus) = host::cpu_times() {
        let now = Instant::now();
        let elapsed = now.duration_since(state.os_time).as_secs_f64() * 1000.0;
        for (number, current) in cpus.iter().enumerate() {
            let previous = state.cpus.get(number).copied().unwrap_or_default();
            let states = [
                ("user", current.user, previous.user),
                ("system", current.system, previous.system),
                ("idle", current.idle, previous.idle),
                ("interrupt", current.irq, previous.irq),
                ("nice", current.nice, previous.nice),
            ];
            for (name, value, _) in states {
                cpu_time.push((
                    vec![
                        ("system.cpu.state", name.to_owned()),
                        ("system.cpu.logical_number", number.to_string()),
                    ],
                    value * MILLISECOND,
                ));
            }
            for (name, value, before) in states {
                cpu_utilization.push((
                    vec![
                        ("system.cpu.state", name.to_owned()),
                        ("system.cpu.logical_number", number.to_string()),
                    ],
                    (value - before) / elapsed,
                ));
            }
        }
        cpu_count = cpus.len();
        state.os_time = now;
        state.cpus = cpus;
    }

    let mut memory_usage = Vec::new();
    let mut memory_utilization = Vec::new();
    if let Some((total, free)) = host::memory() {
        let used = total - free;
        memory_usage.push((vec![("system.memory.state", "used".to_owned())], used));
        memory_usage.push((vec![("system.memory.state", "free".to_owned())], free));
        memory_utilization.push((
            vec![("system.memory.state", "used".to_owned())],
            used / total,
        ));
        memory_utilization.push((
            vec![("system.memory.state", "free".to_owned())],
            free / total,
        ));
    }

    let mut process_cpu_time = Vec::new();
    let mut process_cpu_utilization = Vec::new();
    if let Some(current) = host::process_cpu() {
        let now = Instant::now();
        let elapsed_us = now.duration_since(state.process_time).as_secs_f64() * 1_000_000.0;
        let cpus_elapsed = elapsed_us * cpu_count as f64;
        let previous = state.process_cpu;
        process_cpu_time.push((
            vec![("process.cpu.state", "user".to_owned())],
            current.user_us * MICROSECOND,
        ));
        process_cpu_time.push((
            vec![("process.cpu.state", "system".to_owned())],
            current.system_us * MICROSECOND,
        ));
        process_cpu_utilization.push((
            vec![("process.cpu.state", "user".to_owned())],
            (current.user_us - previous.user_us) / cpus_elapsed,
        ));
        process_cpu_utilization.push((
            vec![("process.cpu.state", "system".to_owned())],
            (current.system_us - previous.system_us) / cpus_elapsed,
        ));
        state.process_time = now;
        state.process_cpu = current;
    }
    drop(state);

    let mut process_memory = Vec::new();
    if let Some(rss) = host::process_rss() {
        process_memory.push((Vec::new(), rss));
    }

    let mut network_dropped = Vec::new();
    let mut network_errors = Vec::new();
    let mut network_io = Vec::new();
    for stats in host::network() {
        let labels = |direction: &str| {
            vec![
                ("system.device", stats.iface.clone()),
                ("network.io.direction", direction.to_owned()),
            ]
        };
        network_dropped.push((labels("receive"), stats.rx_dropped));
        network_dropped.push((labels("transmit"), stats.tx_dropped));
        network_errors.push((labels("receive"), stats.rx_errors));
        network_errors.push((labels("transmit"), stats.tx_errors));
        network_io.push((labels("receive"), stats.rx_bytes));
        network_io.push((labels("transmit"), stats.tx_bytes));
    }

    let family =
        |name: &str, help: &'static str, unit: Option<&'static str>, kind: Kind, points| Family {
            name: prometheus_name(name, kind),
            help,
            unit,
            kind,
            points,
        };
    vec![
        family(
            "system.cpu.time",
            "Cpu time in seconds",
            Some("s"),
            Kind::Counter,
            cpu_time,
        ),
        family(
            "system.cpu.utilization",
            "Cpu usage time 0-1",
            None,
            Kind::Gauge,
            cpu_utilization,
        ),
        family(
            "system.memory.usage",
            "Memory usage in bytes",
            None,
            Kind::Gauge,
            memory_usage,
        ),
        family(
            "system.memory.utilization",
            "Memory usage 0-1",
            None,
            Kind::Gauge,
            memory_utilization,
        ),
        family(
            "system.network.dropped",
            "Network dropped packets",
            None,
            Kind::Counter,
            network_dropped,
        ),
        family(
            "system.network.errors",
            "Network errors counter",
            None,
            Kind::Counter,
            network_errors,
        ),
        family(
            "system.network.io",
            "Network transmit and received bytes",
            None,
            Kind::Counter,
            network_io,
        ),
        family(
            "process.cpu.time",
            "Process Cpu time in seconds",
            Some("s"),
            Kind::Counter,
            process_cpu_time,
        ),
        family(
            "process.cpu.utilization",
            "Process Cpu usage time 0-1",
            None,
            Kind::Gauge,
            process_cpu_utilization,
        ),
        family(
            "process.memory.usage",
            "Process Memory usage in bytes",
            None,
            Kind::Gauge,
            process_memory,
        ),
    ]
    .into_iter()
    .filter(|family| !family.points.is_empty())
    .collect()
}

fn render(telemetry: &Telemetry, registry: &Registry) -> String {
    let mut out = String::new();
    header(
        &mut out,
        "target_info",
        "Target metadata",
        None,
        Kind::Gauge,
    );
    let mut target = String::new();
    sample(
        &mut target,
        "target_info",
        &resource(telemetry, registry),
        &[],
        1.0,
    );
    push_block(&mut out, &target);

    let mut body = String::new();
    let instruments = registry.instruments().clone();
    for instrument in &instruments {
        serialize_instrument(&mut body, instrument);
    }
    if telemetry.enabled(ImmichTelemetry::Host) {
        for family in host_families(registry) {
            serialize_family(&mut body, &family, HOST_SCOPE);
        }
    }
    if body.is_empty() {
        body.push_str(NO_REGISTERED_METRICS);
    }
    out.push_str(&body);
    out
}

pub fn scrape(process: Process) -> Option<String> {
    let telemetry = TELEMETRY.get()?;
    Some(render(telemetry, telemetry.registry(process)))
}

async fn bind(host: Option<&str>, port: u16) -> std::io::Result<TcpListener> {
    if let Some(host) = host.filter(|host| !host.is_empty()) {
        return TcpListener::bind((host, port)).await;
    }
    match TcpListener::bind((Ipv6Addr::UNSPECIFIED, port)).await {
        Ok(listener) => Ok(listener),
        Err(_) => TcpListener::bind((Ipv4Addr::UNSPECIFIED, port)).await,
    }
}

pub fn start_server(process: Process, host: Option<String>, port: u16) {
    if TELEMETRY.get().is_none() {
        return;
    }
    tokio::spawn(async move {
        let listener = match bind(host.as_deref(), port).await {
            Ok(listener) => listener,
            Err(error) => {
                tracing::error!(target: LOG_TARGET, "Failed to start metrics server: {error}");
                return;
            }
        };
        let app = Router::new().fallback(move || async move {
            let body = scrape(process).unwrap_or_else(|| NO_REGISTERED_METRICS.to_owned());
            ([(CONTENT_TYPE, "text/plain")], body).into_response()
        });
        if let Err(error) = axum::serve(listener, app).await {
            tracing::error!(target: LOG_TARGET, "Failed to start metrics server: {error}");
        }
    });
}

mod host {
    use super::{CLOCK_TICK_MS, CpuTimes, NetworkStats, ProcessCpu};

    pub fn os_type() -> &'static str {
        match std::env::consts::OS {
            "macos" => "darwin",
            other => other,
        }
    }

    pub fn arch() -> &'static str {
        match std::env::consts::ARCH {
            "aarch64" => "arm64",
            "x86_64" => "amd64",
            "x86" => "x86",
            "arm" => "arm32",
            "powerpc64" => "ppc64",
            other => other,
        }
    }

    fn read(path: &str) -> Option<String> {
        std::fs::read_to_string(path).ok()
    }

    pub fn os_version() -> Option<String> {
        read("/proc/sys/kernel/osrelease").map(|value| value.trim().to_owned())
    }

    pub fn host_name() -> Option<String> {
        read("/proc/sys/kernel/hostname")
            .map(|value| value.trim().to_owned())
            .or_else(|| std::env::var("HOSTNAME").ok())
            .filter(|value| !value.is_empty())
    }

    pub fn process_owner() -> Option<String> {
        let uid = read("/proc/self/status").and_then(|status| parse_uid(&status));
        if let (Some(uid), Some(passwd)) = (uid, read("/etc/passwd"))
            && let Some(name) = parse_passwd(&passwd, &uid)
        {
            return Some(name);
        }
        std::env::var("USER")
            .or_else(|_| std::env::var("LOGNAME"))
            .ok()
            .filter(|value| !value.is_empty())
    }

    pub fn parse_uid(status: &str) -> Option<String> {
        status
            .lines()
            .find_map(|line| line.strip_prefix("Uid:"))
            .and_then(|rest| rest.split_whitespace().next())
            .map(str::to_owned)
    }

    pub fn parse_passwd(passwd: &str, uid: &str) -> Option<String> {
        passwd.lines().find_map(|line| {
            let mut fields = line.split(':');
            let name = fields.next()?;
            let _password = fields.next()?;
            (fields.next()? == uid).then(|| name.to_owned())
        })
    }

    pub fn cpu_times() -> Option<Vec<CpuTimes>> {
        read("/proc/stat")
            .map(|stat| parse_cpu_times(&stat))
            .filter(|cpus| !cpus.is_empty())
    }

    pub fn parse_cpu_times(stat: &str) -> Vec<CpuTimes> {
        stat.lines()
            .filter(|line| {
                line.strip_prefix("cpu")
                    .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
            })
            .map(|line| {
                let values: Vec<f64> = line
                    .split_whitespace()
                    .skip(1)
                    .map(|value| value.parse::<f64>().unwrap_or(0.0) * CLOCK_TICK_MS)
                    .collect();
                let at = |index: usize| values.get(index).copied().unwrap_or(0.0);
                CpuTimes {
                    user: at(0),
                    nice: at(1),
                    system: at(2),
                    idle: at(3),
                    irq: at(5),
                }
            })
            .collect()
    }

    pub fn memory() -> Option<(f64, f64)> {
        read("/proc/meminfo").and_then(|meminfo| parse_meminfo(&meminfo))
    }

    pub fn parse_meminfo(meminfo: &str) -> Option<(f64, f64)> {
        let field = |key: &str| {
            meminfo.lines().find_map(|line| {
                let rest = line.strip_prefix(key)?.strip_prefix(':')?;
                rest.split_whitespace()
                    .next()?
                    .parse::<f64>()
                    .ok()
                    .map(|kib| kib * 1024.0)
            })
        };
        Some((field("MemTotal")?, field("MemAvailable")?))
    }

    pub fn process_cpu() -> Option<ProcessCpu> {
        read("/proc/self/stat").and_then(|stat| parse_process_stat(&stat))
    }

    pub fn parse_process_stat(stat: &str) -> Option<ProcessCpu> {
        let (_, rest) = stat.rsplit_once(')')?;
        let fields: Vec<&str> = rest.split_whitespace().collect();
        let ticks = |index: usize| fields.get(index)?.parse::<f64>().ok();
        Some(ProcessCpu {
            user_us: ticks(11)? * CLOCK_TICK_MS * 1000.0,
            system_us: ticks(12)? * CLOCK_TICK_MS * 1000.0,
        })
    }

    pub fn process_rss() -> Option<f64> {
        read("/proc/self/status").and_then(|status| {
            status
                .lines()
                .find_map(|line| line.strip_prefix("VmRSS:"))
                .and_then(|rest| rest.split_whitespace().next())
                .and_then(|kib| kib.parse::<f64>().ok())
                .map(|kib| kib * 1024.0)
        })
    }

    pub fn parse_default_interface(route: &str) -> Option<String> {
        route.lines().skip(1).find_map(|line| {
            let mut fields = line.split_whitespace();
            let iface = fields.next()?;
            (fields.next()? == "00000000").then(|| iface.to_owned())
        })
    }

    pub fn network() -> Vec<NetworkStats> {
        let Some(iface) = read("/proc/net/route").and_then(|route| parse_default_interface(&route))
        else {
            return Vec::new();
        };
        let stat = |name: &str| {
            read(&format!("/sys/class/net/{iface}/statistics/{name}"))
                .and_then(|value| value.trim().parse::<f64>().ok())
                .unwrap_or(0.0)
        };
        vec![NetworkStats {
            rx_bytes: stat("rx_bytes"),
            rx_dropped: stat("rx_dropped"),
            rx_errors: stat("rx_errors"),
            tx_bytes: stat("tx_bytes"),
            tx_dropped: stat("tx_dropped"),
            tx_errors: stat("tx_errors"),
            iface,
        }]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snake_case_matches_lodash() {
        let cases = [
            ("thumbnailGeneration", "thumbnail_generation"),
            ("AssetGenerateThumbnails", "asset_generate_thumbnails"),
            ("HLSPlaylist", "hls_playlist"),
            ("abc123", "abc_123"),
            ("Sha256Hash", "sha_256_hash"),
            ("hashSha256", "hash_sha_256"),
            ("v2Thing", "v_2_thing"),
            ("backgroundTask", "background_task"),
            ("x1Y2", "x_1_y_2"),
            ("ABCdef", "ab_cdef"),
            ("a_b-c d", "a_b_c_d"),
            ("ffmpeg4K", "ffmpeg_4_k"),
            ("getXMPData", "get_xmp_data"),
            ("randomBytesAsText", "random_bytes_as_text"),
        ];
        for (input, expected) in cases {
            assert_eq!(snake_case(input), expected, "{input}");
        }
    }

    #[test]
    fn repository_metric_matches_node() {
        assert_eq!(
            repository_metric("AssetRepository", "getFileSamples"),
            (
                "immich.asset.repository.get_file_samples.duration".to_owned(),
                "The elapsed time in ms for the Asset Repository to get_file_samples".to_owned()
            )
        );
        assert_eq!(
            prometheus_name(
                "immich.crypto.repository.hash_sha_256.duration",
                Kind::Histogram
            ),
            "immich_crypto_repository_hash_sha_256_duration"
        );
        assert_eq!(
            repository_metric("OAuthRepository", "authorize").1,
            "The elapsed time in ms for the O Auth Repository to authorize"
        );
    }

    #[test]
    fn names_follow_prometheus_conventions() {
        assert_eq!(
            prometheus_name("immich.users.total", Kind::Gauge),
            "immich_users_total"
        );
        assert_eq!(
            prometheus_name("immich.jobs.send_mail.skipped", Kind::Counter),
            "immich_jobs_send_mail_skipped_total"
        );
        assert_eq!(
            prometheus_name("system.cpu.time", Kind::Counter),
            "system_cpu_time_total"
        );
        assert_eq!(prometheus_name("a..b", Kind::Gauge), "a_b");
        assert_eq!(prometheus_name("1a", Kind::Gauge), "_1a");
    }

    #[test]
    fn serializes_like_the_otel_exporter() {
        let registry = Registry::new(Process::Microservices);
        registry.add("immich.queues.notifications.active", Kind::Gauge, 1.0);
        registry.add("immich.queues.notifications.active", Kind::Gauge, -1.0);
        registry.add("immich.jobs.send_mail.skipped", Kind::Counter, 1.0);
        registry.record(
            "immich.asset.repository.get_file_samples.duration",
            "help",
            "ms",
            7.2,
        );
        let mut out = String::new();
        for instrument in registry.instruments().iter() {
            serialize_instrument(&mut out, instrument);
        }
        let expected_head = "# HELP immich_queues_notifications_active description missing\n\
# TYPE immich_queues_notifications_active gauge\n\
immich_queues_notifications_active{otel_scope_name=\"nestjs-otel\"} 0\n\
# HELP immich_jobs_send_mail_skipped_total description missing\n\
# TYPE immich_jobs_send_mail_skipped_total counter\n\
immich_jobs_send_mail_skipped_total{otel_scope_name=\"nestjs-otel\"} 1\n\
# HELP immich_asset_repository_get_file_samples_duration help\n\
# UNIT immich_asset_repository_get_file_samples_duration ms\n\
# TYPE immich_asset_repository_get_file_samples_duration histogram\n\
immich_asset_repository_get_file_samples_duration_count{otel_scope_name=\"nestjs-otel\"} 1\n\
immich_asset_repository_get_file_samples_duration_sum{otel_scope_name=\"nestjs-otel\"} 7.2\n\
immich_asset_repository_get_file_samples_duration_bucket{otel_scope_name=\"nestjs-otel\",le=\"0.1\"} 0\n";
        assert!(out.starts_with(expected_head), "{out}");
        assert!(out.contains("_bucket{otel_scope_name=\"nestjs-otel\",le=\"5\"} 0\n"));
        assert!(out.contains("_bucket{otel_scope_name=\"nestjs-otel\",le=\"7.5\"} 1\n"));
        assert!(out.ends_with("_bucket{otel_scope_name=\"nestjs-otel\",le=\"+Inf\"} 1\n"));
    }

    #[test]
    fn escapes_label_values() {
        let mut out = String::new();
        sample(
            &mut out,
            "target_info",
            &[("process.command_args", "[\"a\\b\",\"c\nd\"]".to_owned())],
            &[],
            1.0,
        );
        assert_eq!(
            out,
            "target_info{process_command_args=\"[\\\"a\\\\b\\\",\\\"c\\nd\\\"]\"} 1\n"
        );
    }

    #[test]
    fn parses_proc_files() {
        let stat = "cpu  10 20 30 40 50 60 70 0 0 0\ncpu0 617758 14564 186091 8612626 100 0 5 0 0 0\ncpu1 1 2 3 4 5 6 7 0 0 0\nintr 1\n";
        let cpus = host::parse_cpu_times(stat);
        assert_eq!(cpus.len(), 2);
        assert_eq!(value_string(cpus[0].user * MILLISECOND), "6177.58");
        assert_eq!(
            value_string(cpus[0].nice * MILLISECOND),
            "145.64000000000001"
        );
        assert_eq!(cpus[1].irq, 60.0);

        let meminfo =
            "MemTotal:        8192 kB\nMemFree:          100 kB\nMemAvailable:     2048 kB\n";
        assert_eq!(
            host::parse_meminfo(meminfo),
            Some((8_388_608.0, 2_097_152.0))
        );

        let process = "6 (immich (x)) S 1 6 6 0 -1 4194560 100 0 0 0 272 65 0 0 20 0 11 0";
        assert_eq!(
            host::parse_process_stat(process),
            Some(ProcessCpu {
                user_us: 2_720_000.0,
                system_us: 650_000.0,
            })
        );

        let route =
            "Iface\tDestination\tGateway\nlo\t0000007F\t00000000\neth0\t00000000\t0101A8C0\n";
        assert_eq!(
            host::parse_default_interface(route),
            Some("eth0".to_owned())
        );

        assert_eq!(
            host::parse_uid("Name:\timmich\nUid:\t0\t0\t0\t0\n"),
            Some("0".to_owned())
        );
        assert_eq!(
            host::parse_passwd(
                "root:x:0:0:root:/root:/bin/sh\nnode:x:1000:1000::/home/node:/bin/sh\n",
                "1000"
            ),
            Some("node".to_owned())
        );
    }
}
