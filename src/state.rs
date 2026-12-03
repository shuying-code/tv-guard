use crate::audio::VoiceService;
use crate::camera::Frame;
use crate::config::Config;
use crate::event::EventLog;
use crate::geometry::BBox;
use crate::tv::{AdapterHealth, TvManager};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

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

pub struct AppState {
    pub config: RwLock<Config>,
    pub config_path: PathBuf,
    pub started_at: Instant,
    pub snapshot: RwLock<AppSnapshot>,
    pub latest_jpeg: RwLock<Vec<u8>>,
    pub latest_frame: RwLock<Option<Frame>>,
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
        Arc::new(Self {
            config: RwLock::new(config),
            config_path,
            started_at: Instant::now(),
            snapshot: RwLock::new(snapshot),
            latest_jpeg: RwLock::new(Vec::new()),
            latest_frame: RwLock::new(None),
            events,
            armed: AtomicBool::new(armed),
            enforcement_ok: AtomicBool::new(false),
            tv,
            voice,
            parent_until: RwLock::new(None),
            runtime_state_path: data_dir.join("runtime-state.json"),
        })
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
        snapshot.zone_polygon = self.config.read().zone.polygon.clone();
        snapshot.zone_configured = snapshot.zone_polygon.len() >= 3;
        snapshot
    }

    pub fn set_state(&self, state: &str) {
        self.snapshot.write().state = state.to_string();
    }

    pub fn set_tracks(&self, tracks: Vec<TrackView>, people: usize, targets_in_zone: usize) {
        let mut snapshot = self.snapshot.write();
        snapshot.tracks = tracks;
        snapshot.people = people;
        snapshot.targets_in_zone = targets_in_zone;
    }

    pub fn update_jpeg(&self, jpeg: Vec<u8>) {
        *self.latest_jpeg.write() = jpeg;
    }

    pub fn update_frame(&self, frame: Frame) {
        *self.latest_frame.write() = Some(frame);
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

pub fn track_view(
    track: &crate::tracker::TrackedBox,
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

pub fn bbox_array(bbox: &BBox) -> [f32; 4] {
    [bbox.x1, bbox.y1, bbox.x2, bbox.y2]
}
