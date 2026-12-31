use crate::config::Config; // 引入模块 crate::config::Config
use crate::event::EventLog; // 引入模块 crate::event::EventLog
use crate::frame::Frame; // 引入模块 crate::frame::Frame
use crate::tracker::TrackedBox; // 引入模块 crate::tracker::TrackedBox
use crate::traits::{AdapterHealth, TvController, VoiceNotifier}; // 引入模块 crate::traits::
use parking_lot::{Condvar, Mutex, RwLock}; // 引入模块 parking_lot::
use serde::{Deserialize, Serialize}; // 引入模块 serde::
use std::path::PathBuf; // 引入模块 std::path::PathBuf
use std::sync::Arc; // 引入模块 std::sync::Arc
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering}; // 引入模块 std::sync::atomic::
use std::time::Instant; // 引入模块 std::time::Instant
use tokio::sync::watch; // 引入模块 tokio::sync::watch

#[derive(Debug, Clone, Serialize, Default)] // 派生常用特征实现
pub struct TrackView { // 定义结构体 TrackView
    pub track_id: u64, // 字段/参数 track_id
    pub bbox: [f32; 4], // 字段/参数 bbox
    pub in_zone: bool, // 字段/参数 in_zone
    pub score: f32, // 字段/参数 score
    pub estimated_height_cm: Option<f32>, // 字段/参数 estimated_height_cm
    pub distance_m: Option<f32>, // 字段/参数 distance_m
} // 结束代码块

#[derive(Debug, Clone, Serialize)] // 派生常用特征实现
pub struct AppSnapshot { // 定义结构体 AppSnapshot
    pub state: String, // 字段/参数 state
    pub armed: bool, // 字段/参数 armed
    pub camera: String, // 字段/参数 camera
    pub camera_ok: bool, // 字段/参数 camera_ok
    pub detector: String, // 字段/参数 detector
    pub detector_ok: bool, // 字段/参数 detector_ok
    pub fps: f32, // 字段/参数 fps
    pub inference_ms: f32, // 字段/参数 inference_ms
    pub people: usize, // 字段/参数 people
    pub targets_in_zone: usize, // 字段/参数 targets_in_zone
    pub tracks: Vec<TrackView>, // 字段/参数 tracks
    pub tv: Vec<AdapterHealth>, // 字段/参数 tv
    pub last_event: String, // 字段/参数 last_event
    pub zone_configured: bool, // 字段/参数 zone_configured
    pub zone_polygon: Vec<[f32; 2]>, // 字段/参数 zone_polygon
    pub parent_mode: bool, // 字段/参数 parent_mode
    pub uptime_s: u64, // 字段/参数 uptime_s
} // 结束代码块

