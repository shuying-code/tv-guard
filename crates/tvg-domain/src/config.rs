use anyhow::{Context, Result, bail}; // 引入模块 anyhow::
use serde::{Deserialize, Serialize}; // 引入模块 serde::
use std::path::{Path, PathBuf}; // 引入模块 std::path::

#[derive(Debug, Clone, Serialize, Deserialize, Default)] // 派生常用特征实现
#[serde(deny_unknown_fields, default)] // 序列化/反序列化属性
pub struct Config { // 定义结构体 Config
    pub app: AppConfig, // 字段/参数 app
    pub camera: CameraConfig, // 字段/参数 camera
    pub detection: DetectionConfig, // 字段/参数 detection
    pub zone: ZoneConfig, // 字段/参数 zone
    pub calibration: CalibrationConfig, // 字段/参数 calibration
    pub policy: PolicyConfig, // 字段/参数 policy
    pub voice: VoiceConfig, // 字段/参数 voice
    pub tv: TvConfig, // 字段/参数 tv
    pub web: WebConfig, // 字段/参数 web
    pub logging: LoggingConfig, // 字段/参数 logging
    pub privacy: PrivacyConfig, // 字段/参数 privacy
} // 结束代码块

#[derive(Debug, Clone, Serialize, Deserialize)] // 派生常用特征实现
#[serde(deny_unknown_fields, default)] // 序列化/反序列化属性
pub struct AppConfig { // 定义结构体 AppConfig
    pub name: String, // 字段/参数 name
    pub data_dir: String, // 字段/参数 data_dir
    pub armed_on_start: bool, // 字段/参数 armed_on_start
    pub log_level: String, // 字段/参数 log_level
} // 结束代码块

