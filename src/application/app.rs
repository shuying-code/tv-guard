use crate::domain::geometry::{
    GroundHomography, estimate_height_cm, point_in_polygon, zone_overlap_ratio,
};
use crate::domain::policy::{PolicyAction, PolicyEngine, PolicyState, PolicyTiming};
use crate::domain::state::{AppState, PreviewJob, TrackView, track_view};
use crate::domain::tracker::{TrackedBox, Tracker};
use crate::infrastructure::audio::VoiceService;
use crate::infrastructure::camera::{Frame, create_camera};
use crate::infrastructure::config::{CameraBackend, Config, TargetMode};
use crate::infrastructure::detector::{PersonDetector, create_detector};
use crate::infrastructure::overlay::{encode_jpeg, render_overlay};
use crate::infrastructure::tv::TvManager;
use crate::interfaces::web;
use anyhow::{Context, Result};
use parking_lot::{Condvar, Mutex};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::watch;
use tracing::{error, info, warn};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

const PREVIEW_MAX_WIDTH: u32 = 640;
const PREVIEW_INTERVAL: Duration = Duration::from_millis(80);

#[derive(Debug, Clone)]
pub struct ProcessedFrame {
    pub processed_at: Instant,
    pub targets_in_zone: usize,
}

pub async fn run(config_path: PathBuf) -> Result<()> {
    run_with_shutdown(config_path, None).await
}

pub async fn run_with_shutdown(
    config_path: PathBuf,
    shutdown: Option<tokio::sync::oneshot::Receiver<()>>,
) -> Result<()> {
    let config_path = config_path
        .canonicalize()
        .with_context(|| format!("配置文件不存在: {}", config_path.display()))?;
    let config = Config::load(&config_path)?;
    let _log_guard = init_logging(&config, &config_path)?;
    info!(
        "启动 {}，配置文件 {}",
        config.app.name,
        config_path.display()
    );

    let data_dir = config.data_dir();
    std::fs::create_dir_all(&data_dir)?;
    let cache_dir = data_dir.join("voice");
    let voice = Arc::new(VoiceService::new(&config.voice, cache_dir)?);
    let project_root = config_path.parent().unwrap_or_else(|| Path::new("."));
    let tv = Arc::new(TvManager::new(&config.tv, project_root)?);
    let state = AppState::new(
        config.clone(),
        config_path.clone(),
        tv.clone(),
        voice.clone(),
    );

    if state.previous_enforcement_active() {
        warn!("检测到上次异常退出时电视处于强制状态，正在恢复");
        let _ = tv.resume_all().await;
        state.mark_enforcement(false);
        state.push_event("warn", "recovery", "已恢复上次异常退出时的电视状态");
    }

    let bind_addr = format!("{}:{}", config.web.bind, config.web.port);
    let listener = tokio::net::TcpListener::bind(&bind_addr)
        .await
        .with_context(|| format!("Web 控制台端口绑定失败: {bind_addr}"))?;
    info!("Web 控制台: http://{bind_addr}");
    let web_state = state.clone();
    let web_task = tokio::spawn(async move {
        if let Err(error) = web::serve(listener, web_state).await {
            error!("Web 控制台退出: {error:#}");
        }
    });

    let processed_rx = start_pipeline(state.clone(), config_path.clone(), config.clone());
    let policy_state = state.clone();
    let policy_task = tokio::spawn(async move {
        policy_loop(policy_state, processed_rx).await;
    });
    let health_task = spawn_health_task(state.clone());

    tokio::select! {
        _ = tokio::signal::ctrl_c() => {
            info!("收到退出信号");
        }
        _ = async move {
            if let Some(receiver) = shutdown {
                let _ = receiver.await;
            } else {
                std::future::pending::<()>().await;
            }
        } => {
            info!("收到服务停止信号");
        }
    }

    if state.snapshot.read().state == PolicyState::Enforcing.as_str() {
        info!("退出前恢复电视");
        let _ = tv.resume_all().await;
        state.mark_enforcement(false);
    }
    policy_task.abort();
    health_task.abort();
    web_task.abort();
    state.push_event("info", "shutdown", "系统已停止");
    Ok(())
}

