use std::collections::{BTreeSet, HashMap};
use std::path::Path;
use std::process::Stdio;
use std::sync::{LazyLock, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use chrono::{DateTime, Utc};
use immich_db::repos::video_stream as repo;
use notify::{Event, EventKind, RecursiveMode, Watcher};
use regex::Regex;
use tokio::io::AsyncReadExt;
use tokio::process::{Child, Command};
use tokio::sync::mpsc;
use uuid::Uuid;

use super::playlist::{HLS_SEGMENT_DURATION, HLS_VARIANTS, hls_crf, time_base};
use crate::ctx::Ctx;
use crate::storage::{StorageCore, node_path};
use crate::video::{
    AudioStreamInfo, CodecConfig, HlsCommandOptions, TranscodeTarget, VideoPacketInfo,
    VideoStreamInfo, VideoTuning, get_ffmpeg_config, get_video_interfaces, hls_seek_seconds,
};

const LOG_TARGET: &str = "TranscodingService";
const BACKPRESSURE_PAUSE_SEGMENTS: i64 = 30;
const BACKPRESSURE_RESUME_SEGMENTS: i64 = 15;
const CLEANUP_INTERVAL: Duration = Duration::from_secs(60);
const INACTIVITY_TIMEOUT: Duration = Duration::from_secs(5 * 60);
const LEASE_DURATION_MS: i64 = 30 * 60 * 1000;

static SEGMENT_FILENAME: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^seg_(\d+)\.m4s$").ok());

struct Process {
    generation: u64,
    pid: Option<u32>,
    renamed: BTreeSet<i64>,
}

struct Session {
    asset_id: Uuid,
    expires_at: DateTime<Utc>,
    last_activity: Instant,
    last_client_requested_segment: Option<i64>,
    last_completed_segment: Option<i64>,
    owner_id: Uuid,
    paused: bool,
    process: Option<Process>,
    starting: bool,
    start_segment: Option<i64>,
    variant_index: Option<i64>,
}

#[derive(Default)]
struct State {
    sessions: HashMap<Uuid, Session>,
    sweeping: bool,
    next_generation: u64,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(|| Mutex::new(State::default()));

fn state() -> MutexGuard<'static, State> {
    match STATE.lock() {
        Ok(state) => state,
        Err(poisoned) => poisoned.into_inner(),
    }
}

fn signal(pid: Option<u32>, signal: rustix::process::Signal) {
    let Some(pid) = pid
        .and_then(|pid| i32::try_from(pid).ok())
        .and_then(rustix::process::Pid::from_raw)
    else {
        return;
    };
    let _ = rustix::process::kill_process(pid, signal);
}

fn ffmpeg_binary() -> String {
    std::env::var("FFMPEG_PATH")
        .ok()
        .filter(|path| !path.is_empty() && Path::new(path).exists())
        .unwrap_or_else(|| "ffmpeg".to_owned())
}

fn lease_end() -> DateTime<Utc> {
    Utc::now() + chrono::Duration::milliseconds(LEASE_DURATION_MS)
}

pub fn has_session(session_id: Uuid) -> bool {
    state().sessions.contains_key(&session_id)
}

pub fn process_id(session_id: Uuid) -> Option<u32> {
    state()
        .sessions
        .get(&session_id)
        .and_then(|session| session.process.as_ref())
        .and_then(|process| process.pid)
}

pub async fn on_session_request(
    ctx: &Ctx,
    session_id: Uuid,
    asset_id: Uuid,
    owner_id: Uuid,
) -> Result<(), String> {
    let expires_at = lease_end();
    if let Err(error) = repo::create_session(&ctx.db.jobs, session_id, asset_id, expires_at).await {
        if repo::is_session_pk_constraint(&error) {
            return Err(super::pending::TIMED_OUT.to_owned());
        }
        tracing::error!(target: LOG_TARGET, "Failed to create HLS session {session_id}: {error}");
        return Err("Failed to create HLS session".to_owned());
    }
    let mut state = state();
    state.sessions.insert(
        session_id,
        Session {
            asset_id,
            expires_at,
            last_activity: Instant::now(),
            last_client_requested_segment: None,
            last_completed_segment: None,
            owner_id,
            paused: false,
            process: None,
            starting: false,
            start_segment: None,
            variant_index: None,
        },
    );
    if !state.sweeping {
        state.sweeping = true;
        tokio::spawn(sweep(ctx.clone()));
    }
    Ok(())
}

async fn sweep(ctx: Ctx) {
    loop {
        tokio::time::sleep(CLEANUP_INTERVAL).await;
        let inactive: Vec<Uuid> = {
            let mut state = state();
            if state.sessions.is_empty() {
                state.sweeping = false;
                return;
            }
            state
                .sessions
                .iter()
                .filter(|(_, session)| session.last_activity.elapsed() > INACTIVITY_TIMEOUT)
                .map(|(id, _)| *id)
                .collect()
        };
        for session_id in inactive {
            super::on_session_end(session_id);
            if let Err(error) = on_session_end(&ctx, session_id).await {
                tracing::error!(
                    target: LOG_TARGET,
                    "Failed to sweep inactive HLS session {session_id}: {error}"
                );
            }
        }
    }
}

pub async fn on_session_end(ctx: &Ctx, session_id: Uuid) -> Result<(), sqlx::Error> {
    let session = {
        let mut state = state();
        let Some(mut session) = state.sessions.remove(&session_id) else {
            return Ok(());
        };
        stop_transcode(session_id, &mut session);
        session
    };
    remove_session_dir(ctx, session.owner_id, session_id).await;
    repo::delete_session(&ctx.db.jobs, session_id).await
}

pub async fn shutdown(ctx: &Ctx) {
    let ids: Vec<Uuid> = state().sessions.keys().copied().collect();
    for session_id in ids {
        if let Err(error) = on_session_end(ctx, session_id).await {
            tracing::error!(target: LOG_TARGET, "Failed to end HLS session {session_id}: {error}");
        }
    }
}

async fn remove_session_dir(ctx: &Ctx, owner_id: Uuid, session_id: Uuid) {
    let storage = StorageCore::from_ctx(ctx);
    let dir = storage.get_hls_session_folder(owner_id, session_id);
    if let Err(error) = storage.unlink_dir(&dir, true, true).await {
        tracing::error!(target: LOG_TARGET, "Failed to remove session dir {dir}: {error}");
    }
}

pub async fn on_heartbeat(ctx: &Ctx, session_id: Uuid, segment_index: Option<i64>) {
    let extended = {
        let mut state = state();
        let Some(session) = state.sessions.get_mut(&session_id) else {
            return;
        };
        session.last_activity = Instant::now();
        if let Some(segment_index) = segment_index {
            session.last_client_requested_segment = Some(segment_index);
            apply_backpressure(session_id, session);
        }
        let remaining = (session.expires_at - Utc::now()).num_milliseconds();
        if remaining < LEASE_DURATION_MS / 2 {
            session.expires_at = lease_end();
            Some(session.expires_at)
        } else {
            None
        }
    };
    if let Some(expires_at) = extended
        && let Err(error) = repo::extend_session(&ctx.db.jobs, session_id, expires_at).await
    {
        tracing::error!(target: LOG_TARGET, "Failed to extend HLS session {session_id}: {error}");
    }
}

pub async fn on_segment_request(
    ctx: &Ctx,
    session_id: Uuid,
    variant_index: i64,
    segment_index: i64,
) {
    {
        let mut state = state();
        let Some(session) = state.sessions.get_mut(&session_id) else {
            return;
        };
        let variant = *session.variant_index.get_or_insert(variant_index);
        let start = *session.start_segment.get_or_insert(segment_index);
        let current = session
            .last_completed_segment
            .map_or(start, |segment| segment + 1);
        let needs_restart =
            variant != variant_index || segment_index < start || segment_index > current + 1;
        if needs_restart {
            stop_transcode(session_id, session);
            session.variant_index = Some(variant_index);
            session.start_segment = Some(segment_index);
        } else if session.process.is_some() {
            resume_transcode(session_id, session);
            return;
        } else if session.starting {
            tracing::debug!(
                target: LOG_TARGET,
                "Session {session_id} is already starting a transcode, skipping duplicate start request"
            );
            return;
        }
        session.starting = true;
    }

    start_transcode(ctx, session_id, variant_index, segment_index).await;

    if let Some(session) = state().sessions.get_mut(&session_id) {
        session.starting = false;
    }
}

fn apply_backpressure(session_id: Uuid, session: &mut Session) {
    let (Some(completed), Some(requested)) = (
        session.last_completed_segment,
        session.last_client_requested_segment,
    ) else {
        return;
    };
    let lead = completed - requested;
    tracing::debug!(target: LOG_TARGET, "Session {session_id} lead is {lead} segments");
    if !session.paused && lead > BACKPRESSURE_PAUSE_SEGMENTS {
        pause_transcode(session_id, session);
    } else if session.paused && lead < BACKPRESSURE_RESUME_SEGMENTS {
        resume_transcode(session_id, session);
    }
}

fn stop_transcode(session_id: Uuid, session: &mut Session) {
    let Some(process) = session.process.take() else {
        return;
    };
    signal(process.pid, rustix::process::Signal::KILL);
    session.last_completed_segment = None;
    session.paused = false;
    tracing::debug!(target: LOG_TARGET, "Stopped transcoding for session {session_id}");
}

fn pause_transcode(session_id: Uuid, session: &mut Session) {
    let Some(process) = session.process.as_ref().filter(|_| !session.paused) else {
        return;
    };
    signal(process.pid, rustix::process::Signal::STOP);
    session.paused = true;
    tracing::debug!(target: LOG_TARGET, "Paused transcoding for session {session_id}");
}

fn resume_transcode(session_id: Uuid, session: &mut Session) {
    let Some(process) = session.process.as_ref().filter(|_| session.paused) else {
        return;
    };
    signal(process.pid, rustix::process::Signal::CONT);
    session.paused = false;
    tracing::debug!(target: LOG_TARGET, "Resumed transcoding for session {session_id}");
}

async fn fail_session(ctx: &Ctx, session_id: Uuid, error: String) {
    super::on_session_result(session_id, Some(&error));
    if let Err(error) = on_session_end(ctx, session_id).await {
        tracing::error!(target: LOG_TARGET, "Failed to end session {session_id}: {error}");
    }
}

struct TranscodeInput {
    original_path: String,
    video: VideoStreamInfo,
    audio: Option<AudioStreamInfo>,
    packets: VideoPacketInfo,
}

async fn load_input(ctx: &Ctx, asset_id: Uuid) -> Result<Option<TranscodeInput>, String> {
    let row = repo::get_for_transcoding(&ctx.db.jobs, asset_id)
        .await
        .map_err(|error| error.to_string())?;
    let Some(row) = row else {
        return Ok(None);
    };
    let video = serde_json::from_value(row.video_stream.0).map_err(|error| error.to_string())?;
    let packets = serde_json::from_value(row.packets.0).map_err(|error| error.to_string())?;
    let audio = match row.audio_stream {
        Some(audio) if !audio.0.is_null() => {
            Some(serde_json::from_value(audio.0).map_err(|error| error.to_string())?)
        }
        _ => None,
    };
    Ok(Some(TranscodeInput {
        original_path: row.original_path,
        video,
        audio,
        packets,
    }))
}

async fn start_transcode(ctx: &Ctx, session_id: Uuid, variant_index: i64, start_segment: i64) {
    let ffmpeg = match get_ffmpeg_config(ctx).await {
        Ok(ffmpeg) => ffmpeg,
        Err(error) => {
            tracing::error!(target: LOG_TARGET, "Failed to load ffmpeg config: {error}");
            return;
        }
    };
    let Some((asset_id, owner_id)) = state()
        .sessions
        .get(&session_id)
        .map(|session| (session.asset_id, session.owner_id))
    else {
        return;
    };
    let input = match load_input(ctx, asset_id).await {
        Ok(Some(input)) => input,
        Ok(None) => {
            tracing::error!(target: LOG_TARGET, "Asset {asset_id} not found for HLS transcoding");
            return;
        }
        Err(error) => {
            tracing::error!(target: LOG_TARGET, "Failed to load asset {asset_id} for HLS transcoding: {error}");
            return;
        }
    };

    let is_current = state().sessions.get(&session_id).is_some_and(|session| {
        session.variant_index == Some(variant_index) && session.start_segment == Some(start_segment)
    });
    if !is_current {
        return;
    }

    let Some(variant) = usize::try_from(variant_index)
        .ok()
        .and_then(|index| HLS_VARIANTS.get(index))
    else {
        tracing::error!(
            target: LOG_TARGET,
            "Variant {variant_index} out of range for asset {asset_id}"
        );
        fail_session(
            ctx,
            session_id,
            format!("Invalid variant index {variant_index}"),
        )
        .await;
        return;
    };

    let storage = StorageCore::from_ctx(ctx);
    let variant_dir = storage.get_hls_variant_folder(owner_id, session_id, variant_index as u32);
    if let Err(error) = storage.mkdir_sync(&variant_dir) {
        tracing::error!(target: LOG_TARGET, "Failed to create {variant_dir}: {error}");
        return;
    }

    let (time_base, time_base_num) = time_base(&input.video);
    let packet_count = input.packets.packet_count as f64;
    let total_duration = input.packets.total_duration as f64;
    let (gop, seek_seconds) = hls_seek_seconds(
        packet_count,
        total_duration,
        time_base,
        time_base_num,
        HLS_SEGMENT_DURATION,
        start_segment as f64,
    );

    let mut config = ffmpeg;
    config.target_video_codec = variant.codec;
    config.target_resolution = variant.resolution.to_string();
    config.max_bitrate = format!("{}k", (variant.bitrate as f64 / 1000.0).round());
    config.gop_size = gop as i64;
    config.crf = hls_crf(variant.codec);
    let interfaces = get_video_interfaces().await;
    let tune = VideoTuning {
        strict_gop: true,
        low_latency: true,
    };
    let codec = match CodecConfig::create(&config, &interfaces, Some(tune)) {
        Ok(codec) => codec,
        Err(error) => {
            tracing::error!(
                target: LOG_TARGET,
                "Failed to create transcode config for variant {variant_index} asset {asset_id}: {}",
                error.0
            );
            fail_session(
                ctx,
                session_id,
                format!("Failed to start transcode: {}", error.0),
            )
            .await;
            return;
        }
    };
    let options = HlsCommandOptions {
        init_filename: "init.mp4".to_owned(),
        input_path: input.original_path.clone(),
        packet_count,
        playlist_filename: node_path::join([variant_dir.as_str(), "playlist.m3u8"]),
        seek_seconds: Some(seek_seconds),
        segment_duration: HLS_SEGMENT_DURATION,
        segment_filename: node_path::join([variant_dir.as_str(), "seg_%d.m4s"]),
        start_segment: start_segment as f64,
        target: TranscodeTarget::All,
        time_base,
        time_base_num,
        total_duration,
    };
    let args = match codec.get_hls_command(&options, &input.video, input.audio.as_ref()) {
        Ok(args) => args,
        Err(error) => {
            tracing::error!(
                target: LOG_TARGET,
                "Failed to build HLS command for variant {variant_index} asset {asset_id}: {}",
                error.0
            );
            return;
        }
    };

    let (events, receiver) = mpsc::unbounded_channel();
    let watcher = notify::recommended_watcher(move |event: notify::Result<Event>| {
        let _ = events.send(event);
    });
    let mut watcher = match watcher {
        Ok(watcher) => watcher,
        Err(error) => {
            tracing::error!(target: LOG_TARGET, "watcher error for {variant_dir}: {error}");
            return;
        }
    };
    if let Err(error) = watcher.watch(Path::new(&variant_dir), RecursiveMode::NonRecursive) {
        tracing::error!(target: LOG_TARGET, "watcher error for {variant_dir}: {error}");
        return;
    }

    let (child, generation) = {
        let mut state = state();
        state.next_generation += 1;
        let generation = state.next_generation;
        let Some(session) = state.sessions.get_mut(&session_id) else {
            return;
        };
        if session.variant_index != Some(variant_index)
            || session.start_segment != Some(start_segment)
        {
            return;
        }
        tracing::info!(
            target: LOG_TARGET,
            "Starting HLS transcode for asset {asset_id} variant {variant_index} with command: ffmpeg {}",
            args.join(" ")
        );
        let child = Command::new(ffmpeg_binary())
            .args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn();
        match child {
            Ok(child) => {
                session.process = Some(Process {
                    generation,
                    pid: child.id(),
                    renamed: BTreeSet::new(),
                });
                (Ok(child), generation)
            }
            Err(error) => (Err(error), generation),
        }
    };
    let child = match child {
        Ok(child) => child,
        Err(error) => {
            tracing::error!(target: LOG_TARGET, "Failed to spawn ffmpeg for asset {asset_id}: {error}");
            fail_session(
                ctx,
                session_id,
                "Transcoding process exited unexpectedly with code 1".to_owned(),
            )
            .await;
            return;
        }
    };

    tokio::spawn(monitor(
        ctx.clone(),
        Monitored {
            session_id,
            generation,
            variant_index,
            variant_dir,
            asset_id,
            child,
            events: receiver,
            watcher,
        },
    ));
}

struct Monitored {
    session_id: Uuid,
    generation: u64,
    variant_index: i64,
    variant_dir: String,
    asset_id: Uuid,
    child: Child,
    events: mpsc::UnboundedReceiver<notify::Result<Event>>,
    watcher: notify::RecommendedWatcher,
}

async fn monitor(ctx: Ctx, monitored: Monitored) {
    let Monitored {
        session_id,
        generation,
        variant_index,
        variant_dir,
        asset_id,
        mut child,
        mut events,
        watcher,
    } = monitored;
    let stderr = child.stderr.take().map(|mut stderr| {
        tokio::spawn(async move {
            let mut buffer = Vec::new();
            let _ = stderr.read_to_end(&mut buffer).await;
            String::from_utf8_lossy(&buffer).into_owned()
        })
    });
    let status = loop {
        tokio::select! {
            status = child.wait() => break status,
            Some(event) = events.recv() => on_fs_event(session_id, generation, variant_index, event),
        }
    };
    drop(watcher);
    let written = segments_in(Path::new(&variant_dir));
    on_segments_written(session_id, generation, variant_index, written);
    let stderr = match stderr {
        Some(task) => task.await.unwrap_or_default(),
        None => String::new(),
    };

    {
        let mut state = state();
        let Some(session) = state.sessions.get_mut(&session_id) else {
            return;
        };
        let is_current = session
            .process
            .as_ref()
            .is_some_and(|process| process.generation == generation);
        if !is_current || session.variant_index != Some(variant_index) {
            return;
        }
        session.paused = false;
        session.process = None;
        session.last_completed_segment = None;
    }

    let code = match status {
        Ok(status) => status.code(),
        Err(_) => Some(1),
    };
    let Some(code) = code.filter(|code| *code != 0) else {
        return;
    };
    tracing::error!(
        target: LOG_TARGET,
        "FFmpeg exited with code {code} for variant {variant_index} asset {asset_id}\n{stderr}"
    );
    fail_session(
        &ctx,
        session_id,
        format!("Transcoding process exited unexpectedly with code {code}"),
    )
    .await;
}

fn segment_index(path: &Path) -> Option<i64> {
    let name = path.file_name()?.to_str()?;
    let captures = SEGMENT_FILENAME.as_ref()?.captures(name)?;
    captures.get(1)?.as_str().parse().ok()
}

fn segments_in(directory: &Path) -> Vec<i64> {
    std::fs::read_dir(directory)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| segment_index(&entry.path()))
        .collect()
}