impl Default for AppConfig { // 实现方法或特征
    fn default() -> Self { // 定义函数 default
        Self { // 构造或分支 Self
            name: "电视护眼守卫".to_string(), // 字段/参数 name
            data_dir: "%LOCALAPPDATA%/tv-guard".to_string(), // 字段/参数 data_dir
            armed_on_start: true, // 字段/参数 armed_on_start
            log_level: "info".to_string(), // 字段/参数 log_level
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)] // 派生常用特征实现
#[serde(rename_all = "snake_case")] // 序列化/反序列化属性
pub enum CameraBackend { // 定义枚举 CameraBackend
    Msmf, // 构造或分支 Msmf
    Rtsp, // 构造或分支 Rtsp
    Mock, // 构造或分支 Mock
} // 结束代码块

impl Default for CameraBackend { // 实现方法或特征
    fn default() -> Self { // 定义函数 default
        Self::Msmf // 执行语句
    } // 结束代码块
} // 结束代码块

#[derive(Debug, Clone, Serialize, Deserialize)] // 派生常用特征实现
#[serde(deny_unknown_fields, default)] // 序列化/反序列化属性
pub struct CameraConfig { // 定义结构体 CameraConfig
    pub backend: CameraBackend, // 字段/参数 backend
    pub index: u32, // 字段/参数 index
    pub width: u32, // 字段/参数 width
    pub height: u32, // 字段/参数 height
    pub fps: u32, // 字段/参数 fps
    pub rtsp_url: String, // 字段/参数 rtsp_url
    pub ffmpeg_path: String, // 字段/参数 ffmpeg_path
} // 结束代码块

impl Default for CameraConfig { // 实现方法或特征
    fn default() -> Self { // 定义函数 default
        Self { // 构造或分支 Self
            backend: CameraBackend::Msmf, // 字段/参数 backend
            index: 0, // 字段/参数 index
            width: 640, // 字段/参数 width
            height: 480, // 字段/参数 height
            fps: 15, // 字段/参数 fps
            rtsp_url: String::new(), // 字段/参数 rtsp_url
            ffmpeg_path: "ffmpeg".to_string(), // 字段/参数 ffmpeg_path
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[derive(Debug, Clone, Serialize, Deserialize)] // 派生常用特征实现
#[serde(deny_unknown_fields, default)] // 序列化/反序列化属性
pub struct DetectionConfig { // 定义结构体 DetectionConfig
    pub model_path: String, // 字段/参数 model_path
    pub confidence: f32, // 字段/参数 confidence
    pub nms_iou: f32, // 字段/参数 nms_iou
    pub input_size: u32, // 字段/参数 input_size
    pub intra_threads: usize, // 字段/参数 intra_threads
    pub interval_ms: u64, // 字段/参数 interval_ms
    pub min_box_area_ratio: f32, // 字段/参数 min_box_area_ratio
    pub execution_provider: String, // 字段/参数 execution_provider
} // 结束代码块

impl Default for DetectionConfig { // 实现方法或特征
    fn default() -> Self { // 定义函数 default
        Self { // 构造或分支 Self
            model_path: "models/yolov8n.onnx".to_string(), // 字段/参数 model_path
            confidence: 0.35, // 字段/参数 confidence
            nms_iou: 0.45, // 字段/参数 nms_iou
            input_size: 640, // 字段/参数 input_size
            intra_threads: 4, // 字段/参数 intra_threads
            interval_ms: 100, // 字段/参数 interval_ms
            min_box_area_ratio: 0.002, // 字段/参数 min_box_area_ratio
            execution_provider: "auto".to_string(), // 字段/参数 execution_provider
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[derive(Debug, Clone, Serialize, Deserialize)] // 派生常用特征实现
#[serde(deny_unknown_fields, default)] // 序列化/反序列化属性
pub struct ZoneConfig { // 定义结构体 ZoneConfig
    pub polygon: Vec<[f32; 2]>, // 字段/参数 polygon
    pub use_foot_point: bool, // 字段/参数 use_foot_point
    pub overlap_threshold: f32, // 字段/参数 overlap_threshold
} // 结束代码块

impl Default for ZoneConfig { // 实现方法或特征
    fn default() -> Self { // 定义函数 default
        Self { // 构造或分支 Self
            polygon: vec![[0.14, 0.55], [0.86, 0.55], [0.96, 1.0], [0.04, 1.0]], // 字段/参数 polygon
            use_foot_point: true, // 字段/参数 use_foot_point
            overlap_threshold: 0.35, // 字段/参数 overlap_threshold
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[derive(Debug, Clone, Serialize, Deserialize)] // 派生常用特征实现
#[serde(deny_unknown_fields, default)] // 序列化/反序列化属性
pub struct CalibrationConfig { // 定义结构体 CalibrationConfig
    pub enabled: bool, // 字段/参数 enabled
    pub floor_quad: Vec<[f32; 2]>, // 字段/参数 floor_quad
    pub width_m: f32, // 字段/参数 width_m
    pub depth_m: f32, // 字段/参数 depth_m
    pub camera_height_m: f32, // 字段/参数 camera_height_m
    pub vertical_fov_deg: f32, // 字段/参数 vertical_fov_deg
    pub adult_reference_height_px: f32, // 字段/参数 adult_reference_height_px
    pub adult_reference_distance_m: f32, // 字段/参数 adult_reference_distance_m
} // 结束代码块

impl Default for CalibrationConfig { // 实现方法或特征
    fn default() -> Self { // 定义函数 default
        Self { // 构造或分支 Self
            enabled: false, // 字段/参数 enabled
            floor_quad: vec![[0.18, 0.62], [0.82, 0.62], [0.94, 0.94], [0.06, 0.94]], // 字段/参数 floor_quad
            width_m: 2.0, // 字段/参数 width_m
            depth_m: 1.5, // 字段/参数 depth_m
            camera_height_m: 1.1, // 字段/参数 camera_height_m
            vertical_fov_deg: 60.0, // 字段/参数 vertical_fov_deg
            adult_reference_height_px: 260.0, // 字段/参数 adult_reference_height_px
            adult_reference_distance_m: 1.5, // 字段/参数 adult_reference_distance_m
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)] // 派生常用特征实现
#[serde(rename_all = "snake_case")] // 序列化/反序列化属性
pub enum TargetMode { // 定义枚举 TargetMode
    AnyPerson, // 构造或分支 AnyPerson
    ChildHeight, // 构造或分支 ChildHeight
    ChildRatio, // 构造或分支 ChildRatio
} // 结束代码块

impl Default for TargetMode { // 实现方法或特征
    fn default() -> Self { // 定义函数 default
        Self::AnyPerson // 执行语句
    } // 结束代码块
} // 结束代码块

#[derive(Debug, Clone, Serialize, Deserialize)] // 派生常用特征实现
#[serde(deny_unknown_fields, default)] // 序列化/反序列化属性
pub struct PolicyConfig { // 定义结构体 PolicyConfig
    pub target_mode: TargetMode, // 字段/参数 target_mode
    pub child_max_height_cm: f32, // 字段/参数 child_max_height_cm
    pub child_height_ratio: f32, // 字段/参数 child_height_ratio
    pub trigger_ms: u64, // 字段/参数 trigger_ms
    pub grace_ms: u64, // 字段/参数 grace_ms
    pub repeat_warn_ms: u64, // 字段/参数 repeat_warn_ms
    pub clear_ms: u64, // 字段/参数 clear_ms
    pub cooldown_ms: u64, // 字段/参数 cooldown_ms
    pub parent_hold_ms: u64, // 字段/参数 parent_hold_ms
} // 结束代码块

impl Default for PolicyConfig { // 实现方法或特征
    fn default() -> Self { // 定义函数 default
        Self { // 构造或分支 Self
            target_mode: TargetMode::AnyPerson, // 字段/参数 target_mode
            child_max_height_cm: 135.0, // 字段/参数 child_max_height_cm
            child_height_ratio: 0.85, // 字段/参数 child_height_ratio
            trigger_ms: 1000, // 字段/参数 trigger_ms
            grace_ms: 8000, // 字段/参数 grace_ms
            repeat_warn_ms: 15000, // 字段/参数 repeat_warn_ms
            clear_ms: 3000, // 字段/参数 clear_ms
            cooldown_ms: 10000, // 字段/参数 cooldown_ms
            parent_hold_ms: 1_800_000, // 字段/参数 parent_hold_ms
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[derive(Debug, Clone, Serialize, Deserialize)] // 派生常用特征实现
#[serde(deny_unknown_fields, default)] // 序列化/反序列化属性
pub struct VoiceConfig { // 定义结构体 VoiceConfig
    pub enabled: bool, // 字段/参数 enabled
    pub engine: String, // 字段/参数 engine
    pub voice_name: String, // 字段/参数 voice_name
    pub rate: i32, // 字段/参数 rate
    pub volume: f32, // 字段/参数 volume
    pub messages: Vec<String>, // 字段/参数 messages
} // 结束代码块

impl Default for VoiceConfig { // 实现方法或特征
    fn default() -> Self { // 定义函数 default
        Self { // 构造或分支 Self
            enabled: true, // 字段/参数 enabled
            engine: "sapi".to_string(), // 字段/参数 engine
            voice_name: "Microsoft Huihui".to_string(), // 字段/参数 voice_name
            rate: 0, // 字段/参数 rate
            volume: 0.9, // 字段/参数 volume
            messages: vec![ // 字段/参数 messages
                "小朋友，离电视远一点，保护眼睛哦。".to_string(), // 执行语句
                "请后退，坐到沙发上看电视。".to_string(), // 执行语句
                "太近啦，往后退三步再看。".to_string(), // 执行语句
            ], // 结束代码块
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[derive(Debug, Clone, Serialize, Deserialize, Default)] // 派生常用特征实现
#[serde(deny_unknown_fields, default)] // 序列化/反序列化属性
pub struct TvConfig { // 定义结构体 TvConfig
    pub targets: Vec<TvTargetConfig>, // 字段/参数 targets
} // 结束代码块

#[derive(Debug, Clone, Serialize, Deserialize)] // 派生常用特征实现
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)] // 序列化/反序列化属性
pub enum TvTargetConfig { // 定义枚举 TvTargetConfig
    AndroidAdb { // 构造或分支 AndroidAdb
        #[serde(default = "default_target_name")] // 序列化/反序列化属性
        name: String, // 字段/参数 name
        #[serde(default)] // 序列化/反序列化属性
        serial: String, // 字段/参数 serial
        #[serde(default = "default_adb_path")] // 序列化/反序列化属性
        adb_path: String, // 字段/参数 adb_path
        #[serde(default = "default_pause_keycode")] // 序列化/反序列化属性
        pause_keycode: u32, // 字段/参数 pause_keycode
        #[serde(default = "default_play_keycode")] // 序列化/反序列化属性
        play_keycode: u32, // 字段/参数 play_keycode
        #[serde(default = "default_block_mode")] // 序列化/反序列化属性
        block_mode: String, // 字段/参数 block_mode
        #[serde(default = "default_true")] // 序列化/反序列化属性
        restore_app: bool, // 字段/参数 restore_app
        #[serde(default = "default_image_path")] // 序列化/反序列化属性
        blocker_image: String, // 字段/参数 blocker_image
    }, // 结束代码块
    Roku { // 构造或分支 Roku
        #[serde(default = "default_target_name")] // 序列化/反序列化属性
        name: String, // 字段/参数 name
        host: String, // 字段/参数 host
        #[serde(default)] // 序列化/反序列化属性
        app_id: String, // 字段/参数 app_id
        #[serde(default = "default_http_timeout")] // 序列化/反序列化属性
        timeout_ms: u64, // 字段/参数 timeout_ms
    }, // 结束代码块
    Http { // 构造或分支 Http
        #[serde(default = "default_target_name")] // 序列化/反序列化属性
        name: String, // 字段/参数 name
        #[serde(default)] // 序列化/反序列化属性
        pause_url: String, // 字段/参数 pause_url
        #[serde(default)] // 序列化/反序列化属性
        block_url: String, // 字段/参数 block_url
        #[serde(default)] // 序列化/反序列化属性
        resume_url: String, // 字段/参数 resume_url
        #[serde(default = "default_http_timeout")] // 序列化/反序列化属性
        timeout_ms: u64, // 字段/参数 timeout_ms
    }, // 结束代码块
    Command { // 构造或分支 Command
        #[serde(default = "default_target_name")] // 序列化/反序列化属性
        name: String, // 字段/参数 name
        #[serde(default)] // 序列化/反序列化属性
        pause_cmd: String, // 字段/参数 pause_cmd
        #[serde(default)] // 序列化/反序列化属性
        block_cmd: String, // 字段/参数 block_cmd
        #[serde(default)] // 序列化/反序列化属性
        resume_cmd: String, // 字段/参数 resume_cmd
        #[serde(default = "default_command_timeout")] // 序列化/反序列化属性
        timeout_ms: u64, // 字段/参数 timeout_ms
    }, // 结束代码块
    Mock { // 构造或分支 Mock
        #[serde(default = "default_target_name")] // 序列化/反序列化属性
        name: String, // 字段/参数 name
    }, // 结束代码块
} // 结束代码块

fn default_target_name() -> String { // 定义函数 default_target_name
    "电视".to_string() // 执行语句
} // 结束代码块
fn default_adb_path() -> String { // 定义函数 default_adb_path
    "adb".to_string() // 执行语句
} // 结束代码块
fn default_pause_keycode() -> u32 { // 定义函数 default_pause_keycode
    127 // 执行语句
} // 结束代码块
fn default_play_keycode() -> u32 { // 定义函数 default_play_keycode
    126 // 执行语句
} // 结束代码块
fn default_block_mode() -> String { // 定义函数 default_block_mode
    "home".to_string() // 执行语句
} // 结束代码块
fn default_true() -> bool { // 定义函数 default_true
    true // 布尔常量值
} // 结束代码块
fn default_image_path() -> String { // 定义函数 default_image_path
    "assets/block-screen.png".to_string() // 执行语句
} // 结束代码块
fn default_http_timeout() -> u64 { // 定义函数 default_http_timeout
    3000 // 执行语句
} // 结束代码块
fn default_command_timeout() -> u64 { // 定义函数 default_command_timeout
    4000 // 执行语句
} // 结束代码块

#[derive(Debug, Clone, Serialize, Deserialize)] // 派生常用特征实现
#[serde(deny_unknown_fields, default)] // 序列化/反序列化属性
pub struct WebConfig { // 定义结构体 WebConfig
    pub bind: String, // 字段/参数 bind
    pub port: u16, // 字段/参数 port
    pub auth_token: String, // 字段/参数 auth_token
} // 结束代码块

impl Default for WebConfig { // 实现方法或特征
    fn default() -> Self { // 定义函数 default
        Self { // 构造或分支 Self
            bind: "127.0.0.1".to_string(), // 字段/参数 bind
            port: 47831, // 字段/参数 port
            auth_token: String::new(), // 字段/参数 auth_token
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[derive(Debug, Clone, Serialize, Deserialize)] // 派生常用特征实现
#[serde(deny_unknown_fields, default)] // 序列化/反序列化属性
pub struct LoggingConfig { // 定义结构体 LoggingConfig
    pub dir: String, // 字段/参数 dir
    pub level: String, // 字段/参数 level
    pub retain_days: u32, // 字段/参数 retain_days
} // 结束代码块

impl Default for LoggingConfig { // 实现方法或特征
    fn default() -> Self { // 定义函数 default
        Self { // 构造或分支 Self
            dir: "logs".to_string(), // 字段/参数 dir
            level: "info".to_string(), // 字段/参数 level
            retain_days: 7, // 字段/参数 retain_days
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[derive(Debug, Clone, Serialize, Deserialize, Default)] // 派生常用特征实现
#[serde(deny_unknown_fields, default)] // 序列化/反序列化属性
pub struct PrivacyConfig { // 定义结构体 PrivacyConfig
    pub save_snapshots: bool, // 字段/参数 save_snapshots
} // 结束代码块

impl Config { // 实现方法或特征
    pub fn load(path: &Path) -> Result<Self> { // 定义公开函数 load
        let raw = std::fs::read_to_string(path) // 绑定变量 raw
            .with_context(|| format!("读取配置文件失败: {}", path.display()))?; // 错误处理与转换
        let config: Config = toml::from_str(&raw) // 绑定变量 config
            .with_context(|| format!("解析配置文件失败: {}", path.display()))?; // 错误处理与转换
        config.validate()?; // 错误向上传播
        Ok(config) // 返回成功结果
    } // 结束代码块

    pub fn save(&self, path: &Path) -> Result<()> { // 定义公开函数 save
        let text = toml::to_string_pretty(self).context("序列化配置失败")?; // 绑定变量 text
        if let Some(parent) = path.parent() { // 模式匹配条件分支
            std::fs::create_dir_all(parent)?; // 字段/参数 std
        } // 结束代码块
        std::fs::write(path, text).with_context(|| format!("写入配置失败: {}", path.display()))?; // 字段/参数 std
        Ok(()) // 返回成功结果
    } // 结束代码块

    pub fn validate(&self) -> Result<()> { // 定义公开函数 validate
        if self.camera.width == 0 || self.camera.height == 0 { // 条件判断
            bail!("camera.width / camera.height 必须大于 0"); // 立即返回错误
        } // 结束代码块
        if self.camera.fps == 0 { // 条件判断
            bail!("camera.fps 必须大于 0"); // 立即返回错误
        } // 结束代码块
        if self.camera.backend == CameraBackend::Rtsp && self.camera.rtsp_url.trim().is_empty() { // 条件判断
            bail!("camera.backend = rtsp 时必须配置 camera.rtsp_url"); // 立即返回错误
        } // 结束代码块
        if !(0.0..=1.0).contains(&self.detection.confidence) { // 条件判断
            bail!("detection.confidence 必须在 0..1 之间"); // 立即返回错误
        } // 结束代码块
        if !(0.0..=1.0).contains(&self.detection.nms_iou) { // 条件判断
            bail!("detection.nms_iou 必须在 0..1 之间"); // 立即返回错误
        } // 结束代码块
        if self.detection.input_size < 64 || !self.detection.input_size.is_multiple_of(32) { // 条件判断
            bail!("detection.input_size 必须是 32 的倍数且不小于 64"); // 立即返回错误
        } // 结束代码块
        if !matches!( // 条件判断
            self.detection.execution_provider.as_str(), // 执行语句
            "auto" | "cpu" | "directml" // 执行语句
        ) { // 执行语句
            bail!("detection.execution_provider 必须是 auto、cpu 或 directml"); // 立即返回错误
        } // 结束代码块
        if self.zone.polygon.len() < 3 { // 条件判断
            bail!("zone.polygon 至少需要 3 个点"); // 立即返回错误
        } // 结束代码块
        for point in &self.zone.polygon { // 遍历循环
            if !(0.0..=1.0).contains(&point[0]) || !(0.0..=1.0).contains(&point[1]) { // 条件判断
                bail!("zone.polygon 坐标必须归一化到 0..1"); // 立即返回错误
            } // 结束代码块
        } // 结束代码块
        if self.policy.trigger_ms < 100 || self.policy.grace_ms < 500 { // 条件判断
            bail!("policy.trigger_ms/grace_ms 过小"); // 立即返回错误
        } // 结束代码块
        if self.voice.enabled && self.voice.messages.is_empty() { // 条件判断
            bail!("voice.enabled = true 时 voice.messages 不能为空"); // 立即返回错误
        } // 结束代码块
        if !self.web.bind.starts_with("127.") // 条件判断
            && self.web.bind != "::1" // 执行语句
            && self.web.bind != "localhost" // 执行语句
            && self.web.auth_token.trim().is_empty() // 执行语句
        { // 开始代码块
            bail!("web.bind 非回环地址时必须设置 web.auth_token"); // 立即返回错误
        } // 结束代码块
        Ok(()) // 返回成功结果
    } // 结束代码块

    pub fn data_dir(&self) -> PathBuf { // 定义公开函数 data_dir
        expand_path(&self.app.data_dir) // 调用 expand_path
    } // 结束代码块

    pub fn log_dir(&self) -> PathBuf { // 定义公开函数 log_dir
        expand_path(&self.logging.dir) // 调用 expand_path
    } // 结束代码块

    /// 模型路径：绝对路径原样返回；相对路径相对于配置文件所在目录。
    pub fn model_path(&self, config_path: &Path) -> PathBuf { // 定义公开函数 model_path
        let model = PathBuf::from(&self.detection.model_path); // 绑定变量 model
        if model.is_absolute() { // 条件判断
            model // 执行语句
        } else { // 否则分支
            config_path // 执行语句
                .parent() // 调用方法 parent
                .unwrap_or_else(|| Path::new(".")) // 调用方法 unwrap_or_else
                .join(model) // 调用方法 join
        } // 结束代码块
    } // 结束代码块

    pub fn redacted(&self) -> Config { // 定义公开函数 redacted
        let mut clone = self.clone(); // 声明可变变量 clone
        clone.web.auth_token.clear(); // 执行语句
        clone // 执行语句
    } // 结束代码块
} // 结束代码块

pub fn expand_path(value: &str) -> PathBuf { // 定义公开函数 expand_path
    let mut expanded = value.to_string(); // 声明可变变量 expanded
    if let Ok(local_appdata) = std::env::var("LOCALAPPDATA") { // 模式匹配条件分支
        expanded = expanded.replace("%LOCALAPPDATA%", &local_appdata); // 赋值 expanded
        expanded = expanded.replace("${LOCALAPPDATA}", &local_appdata); // 赋值 expanded
    } // 结束代码块
    if let Ok(appdata) = std::env::var("APPDATA") { // 模式匹配条件分支
        expanded = expanded.replace("%APPDATA%", &appdata); // 赋值 expanded
    } // 结束代码块
    if let Some(home) = std::env::var_os("USERPROFILE") { // 模式匹配条件分支
        let home = home.to_string_lossy(); // 绑定变量 home
        if expanded == "~" { // 条件判断
            expanded = home.to_string(); // 赋值 expanded
        } else if let Some(rest) = expanded.strip_prefix("~/") { // 否则若满足条件
            expanded = format!("{home}/{rest}"); // 赋值 expanded
        } // 结束代码块
    } // 结束代码块
    PathBuf::from(expanded) // 执行语句
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn default_config_is_valid() { // 定义函数 default_config_is_valid
        Config::default().validate().unwrap(); // 执行语句
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn example_config_parses() { // 定义函数 example_config_parses
        let raw = include_str!("../../../config.example.toml"); // 绑定变量 raw
        let config: Config = toml::from_str(raw).unwrap(); // 绑定变量 config
        config.validate().unwrap(); // 执行语句
        assert_eq!(config.web.port, 47831); // 断言校验结果
        assert_eq!(config.tv.targets.len(), 1); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn non_loopback_requires_token() { // 定义函数 non_loopback_requires_token
        let mut config = Config::default(); // 声明可变变量 config
        config.web.bind = "0.0.0.0".to_string(); // 赋值 config.web.bind
        assert!(config.validate().is_err()); // 断言校验结果
        config.web.auth_token = "secret".to_string(); // 赋值 config.web.auth_token
        assert!(config.validate().is_ok()); // 断言校验结果
    } // 结束代码块
} // 结束代码块