fn init_logging(
    config: &Config,
    config_path: &Path,
) -> Result<tracing_appender::non_blocking::WorkerGuard> {
    let log_dir = if Path::new(&config.logging.dir).is_absolute() {
        PathBuf::from(&config.logging.dir)
    } else {
        config_path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(&config.logging.dir)
    };
    std::fs::create_dir_all(&log_dir)?;
    let file_appender = tracing_appender::rolling::daily(&log_dir, "tv-guard.log");
    let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);
    let level = std::env::var("TV_GUARD_LOG").unwrap_or_else(|_| config.logging.level.clone());
    let filter = tracing_subscriber::EnvFilter::new(format!("{level},ort=warn"));
    tracing_subscriber::registry()
        .with(filter)
        .with(
            tracing_subscriber::fmt::layer()
                .with_writer(non_blocking)
                .with_ansi(false),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();
    Ok(guard)
}

fn start_pipeline(
    state: Arc<AppState>,
    config_path: PathBuf,
    config: Config,
) -> watch::Receiver<Option<Arc<ProcessedFrame>>> {
    let (processed_tx, processed_rx) = watch::channel::<Option<Arc<ProcessedFrame>>>(None);
    let latest = Arc::new(LatestFrame::new());

    let camera_state = state.clone();
    let camera_config = config.camera.clone();
    let camera_latest = latest.clone();
    std::thread::Builder::new()
        .name("camera".to_string())
        .spawn(move || camera_loop(camera_state, camera_config, camera_latest))
        .expect("spawn camera thread");

    let detector_state = state.clone();
    let detector_config = config.detection.clone();
    let model_path = config.model_path(&config_path);
    let camera_backend = config.camera.backend.clone();
    std::thread::Builder::new()
        .name("detector".to_string())
        .spawn(move || {
            detector_loop(
                detector_state,
                detector_config,
                model_path,
                camera_backend,
                latest,
                processed_tx,
            )
        })
        .expect("spawn detector thread");

    let preview_state = state.clone();
    std::thread::Builder::new()
        .name("preview".to_string())
        .spawn(move || preview_loop(preview_state))
        .expect("spawn preview thread");

    processed_rx
}

struct LatestFrame {
    slot: Mutex<Option<Frame>>,
    cv: Condvar,
}

impl LatestFrame {
    fn new() -> Self {
        Self {
            slot: Mutex::new(None),
            cv: Condvar::new(),
        }
    }

    fn push(&self, frame: Frame) {
        *self.slot.lock() = Some(frame);
        self.cv.notify_one();
    }

    fn wait_take(&self) -> Frame {
        let mut slot = self.slot.lock();
        while slot.is_none() {
            self.cv.wait(&mut slot);
        }
        slot.take().expect("frame slot must be filled")
    }

    fn wait_until_replace(&self, mut current: Frame, deadline: Instant) -> Frame {
        let mut slot = self.slot.lock();
        loop {
            if let Some(newer) = slot.take() {
                current = newer;
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return current;
            }
            self.cv.wait_for(&mut slot, remaining);
        }
    }
}

