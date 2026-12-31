use crate::domain::event::EventLog;
use crate::infrastructure::audio::VoiceService;
use crate::infrastructure::camera::Frame;
use crate::infrastructure::config::Config;
use crate::infrastructure::tv::{AdapterHealth, TvManager};
use parking_lot::{Condvar, Mutex, RwLock};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Instant;
use tokio::sync::watch;

#[derive(Debug, Clone, Serialize, Default)]
pub struct TrackView {
    pub track_id: u64,
    pub bbox: [f32; 4],
    pub in_zone: bool,
    pub score: f32,
    pub estimated_height_cm: Option<f32>,
    pub distance_m: Option<f32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AppSnapshot {
    pub state: String,
    pub armed: bool,
    pub camera: String,
    pub camera_ok: bool,
    pub detector: String,
    pub detector_ok: bool,
    pub fps: f32,
    pub inference_ms: f32,
    pub people: usize,
    pub targets_in_zone: usize,
    pub tracks: Vec<TrackView>,
    pub tv: Vec<AdapterHealth>,
    pub last_event: String,
    pub zone_configured: bool,
    pub zone_polygon: Vec<[f32; 2]>,
    pub parent_mode: bool,
    pub uptime_s: u64,
}

impl Default for AppSnapshot {
    fn default() -> Self {
        Self {
            state: "disarmed".to_string(),
            armed: false,
            camera: "未启动".to_string(),
            camera_ok: false,
            detector: "未加载".to_string(),
            detector_ok: false,
            fps: 0.0,
            inference_ms: 0.0,
            people: 0,
            targets_in_zone: 0,
            tracks: Vec::new(),
            tv: Vec::new(),
            last_event: String::new(),
            zone_configured: false,
            zone_polygon: Vec::new(),
            parent_mode: false,
            uptime_s: 0,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct RuntimeState {
    pub enforcement_active: bool,
    pub updated_at: String,
}

pub struct PreviewJob {
    pub frame: Frame,
    pub tracks: Vec<TrackView>,
    pub polygon: Vec<[f32; 2]>,
    pub active: bool,
}

pub struct AppState {
    pub config: RwLock<Arc<Config>>,
    pub config_path: PathBuf,
    pub started_at: Instant,
    pub snapshot: RwLock<AppSnapshot>,
    latest_jpeg: RwLock<Arc<[u8]>>,
    jpeg_generation: watch::Sender<u64>,
    preview_slot: Mutex<Option<Arc<PreviewJob>>>,
    preview_cv: Condvar,
    preview_clients: AtomicUsize,
    pub events: EventLog,
    pub armed: AtomicBool,
    pub enforcement_ok: AtomicBool,
    pub tv: Arc<TvManager>,
    pub voice: Arc<VoiceService>,
    pub parent_until: RwLock<Option<Instant>>,
    pub runtime_state_path: PathBuf,
}

impl AppState {
    pub fn new(
        config: Config,
        config_path: PathBuf,
        tv: Arc<TvManager>,
        voice: Arc<VoiceService>,
    ) -> Arc<Self> {
        let data_dir = config.data_dir();
        let _ = std::fs::create_dir_all(&data_dir);
        let armed = config.app.armed_on_start;
        let events = EventLog::open(&data_dir);
        let snapshot = AppSnapshot {
            armed,
            state: if armed {
                "monitoring".to_string()
            } else {
                "disarmed".to_string()
            },
            tv: tv.health_snapshot(),
            zone_configured: config.zone.polygon.len() >= 3,
            ..AppSnapshot::default()
        };
        let (jpeg_generation, _) = watch::channel(0u64);
        Arc::new(Self {
            config: RwLock::new(Arc::new(config)),
            config_path,
            started_at: Instant::now(),
            snapshot: RwLock::new(snapshot),
            latest_jpeg: RwLock::new(Arc::from(Vec::<u8>::new())),
            jpeg_generation,
            preview_slot: Mutex::new(None),
            preview_cv: Condvar::new(),
            preview_clients: AtomicUsize::new(0),
            events,
            armed: AtomicBool::new(armed),
            enforcement_ok: AtomicBool::new(false),
            tv,
            voice,
            parent_until: RwLock::new(None),
            runtime_state_path: data_dir.join("runtime-state.json"),
        })
    }

    pub fn config(&self) -> Arc<Config> {
        self.config.read().clone()
    }

    pub fn is_armed(&self) -> bool {
        self.armed.load(Ordering::Relaxed)
    }

    pub fn set_armed(&self, armed: bool) {
        self.armed.store(armed, Ordering::Relaxed);
        self.snapshot.write().armed = armed;
    }

    pub fn snapshot(&self) -> AppSnapshot {
        let mut snapshot = self.snapshot.read().clone();
        snapshot.uptime_s = self.started_at.elapsed().as_secs();
        snapshot.armed = self.is_armed();
        snapshot.tv = self.tv.health_snapshot();
        snapshot.parent_mode = self
            .parent_until
            .read()
            .map(|until| Instant::now() < until)
            .unwrap_or(false);
        let config = self.config.read();
        snapshot.zone_polygon = config.zone.polygon.clone();
        snapshot.zone_configured = snapshot.zone_polygon.len() >= 3;
        snapshot
    }

    pub fn set_state(&self, state: &str) {
        self.snapshot.write().state = state.to_string();
    }

    pub fn publish_jpeg(&self, jpeg: Vec<u8>) {
        *self.latest_jpeg.write() = Arc::from(jpeg);
        let next = self.jpeg_generation.borrow().wrapping_add(1);
        self.jpeg_generation.send_replace(next);
    }

    pub fn latest_jpeg(&self) -> Arc<[u8]> {
        self.latest_jpeg.read().clone()
    }

    pub fn subscribe_jpeg(&self) -> watch::Receiver<u64> {
        self.jpeg_generation.subscribe()
    }

    pub fn push_preview(&self, job: Arc<PreviewJob>) {
        let mut slot = self.preview_slot.lock();
        *slot = Some(job);
        if self.has_preview_clients() {
            self.preview_cv.notify_one();
        }
    }

    pub fn wait_preview_job(&self) -> Arc<PreviewJob> {
        let mut slot = self.preview_slot.lock();
        loop {
            if self.has_preview_clients() {
                if let Some(job) = slot.take() {
                    return job;
                }
            }
            self.preview_cv.wait(&mut slot);
        }
    }

    pub fn latest_preview_job(&self) -> Option<Arc<PreviewJob>> {
        self.preview_slot.lock().take()
    }

    pub fn has_preview_clients(&self) -> bool {
        self.preview_clients.load(Ordering::Relaxed) > 0
    }

    pub fn push_event(&self, level: &str, kind: &str, message: impl Into<String>) {
        let message = message.into();
        let entry = self.events.push(level, kind, message.clone());
        self.snapshot.write().last_event = format!("[{}] {}", entry.timestamp, message);
    }

    pub fn mark_enforcement(&self, active: bool) {
        self.enforcement_ok.store(active, Ordering::Relaxed);
        let runtime = RuntimeState {
            enforcement_active: active,
            updated_at: chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        };
        if let Ok(text) = serde_json::to_string_pretty(&runtime) {
            let _ = std::fs::write(&self.runtime_state_path, text);
        }
    }

    pub fn previous_enforcement_active(&self) -> bool {
        std::fs::read_to_string(&self.runtime_state_path)
            .ok()
            .and_then(|text| serde_json::from_str::<RuntimeState>(&text).ok())
            .map(|state| state.enforcement_active)
            .unwrap_or(false)
    }

    pub fn is_enforcement_ok(&self) -> bool {
        self.enforcement_ok.load(Ordering::Relaxed)
    }

    pub fn set_parent_mode(&self, duration: std::time::Duration) {
        *self.parent_until.write() = Some(Instant::now() + duration);
    }

    pub fn clear_parent_mode(&self) {
        *self.parent_until.write() = None;
    }
}

pub struct PreviewSubscription {
    state: Arc<AppState>,
}

impl PreviewSubscription {
    pub fn new(state: Arc<AppState>) -> Self {
        {
            let _slot = state.preview_slot.lock();
            state.preview_clients.fetch_add(1, Ordering::Relaxed);
        }
        state.preview_cv.notify_all();
        Self { state }
    }
}

impl Drop for PreviewSubscription {
    fn drop(&mut self) {
        self.state.preview_clients.fetch_sub(1, Ordering::Relaxed);
    }
}

pub fn track_view(
    track: &crate::domain::tracker::TrackedBox,
    in_zone: bool,
    estimated_height_cm: Option<f32>,
    distance_m: Option<f32>,
) -> TrackView {
    TrackView {
        track_id: track.track_id,
        bbox: [track.bbox.x1, track.bbox.y1, track.bbox.x2, track.bbox.y2],
        in_zone,
        score: track.score,
        estimated_height_cm,
        distance_m,
    }
}