fn on_fs_event(
    session_id: Uuid,
    generation: u64,
    variant_index: i64,
    event: notify::Result<Event>,
) {
    let event = match event {
        Ok(event) => event,
        Err(error) => {
            tracing::error!(target: LOG_TARGET, "watcher error for session {session_id}: {error}");
            return;
        }
    };
    if !matches!(
        event.kind,
        EventKind::Create(_)
            | EventKind::Modify(notify::event::ModifyKind::Name(_))
            | EventKind::Any
    ) {
        return;
    }
    let indices: Vec<i64> = event
        .paths
        .iter()
        .filter(|path| path.exists())
        .filter_map(|path| segment_index(path))
        .collect();
    on_segments_written(session_id, generation, variant_index, indices);
}

fn on_segments_written(session_id: Uuid, generation: u64, variant_index: i64, indices: Vec<i64>) {
    if indices.is_empty() {
        return;
    }

    let completed = {
        let mut state = state();
        let Some(session) = state.sessions.get_mut(&session_id) else {
            return;
        };
        let Some(process) = session
            .process
            .as_mut()
            .filter(|process| process.generation == generation)
        else {
            return;
        };
        let Some(mut expected) = session
            .last_completed_segment
            .map(|segment| segment + 1)
            .or(session.start_segment)
        else {
            return;
        };
        process
            .renamed
            .extend(indices.into_iter().filter(|index| *index >= expected));
        let mut completed = Vec::new();
        while process.renamed.remove(&expected) {
            completed.push(expected);
            expected += 1;
        }
        if let Some(last) = completed.last() {
            session.last_completed_segment = Some(*last);
            apply_backpressure(session_id, session);
        }
        completed
    };
    for segment in completed {
        super::on_segment_result(session_id, variant_index, segment);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_only_finished_segments() -> std::io::Result<()> {
        let dir = std::env::temp_dir().join(format!("immich-hls-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir)?;
        for name in [
            "init.mp4",
            "playlist.m3u8",
            "seg_3.m4s",
            "seg_4.m4s",
            "seg_5.m4s.tmp",
        ] {
            std::fs::write(dir.join(name), b"")?;
        }
        let mut segments = segments_in(&dir);
        segments.sort_unstable();
        assert_eq!(segments, [3, 4]);
        std::fs::remove_dir_all(&dir)?;
        assert!(segments_in(&dir).is_empty());
        Ok(())
    }
}