fn camera_loop(
    state: Arc<AppState>,
    config: crate::infrastructure::config::CameraConfig,
    latest: Arc<LatestFrame>,
) {
    let mut last_ok: Option<bool> = None;
    let mut retry_delay = Duration::from_secs(2);
    loop {
        match create_camera(&config) {
            Ok(mut camera) => {
                retry_delay = Duration::from_secs(2);
                let description = camera.description();
                {
                    let mut snapshot = state.snapshot.write();
                    snapshot.camera = description.clone();
                    snapshot.camera_ok = true;
                }
                if last_ok != Some(true) {
                    state.push_event("info", "camera", format!("摄像头已连接: {description}"));
                    last_ok = Some(true);
                }
                loop {
                    match camera.next_frame() {
                        Ok(frame) => latest.push(frame),
                        Err(error) => {
                            {
                                let mut snapshot = state.snapshot.write();
                                snapshot.camera_ok = false;
                                snapshot.camera = format!("{description}（重连中）");
                            }
                            if last_ok != Some(false) {
                                state.push_event(
                                    "error",
                                    "camera",
                                    format!("摄像头掉线: {error:#}"),
                                );
                                last_ok = Some(false);
                            }
                            break;
                        }
                    }
                }
            }
            Err(error) => {
                {
                    let mut snapshot = state.snapshot.write();
                    snapshot.camera_ok = false;
                    snapshot.camera = "重连中".to_string();
                }
                if last_ok != Some(false) {
                    state.push_event("error", "camera", format!("摄像头打开失败: {error:#}"));
                    last_ok = Some(false);
                }
            }
        }
        std::thread::sleep(retry_delay);
        retry_delay = (retry_delay * 2).min(Duration::from_secs(30));
    }
}

fn detector_loop(
    state: Arc<AppState>,
    config: crate::infrastructure::config::DetectionConfig,
    model_path: PathBuf,
    camera_backend: CameraBackend,
    latest: Arc<LatestFrame>,
    processed_tx: watch::Sender<Option<Arc<ProcessedFrame>>>,
) {
    let mut force_cpu = false;
    let mut detector: Option<Box<dyn PersonDetector>> =
        match create_detector(&config, &model_path, &camera_backend, force_cpu) {
            Ok(detector) => {
                let description = detector.description();
                {
                    let mut snapshot = state.snapshot.write();
                    snapshot.detector = description.clone();
                    snapshot.detector_ok = true;
                }
                state.push_event("info", "detector", format!("检测器已加载: {description}"));
                Some(detector)
            }
            Err(error) => {
                state.snapshot.write().detector_ok = false;
                state.push_event("error", "detector", format!("检测器加载失败: {error:#}"));
                None
            }
        };
    let mut tracker = Tracker::default();
    let mut fps = 0.0_f32;
    let mut inference_ms = 0.0_f32;
    let mut last_processed_at: Option<Instant> = None;
    let mut last_start: Option<Instant> = None;
    let mut detector_failures = 0u32;
    let interval = Duration::from_millis(config.interval_ms.max(1));
    let mut cached_config = state.config();
    let mut homography = build_homography(&cached_config);

    loop {
        let mut frame = latest.wait_take();
        if let Some(last) = last_start {
            frame = latest.wait_until_replace(frame, last + interval);
        }
        let now = Instant::now();
        last_start = Some(now);
        if let Some(last) = last_processed_at {
            let instant_fps = 1.0 / now.duration_since(last).as_secs_f32().max(0.001);
            fps = if fps <= 0.0 {
                instant_fps
            } else {
                fps * 0.85 + instant_fps * 0.15
            };
        }
        last_processed_at = Some(now);
        let detect_start = Instant::now();
        let mut rebuild_detector = false;
        let detections = if let Some(detector) = detector.as_mut() {
            match detector.detect(&frame) {
                Ok(detections) => {
                    detector_failures = 0;
                    detections
                }
                Err(error) => {
                    detector_failures += 1;
                    if detector_failures <= 3 || detector_failures % 20 == 0 {
                        state.push_event("error", "detector", format!("推理失败: {error:#}"));
                    }
                    state.snapshot.write().detector_ok = false;
                    if detector_failures % 5 == 0 {
                        rebuild_detector = true;
                    }
                    Vec::new()
                }
            }
        } else {
            Vec::new()
        };
        if rebuild_detector {
            if detector_failures >= 5 {
                force_cpu = true;
            }
            state.push_event("warn", "detector", "推理连续失败，尝试重建 ONNX 会话");
            match create_detector(&config, &model_path, &camera_backend, force_cpu) {
                Ok(fresh) => {
                    let description = fresh.description();
                    {
                        let mut snapshot = state.snapshot.write();
                        snapshot.detector = description.clone();
                        snapshot.detector_ok = true;
                    }
                    detector = Some(fresh);
                    detector_failures = 0;
                    state.push_event("info", "detector", format!("检测器已重建: {description}"));
                }
                Err(error) => {
                    state.snapshot.write().detector_ok = false;
                    state.push_event("error", "detector", format!("检测器重建失败: {error:#}"));
                }
            }
        }
        let detect_ms = detect_start.elapsed().as_secs_f32() * 1000.0;
        inference_ms = if inference_ms <= 0.0 {
            detect_ms
        } else {
            inference_ms * 0.8 + detect_ms * 0.2
        };

        let boxes: Vec<(crate::domain::geometry::BBox, f32)> =
            detections.iter().map(|d| (d.bbox, d.score)).collect();
        let tracked = tracker.update(&boxes, now);
        let current_config = state.config();
        if !Arc::ptr_eq(&current_config, &cached_config) {
            cached_config = current_config;
            homography = build_homography(&cached_config);
        }
        let (track_views, targets_in_zone) = evaluate_tracks(
            &tracked,
            &cached_config,
            frame.width,
            frame.height,
            homography.as_ref(),
        );
        let active = {
            let snapshot = state.snapshot.read();
            snapshot.state == "enforcing" || snapshot.state == "warning"
        };
        {
            let mut snapshot = state.snapshot.write();
            snapshot.fps = fps;
            snapshot.inference_ms = inference_ms;
            snapshot.camera_ok = true;
            if detector.is_some() && detector_failures == 0 {
                snapshot.detector_ok = true;
            }
            snapshot.people = track_views.len();
            snapshot.targets_in_zone = targets_in_zone;
            snapshot.tracks = track_views.clone();
        }
        state.push_preview(Arc::new(PreviewJob {
            frame: frame.clone(),
            tracks: track_views.clone(),
            polygon: cached_config.zone.polygon.clone(),
            active,
        }));
        let processed = ProcessedFrame {
            processed_at: now,
            targets_in_zone,
        };
        let _ = processed_tx.send(Some(Arc::new(processed)));
    }
}