impl Default for AppSnapshot { // 实现方法或特征
    fn default() -> Self { // 定义函数 default
        Self { // 构造或分支 Self
            state: "disarmed".to_string(), // 字段/参数 state
            armed: false, // 字段/参数 armed
            camera: "未启动".to_string(), // 字段/参数 camera
            camera_ok: false, // 字段/参数 camera_ok
            detector: "未加载".to_string(), // 字段/参数 detector
            detector_ok: false, // 字段/参数 detector_ok
            fps: 0.0, // 字段/参数 fps
            inference_ms: 0.0, // 字段/参数 inference_ms
            people: 0, // 字段/参数 people
            targets_in_zone: 0, // 字段/参数 targets_in_zone
            tracks: Vec::new(), // 字段/参数 tracks
            tv: Vec::new(), // 字段/参数 tv
            last_event: String::new(), // 字段/参数 last_event
            zone_configured: false, // 字段/参数 zone_configured
            zone_polygon: Vec::new(), // 字段/参数 zone_polygon
            parent_mode: false, // 字段/参数 parent_mode
            uptime_s: 0, // 字段/参数 uptime_s
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[derive(Debug, Serialize, Deserialize, Default)] // 派生常用特征实现
pub struct RuntimeState { // 定义结构体 RuntimeState
    pub enforcement_active: bool, // 字段/参数 enforcement_active
    pub updated_at: String, // 字段/参数 updated_at
} // 结束代码块

pub struct PreviewJob { // 定义结构体 PreviewJob
    pub frame: Frame, // 字段/参数 frame
    pub tracks: Vec<TrackView>, // 字段/参数 tracks
    pub polygon: Vec<[f32; 2]>, // 字段/参数 polygon
    pub active: bool, // 字段/参数 active
} // 结束代码块

pub struct AppState { // 定义结构体 AppState
    pub config: RwLock<Arc<Config>>, // 字段/参数 config
    pub config_path: PathBuf, // 字段/参数 config_path
    pub started_at: Instant, // 字段/参数 started_at
    pub snapshot: RwLock<AppSnapshot>, // 字段/参数 snapshot
    latest_jpeg: RwLock<Arc<[u8]>>, // 字段/参数 latest_jpeg
    jpeg_generation: watch::Sender<u64>, // 字段/参数 jpeg_generation
    preview_slot: Mutex<Option<Arc<PreviewJob>>>, // 字段/参数 preview_slot
    preview_cv: Condvar, // 字段/参数 preview_cv
    preview_clients: AtomicUsize, // 字段/参数 preview_clients
    pub events: EventLog, // 字段/参数 events
    pub armed: AtomicBool, // 字段/参数 armed
    pub enforcement_ok: AtomicBool, // 字段/参数 enforcement_ok
    pub tv: Arc<dyn TvController>, // 字段/参数 tv
    pub voice: Arc<dyn VoiceNotifier>, // 字段/参数 voice
    pub parent_until: RwLock<Option<Instant>>, // 字段/参数 parent_until
    pub runtime_state_path: PathBuf, // 字段/参数 runtime_state_path
} // 结束代码块

impl AppState { // 实现方法或特征
    pub fn new( // 定义公开函数 new
        config: Config, // 字段/参数 config
        config_path: PathBuf, // 字段/参数 config_path
        tv: Arc<dyn TvController>, // 字段/参数 tv
        voice: Arc<dyn VoiceNotifier>, // 字段/参数 voice
    ) -> Arc<Self> { // 执行语句
        let data_dir = config.data_dir(); // 绑定变量 data_dir
        let _ = std::fs::create_dir_all(&data_dir); // 绑定变量 _
        let armed = config.app.armed_on_start; // 绑定变量 armed
        let events = EventLog::open(&data_dir); // 绑定变量 events
        let snapshot = AppSnapshot { // 绑定变量 snapshot
            armed, // 传入或列举 armed
            state: if armed { // 字段/参数 state
                "monitoring".to_string() // 执行语句
            } else { // 否则分支
                "disarmed".to_string() // 执行语句
            }, // 结束代码块
            tv: tv.health_snapshot(), // 字段/参数 tv
            zone_configured: config.zone.polygon.len() >= 3, // 字段/参数 zone_configured
            ..AppSnapshot::default() // 链式调用
        }; // 结束代码块
        let (jpeg_generation, _) = watch::channel(0u64); // 解构绑定变量
        Arc::new(Self { // 执行语句
            config: RwLock::new(Arc::new(config)), // 字段/参数 config
            config_path, // 传入或列举 config_path
            started_at: Instant::now(), // 字段/参数 started_at
            snapshot: RwLock::new(snapshot), // 字段/参数 snapshot
            latest_jpeg: RwLock::new(Arc::from(Vec::<u8>::new())), // 字段/参数 latest_jpeg
            jpeg_generation, // 传入或列举 jpeg_generation
            preview_slot: Mutex::new(None), // 字段/参数 preview_slot
            preview_cv: Condvar::new(), // 字段/参数 preview_cv
            preview_clients: AtomicUsize::new(0), // 字段/参数 preview_clients
            events, // 传入或列举 events
            armed: AtomicBool::new(armed), // 字段/参数 armed
            enforcement_ok: AtomicBool::new(false), // 字段/参数 enforcement_ok
            tv, // 传入或列举 tv
            voice, // 传入或列举 voice
            parent_until: RwLock::new(None), // 字段/参数 parent_until
            runtime_state_path: data_dir.join("runtime-state.json"), // 字段/参数 runtime_state_path
        }) // 结束代码块
    } // 结束代码块

    pub fn config(&self) -> Arc<Config> { // 定义公开函数 config
        self.config.read().clone() // 执行语句
    } // 结束代码块

    pub fn is_armed(&self) -> bool { // 定义公开函数 is_armed
        self.armed.load(Ordering::Relaxed) // 执行语句
    } // 结束代码块

    pub fn set_armed(&self, armed: bool) { // 定义公开函数 set_armed
        self.armed.store(armed, Ordering::Relaxed); // 执行语句
        self.snapshot.write().armed = armed; // 赋值 self.snapshot.write()...
    } // 结束代码块

    pub fn snapshot(&self) -> AppSnapshot { // 定义公开函数 snapshot
        let mut snapshot = self.snapshot.read().clone(); // 声明可变变量 snapshot
        snapshot.uptime_s = self.started_at.elapsed().as_secs(); // 赋值 snapshot.uptime_s
        snapshot.armed = self.is_armed(); // 赋值 snapshot.armed
        snapshot.tv = self.tv.health_snapshot(); // 赋值 snapshot.tv
        snapshot.parent_mode = self // 赋值 snapshot.parent_mode
            .parent_until // 调用方法 parent_until
            .read() // 调用方法 read
            .map(|until| Instant::now() < until) // 映射转换值
            .unwrap_or(false); // 调用方法 unwrap_or
        let config = self.config.read(); // 绑定变量 config
        snapshot.zone_polygon = config.zone.polygon.clone(); // 赋值 snapshot.zone_polygon
        snapshot.zone_configured = snapshot.zone_polygon.len() >= 3; // 赋值 snapshot.zone_configured
        snapshot // 执行语句
    } // 结束代码块

    pub fn set_state(&self, state: &str) { // 定义公开函数 set_state
        self.snapshot.write().state = state.to_string(); // 赋值 self.snapshot.write()...
    } // 结束代码块

    pub fn publish_jpeg(&self, jpeg: Vec<u8>) { // 定义公开函数 publish_jpeg
        *self.latest_jpeg.write() = Arc::from(jpeg); // 赋值 *self.latest_jpeg.wri...
        let next = self.jpeg_generation.borrow().wrapping_add(1); // 绑定变量 next
        self.jpeg_generation.send_replace(next); // 执行语句
    } // 结束代码块

    pub fn latest_jpeg(&self) -> Arc<[u8]> { // 定义公开函数 latest_jpeg
        self.latest_jpeg.read().clone() // 执行语句
    } // 结束代码块

    pub fn subscribe_jpeg(&self) -> watch::Receiver<u64> { // 定义公开函数 subscribe_jpeg
        self.jpeg_generation.subscribe() // 执行语句
    } // 结束代码块

    pub fn push_preview(&self, job: Arc<PreviewJob>) { // 定义公开函数 push_preview
        let mut slot = self.preview_slot.lock(); // 声明可变变量 slot
        *slot = Some(job); // 赋值 *slot
        if self.has_preview_clients() { // 条件判断
            self.preview_cv.notify_one(); // 执行语句
        } // 结束代码块
    } // 结束代码块

    pub fn wait_preview_job(&self) -> Arc<PreviewJob> { // 定义公开函数 wait_preview_job
        let mut slot = self.preview_slot.lock(); // 声明可变变量 slot
        loop { // 持续循环
            if self.has_preview_clients() { // 条件判断
                if let Some(job) = slot.take() { // 模式匹配条件分支
                    return job; // 返回结果
                } // 结束代码块
            } // 结束代码块
            self.preview_cv.wait(&mut slot); // 执行语句
        } // 结束代码块
    } // 结束代码块

    pub fn latest_preview_job(&self) -> Option<Arc<PreviewJob>> { // 定义公开函数 latest_preview_job
        self.preview_slot.lock().take() // 执行语句
    } // 结束代码块

    pub fn has_preview_clients(&self) -> bool { // 定义公开函数 has_preview_clients
        self.preview_clients.load(Ordering::Relaxed) > 0 // 执行语句
    } // 结束代码块

    pub fn push_event(&self, level: &str, kind: &str, message: impl Into<String>) { // 定义公开函数 push_event
        let message = message.into(); // 绑定变量 message
        let entry = self.events.push(level, kind, message.clone()); // 绑定变量 entry
        self.snapshot.write().last_event = format!("[{}] {}", entry.timestamp, message); // 赋值 self.snapshot.write()...
    } // 结束代码块

    pub fn mark_enforcement(&self, active: bool) { // 定义公开函数 mark_enforcement
        self.enforcement_ok.store(active, Ordering::Relaxed); // 执行语句
        let runtime = RuntimeState { // 绑定变量 runtime
            enforcement_active: active, // 字段/参数 enforcement_active
            updated_at: chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string(), // 字段/参数 updated_at
        }; // 结束代码块
        if let Ok(text) = serde_json::to_string_pretty(&runtime) { // 模式匹配条件分支
            let _ = std::fs::write(&self.runtime_state_path, text); // 绑定变量 _
        } // 结束代码块
    } // 结束代码块

    pub fn previous_enforcement_active(&self) -> bool { // 定义公开函数 previous_enforcement_active
        std::fs::read_to_string(&self.runtime_state_path) // 字段/参数 std
            .ok() // 调用方法 ok
            .and_then(|text| serde_json::from_str::<RuntimeState>(&text).ok()) // 映射转换值
            .map(|state| state.enforcement_active) // 映射转换值
            .unwrap_or(false) // 调用方法 unwrap_or
    } // 结束代码块

    pub fn is_enforcement_ok(&self) -> bool { // 定义公开函数 is_enforcement_ok
        self.enforcement_ok.load(Ordering::Relaxed) // 执行语句
    } // 结束代码块

    pub fn set_parent_mode(&self, duration: std::time::Duration) { // 定义公开函数 set_parent_mode
        *self.parent_until.write() = Some(Instant::now() + duration); // 赋值 *self.parent_until.wr...
    } // 结束代码块

    pub fn clear_parent_mode(&self) { // 定义公开函数 clear_parent_mode
        *self.parent_until.write() = None; // 赋值 *self.parent_until.wr...
    } // 结束代码块
} // 结束代码块

pub struct PreviewSubscription { // 定义结构体 PreviewSubscription
    state: Arc<AppState>, // 字段/参数 state
} // 结束代码块

impl PreviewSubscription { // 实现方法或特征
    pub fn new(state: Arc<AppState>) -> Self { // 定义公开函数 new
        { // 开始代码块
            let _slot = state.preview_slot.lock(); // 绑定变量 _slot
            state.preview_clients.fetch_add(1, Ordering::Relaxed); // 执行语句
        } // 结束代码块
        state.preview_cv.notify_all(); // 执行语句
        Self { state } // 构造或分支 Self
    } // 结束代码块
} // 结束代码块

impl Drop for PreviewSubscription { // 实现方法或特征
    fn drop(&mut self) { // 定义函数 drop
        self.state.preview_clients.fetch_sub(1, Ordering::Relaxed); // 执行语句
    } // 结束代码块
} // 结束代码块

pub fn track_view( // 定义公开函数 track_view
    track: &TrackedBox, // 字段/参数 track
    in_zone: bool, // 字段/参数 in_zone
    estimated_height_cm: Option<f32>, // 字段/参数 estimated_height_cm
    distance_m: Option<f32>, // 字段/参数 distance_m
) -> TrackView { // 执行语句
    TrackView { // 构造或分支 TrackView
        track_id: track.track_id, // 字段/参数 track_id
        bbox: [track.bbox.x1, track.bbox.y1, track.bbox.x2, track.bbox.y2], // 字段/参数 bbox
        in_zone, // 传入或列举 in_zone
        score: track.score, // 字段/参数 score
        estimated_height_cm, // 传入或列举 estimated_height_cm
        distance_m, // 传入或列举 distance_m
    } // 结束代码块
} // 结束代码块