fn preview_loop(state: Arc<AppState>) {
    let mut last_encode = Instant::now()
        .checked_sub(PREVIEW_INTERVAL)
        .unwrap_or_else(Instant::now);
    loop {
        let mut job = state.wait_preview_job();
        let remaining = PREVIEW_INTERVAL.saturating_sub(last_encode.elapsed());
        if !remaining.is_zero() {
            std::thread::sleep(remaining);
            job = state.latest_preview_job().unwrap_or(job);
        }
        if !state.has_preview_clients() {
            continue;
        }
        let result = render_overlay(
            &job.frame,
            &job.polygon,
            &job.tracks,
            job.active,
            PREVIEW_MAX_WIDTH,
        )
        .and_then(|image| encode_jpeg(&image, 78));
        match result {
            Ok(jpeg) => {
                state.publish_jpeg(jpeg);
                last_encode = Instant::now();
            }
            Err(error) => warn!("预览帧编码失败: {error:#}"),
        }
    }
}

fn evaluate_tracks(
    tracked: &[TrackedBox],
    config: &Config,
    frame_w: u32,
    frame_h: u32,
    homography: Option<&GroundHomography>,
) -> (Vec<TrackView>, usize) {
    let mut views = Vec::with_capacity(tracked.len());
    let mut targets = 0usize;
    for track in tracked {
        let foot = track.bbox.foot_point();
        let foot_in_zone = point_in_polygon(
            foot.0 / frame_w as f32,
            foot.1 / frame_h as f32,
            &config.zone.polygon,
        );
        let overlap = if config.zone.use_foot_point {
            0.0
        } else {
            zone_overlap_ratio(&track.bbox, &config.zone.polygon, frame_w, frame_h)
        };
        let in_zone = if config.zone.use_foot_point {
            foot_in_zone
        } else {
            overlap >= config.zone.overlap_threshold
        };
        let (distance_m, estimated_height_cm) = if let Some(h) = homography {
            let (_, gy) = h.map(foot.0 / frame_w as f32, foot.1 / frame_h as f32);
            let distance = gy.max(0.0);
            let height = estimate_height_cm(
                track.bbox.height(),
                distance,
                frame_h as f32,
                config.calibration.vertical_fov_deg,
            );
            (Some(distance), Some(height))
        } else {
            (None, None)
        };
        let mature = track.hits >= 2;
        let qualifies = in_zone
            && mature
            && match config.policy.target_mode {
                TargetMode::AnyPerson => true,
                TargetMode::ChildHeight => match estimated_height_cm {
                    Some(height) => height <= config.policy.child_max_height_cm,
                    None => track.bbox.height() / frame_h as f32 <= 0.55,
                },
                TargetMode::ChildRatio => match (distance_m, homography.is_some()) {
                    (Some(distance), true) => {
                        let normalized = track.bbox.height() * distance
                            / config.calibration.adult_reference_distance_m.max(0.1);
                        normalized
                            <= config.calibration.adult_reference_height_px.max(1.0)
                                * config.policy.child_height_ratio
                    }
                    _ => track.bbox.height() / frame_h as f32 <= 0.55,
                },
            };
        if qualifies {
            targets += 1;
        }
        views.push(track_view(track, in_zone, estimated_height_cm, distance_m));
    }
    (views, targets)
}

fn build_homography(config: &Config) -> Option<GroundHomography> {
    if !config.calibration.enabled || config.calibration.floor_quad.len() != 4 {
        return None;
    }
    let image = [
        config.calibration.floor_quad[0],
        config.calibration.floor_quad[1],
        config.calibration.floor_quad[2],
        config.calibration.floor_quad[3],
    ];
    let ground = [
        [0.0, 0.0],
        [config.calibration.width_m, 0.0],
        [config.calibration.width_m, config.calibration.depth_m],
        [0.0, config.calibration.depth_m],
    ];
    GroundHomography::from_points(&image, &ground)
}

async fn policy_loop(
    state: Arc<AppState>,
    processed_rx: watch::Receiver<Option<Arc<ProcessedFrame>>>,
) {
    let config = state.config();
    let timing = PolicyTiming {
        trigger: Duration::from_millis(config.policy.trigger_ms),
        grace: Duration::from_millis(config.policy.grace_ms),
        repeat_warn: Duration::from_millis(config.policy.repeat_warn_ms),
        clear: Duration::from_millis(config.policy.clear_ms),
        cooldown: Duration::from_millis(config.policy.cooldown_ms),
    };
    let mut policy = PolicyEngine::new(state.is_armed(), timing);
    let mut ticker = tokio::time::interval(Duration::from_millis(100));
    let mut policy_armed = state.is_armed();
    let mut parent_active = false;
    let mut last_state = policy.state();
    let mut last_tv_retry: Option<Instant> = None;
    loop {
        ticker.tick().await;
        let now = Instant::now();
        let current = processed_rx.borrow().clone();
        let present = current
            .as_ref()
            .map(|frame| {
                now.duration_since(frame.processed_at) < Duration::from_secs(2)
                    && frame.targets_in_zone > 0
            })
            .unwrap_or(false);

        if state.is_armed() != policy_armed {
            policy_armed = state.is_armed();
            let actions = policy.set_armed(policy_armed, now);
            run_actions(&state, actions).await;
            state.push_event(
                "info",
                "policy",
                if policy_armed {
                    "已布防"
                } else {
                    "已撤防"
                },
            );
        }

        let parent_until = *state.parent_until.read();
        match parent_until {
            Some(until) if now < until => {
                if !parent_active {
                    let actions = policy.set_parent_mode(until, now);
                    run_actions(&state, actions).await;
                    parent_active = true;
                    state.push_event("info", "policy", "已进入家长模式");
                }
            }
            Some(_) => {
                state.clear_parent_mode();
                policy.clear_parent_mode(now);
                parent_active = false;
                state.push_event("info", "policy", "家长模式已结束");
            }
            None => {
                if parent_active {
                    policy.clear_parent_mode(now);
                    parent_active = false;
                }
            }
        }

        let actions = policy.update(present, now);
        if !actions.is_empty() {
            run_actions(&state, actions).await;
            last_tv_retry = Some(now);
        } else if policy.state() == PolicyState::Enforcing
            && !state.is_enforcement_ok()
            && !state.tv.is_empty()
            && last_tv_retry
                .map(|at| now.duration_since(at) >= Duration::from_secs(10))
                .unwrap_or(true)
        {
            state.push_event("warn", "tv", "电视控制未确认，正在重试");
            run_actions(&state, vec![PolicyAction::PauseTv, PolicyAction::BlockTv]).await;
            last_tv_retry = Some(now);
        }
        if policy.state() != last_state {
            state.set_state(policy.state().as_str());
            state.push_event(
                "info",
                "policy",
                format!(
                    "状态切换: {} -> {}",
                    last_state.as_str(),
                    policy.state().as_str()
                ),
            );
            last_state = policy.state();
        }
    }
}

async fn run_actions(state: &Arc<AppState>, actions: Vec<PolicyAction>) {
    let mut pause_ok: Option<bool> = None;
    let mut block_ok: Option<bool> = None;
    for action in actions {
        match action {
            PolicyAction::PlayWarning => {
                state.voice.speak_random();
                state.push_event("info", "voice", "播放语音提醒");
            }
            PolicyAction::PauseTv => {
                let results = state.tv.pause_all().await;
                if results.is_empty() {
                    state.push_event("warn", "tv", "未配置电视控制适配器，仅播放语音");
                    pause_ok = Some(false);
                } else if results.iter().any(|r| r.is_ok()) {
                    pause_ok = Some(true);
                    state.push_event("warn", "tv", "儿童仍在近区，已暂停电视");
                } else {
                    pause_ok = Some(false);
                    state.push_event("error", "tv", "暂停电视失败");
                }
            }
            PolicyAction::BlockTv => {
                let results = state.tv.block_all().await;
                if results.iter().any(|r| r.is_ok()) {
                    block_ok = Some(true);
                    state.push_event("warn", "tv", "已遮挡电视画面");
                } else {
                    block_ok = Some(false);
                    state.push_event("error", "tv", "遮挡电视失败");
                }
            }
            PolicyAction::ResumeTv => {
                let results = state.tv.resume_all().await;
                state.mark_enforcement(false);
                if results.is_empty() || results.iter().any(|r| r.is_ok()) {
                    state.push_event("info", "tv", "儿童已离开，恢复电视播放");
                }
            }
        }
    }
    if let (Some(pause), Some(block)) = (pause_ok, block_ok) {
        state.mark_enforcement(pause && block);
    }
}

pub fn spawn_health_task(state: Arc<AppState>) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(30));
        loop {
            interval.tick().await;
            state.tv.refresh_health().await;
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_frame(seq: u64) -> Frame {
        Frame {
            width: 16,
            height: 16,
            rgb: Arc::new(vec![0u8; 16 * 16 * 3]),
            seq,
            captured_at: Instant::now(),
        }
    }

    #[test]
    fn latest_frame_keeps_only_newest() {
        let latest = LatestFrame::new();
        latest.push(test_frame(1));
        latest.push(test_frame(2));
        assert_eq!(latest.wait_take().seq, 2);
    }

    #[test]
    fn wait_until_replace_prefers_newer_frame() {
        let latest = Arc::new(LatestFrame::new());
        latest.push(test_frame(1));
        let first = latest.wait_take();
        let deadline = Instant::now() + Duration::from_millis(100);
        let writer = latest.clone();
        let handle = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(20));
            writer.push(test_frame(2));
        });
        let selected = latest.wait_until_replace(first, deadline);
        handle.join().unwrap();
        assert_eq!(selected.seq, 2);
    }
}
