use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
pub struct Config {
    pub app: AppConfig,
    pub camera: CameraConfig,
    pub detection: DetectionConfig,
    pub zone: ZoneConfig,
    pub calibration: CalibrationConfig,
    pub policy: PolicyConfig,
    pub voice: VoiceConfig,
    pub tv: TvConfig,
    pub web: WebConfig,
    pub logging: LoggingConfig,
    pub privacy: PrivacyConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct AppConfig {
    pub name: String,
    pub data_dir: String,
    pub armed_on_start: bool,
    pub log_level: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            name: "电视护眼守卫".to_string(),
            data_dir: "%LOCALAPPDATA%/tv-guard".to_string(),
            armed_on_start: true,
            log_level: "info".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CameraBackend {
    Msmf,
    Rtsp,
    Mock,
}

impl Default for CameraBackend {
    fn default() -> Self {
        Self::Msmf
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct CameraConfig {
    pub backend: CameraBackend,
    pub index: u32,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub rtsp_url: String,
    pub ffmpeg_path: String,
}

impl Default for CameraConfig {
    fn default() -> Self {
        Self {
            backend: CameraBackend::Msmf,
            index: 0,
            width: 640,
            height: 480,
            fps: 15,
            rtsp_url: String::new(),
            ffmpeg_path: "ffmpeg".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct DetectionConfig {
    pub model_path: String,
    pub confidence: f32,
    pub nms_iou: f32,
    pub input_size: u32,
    pub intra_threads: usize,
    pub interval_ms: u64,
    pub min_box_area_ratio: f32,
    pub execution_provider: String,
}

impl Default for DetectionConfig {
    fn default() -> Self {
        Self {
            model_path: "models/yolov8n.onnx".to_string(),
            confidence: 0.35,
            nms_iou: 0.45,
            input_size: 640,
            intra_threads: 4,
            interval_ms: 100,
            min_box_area_ratio: 0.002,
            execution_provider: "auto".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct ZoneConfig {
    pub polygon: Vec<[f32; 2]>,
    pub use_foot_point: bool,
    pub overlap_threshold: f32,
}

impl Default for ZoneConfig {
    fn default() -> Self {
        Self {
            polygon: vec![[0.14, 0.55], [0.86, 0.55], [0.96, 1.0], [0.04, 1.0]],
            use_foot_point: true,
            overlap_threshold: 0.35,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct CalibrationConfig {
    pub enabled: bool,
    pub floor_quad: Vec<[f32; 2]>,
    pub width_m: f32,
    pub depth_m: f32,
    pub camera_height_m: f32,
    pub vertical_fov_deg: f32,
    pub adult_reference_height_px: f32,
    pub adult_reference_distance_m: f32,
}

impl Default for CalibrationConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            floor_quad: vec![[0.18, 0.62], [0.82, 0.62], [0.94, 0.94], [0.06, 0.94]],
            width_m: 2.0,
            depth_m: 1.5,
            camera_height_m: 1.1,
            vertical_fov_deg: 60.0,
            adult_reference_height_px: 260.0,
            adult_reference_distance_m: 1.5,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TargetMode {
    AnyPerson,
    ChildHeight,
    ChildRatio,
}

impl Default for TargetMode {
    fn default() -> Self {
        Self::AnyPerson
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct PolicyConfig {
    pub target_mode: TargetMode,
    pub child_max_height_cm: f32,
    pub child_height_ratio: f32,
    pub trigger_ms: u64,
    pub grace_ms: u64,
    pub repeat_warn_ms: u64,
    pub clear_ms: u64,
    pub cooldown_ms: u64,
    pub parent_hold_ms: u64,
}

impl Default for PolicyConfig {
    fn default() -> Self {
        Self {
            target_mode: TargetMode::AnyPerson,
            child_max_height_cm: 135.0,
            child_height_ratio: 0.85,
            trigger_ms: 1000,
            grace_ms: 8000,
            repeat_warn_ms: 15000,
            clear_ms: 3000,
            cooldown_ms: 10000,
            parent_hold_ms: 1_800_000,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct VoiceConfig {
    pub enabled: bool,
    pub engine: String,
    pub voice_name: String,
    pub rate: i32,
    pub volume: f32,
    pub messages: Vec<String>,
}

impl Default for VoiceConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            engine: "sapi".to_string(),
            voice_name: "Microsoft Huihui".to_string(),
            rate: 0,
            volume: 0.9,
            messages: vec![
                "小朋友，离电视远一点，保护眼睛哦。".to_string(),
                "请后退，坐到沙发上看电视。".to_string(),
                "太近啦，往后退三步再看。".to_string(),
            ],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
pub struct TvConfig {
    pub targets: Vec<TvTargetConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum TvTargetConfig {
    AndroidAdb {
        #[serde(default = "default_target_name")]
        name: String,
        #[serde(default)]
        serial: String,
        #[serde(default = "default_adb_path")]
        adb_path: String,
        #[serde(default = "default_pause_keycode")]
        pause_keycode: u32,
        #[serde(default = "default_play_keycode")]
        play_keycode: u32,
        #[serde(default = "default_block_mode")]
        block_mode: String,
        #[serde(default = "default_true")]
        restore_app: bool,
        #[serde(default = "default_image_path")]
        blocker_image: String,
    },
    Roku {
        #[serde(default = "default_target_name")]
        name: String,
        host: String,
        #[serde(default)]
        app_id: String,
        #[serde(default = "default_http_timeout")]
        timeout_ms: u64,
    },
    Http {
        #[serde(default = "default_target_name")]
        name: String,
        #[serde(default)]
        pause_url: String,
        #[serde(default)]
        block_url: String,
        #[serde(default)]
        resume_url: String,
        #[serde(default = "default_http_timeout")]
        timeout_ms: u64,
    },
    Command {
        #[serde(default = "default_target_name")]
        name: String,
        #[serde(default)]
        pause_cmd: String,
        #[serde(default)]
        block_cmd: String,
        #[serde(default)]
        resume_cmd: String,
        #[serde(default = "default_command_timeout")]
        timeout_ms: u64,
    },
    Mock {
        #[serde(default = "default_target_name")]
        name: String,
    },
}

fn default_target_name() -> String {
    "电视".to_string()
}
fn default_adb_path() -> String {
    "adb".to_string()
}
fn default_pause_keycode() -> u32 {
    127
}
fn default_play_keycode() -> u32 {
    126
}
fn default_block_mode() -> String {
    "home".to_string()
}
fn default_true() -> bool {
    true
}
fn default_image_path() -> String {
    "assets/block-screen.png".to_string()
}
fn default_http_timeout() -> u64 {
    3000
}
fn default_command_timeout() -> u64 {
    4000
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct WebConfig {
    pub bind: String,
    pub port: u16,
    pub auth_token: String,
}

impl Default for WebConfig {
    fn default() -> Self {
        Self {
            bind: "127.0.0.1".to_string(),
            port: 47831,
            auth_token: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct LoggingConfig {
    pub dir: String,
    pub level: String,
    pub retain_days: u32,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            dir: "logs".to_string(),
            level: "info".to_string(),
            retain_days: 7,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
pub struct PrivacyConfig {
    pub save_snapshots: bool,
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        let raw = std::fs::read_to_string(path)
            .with_context(|| format!("读取配置文件失败: {}", path.display()))?;
        let config: Config = toml::from_str(&raw)
            .with_context(|| format!("解析配置文件失败: {}", path.display()))?;
        config.validate()?;
        Ok(config)
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        let text = toml::to_string_pretty(self).context("序列化配置失败")?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, text).with_context(|| format!("写入配置失败: {}", path.display()))?;
        Ok(())
    }

    pub fn validate(&self) -> Result<()> {
        if self.camera.width == 0 || self.camera.height == 0 {
            bail!("camera.width / camera.height 必须大于 0");
        }
        if self.camera.fps == 0 {
            bail!("camera.fps 必须大于 0");
        }
        if self.camera.backend == CameraBackend::Rtsp && self.camera.rtsp_url.trim().is_empty() {
            bail!("camera.backend = rtsp 时必须配置 camera.rtsp_url");
        }
        if !(0.0..=1.0).contains(&self.detection.confidence) {
            bail!("detection.confidence 必须在 0..1 之间");
        }
        if !(0.0..=1.0).contains(&self.detection.nms_iou) {
            bail!("detection.nms_iou 必须在 0..1 之间");
        }
        if self.detection.input_size < 64 || !self.detection.input_size.is_multiple_of(32) {
            bail!("detection.input_size 必须是 32 的倍数且不小于 64");
        }
        if !matches!(
            self.detection.execution_provider.as_str(),
            "auto" | "cpu" | "directml"
        ) {
            bail!("detection.execution_provider 必须是 auto、cpu 或 directml");
        }
        if self.zone.polygon.len() < 3 {
            bail!("zone.polygon 至少需要 3 个点");
        }
        for point in &self.zone.polygon {
            if !(0.0..=1.0).contains(&point[0]) || !(0.0..=1.0).contains(&point[1]) {
                bail!("zone.polygon 坐标必须归一化到 0..1");
            }
        }
        if self.policy.trigger_ms < 100 || self.policy.grace_ms < 500 {
            bail!("policy.trigger_ms/grace_ms 过小");
        }
        if self.voice.enabled && self.voice.messages.is_empty() {
            bail!("voice.enabled = true 时 voice.messages 不能为空");
        }
        if !self.web.bind.starts_with("127.")
            && self.web.bind != "::1"
            && self.web.bind != "localhost"
            && self.web.auth_token.trim().is_empty()
        {
            bail!("web.bind 非回环地址时必须设置 web.auth_token");
        }
        Ok(())
    }

    pub fn data_dir(&self) -> PathBuf {
        expand_path(&self.app.data_dir)
    }

    pub fn log_dir(&self) -> PathBuf {
        expand_path(&self.logging.dir)
    }

    /// 模型路径：绝对路径原样返回；相对路径相对于配置文件所在目录。
    pub fn model_path(&self, config_path: &Path) -> PathBuf {
        let model = PathBuf::from(&self.detection.model_path);
        if model.is_absolute() {
            model
        } else {
            config_path
                .parent()
                .unwrap_or_else(|| Path::new("."))
                .join(model)
        }
    }

    pub fn redacted(&self) -> Config {
        let mut clone = self.clone();
        clone.web.auth_token.clear();
        clone
    }
}

pub fn expand_path(value: &str) -> PathBuf {
    let mut expanded = value.to_string();
    if let Ok(local_appdata) = std::env::var("LOCALAPPDATA") {
        expanded = expanded.replace("%LOCALAPPDATA%", &local_appdata);
        expanded = expanded.replace("${LOCALAPPDATA}", &local_appdata);
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        expanded = expanded.replace("%APPDATA%", &appdata);
    }
    if let Some(home) = std::env::var_os("USERPROFILE") {
        let home = home.to_string_lossy();
        if expanded == "~" {
            expanded = home.to_string();
        } else if let Some(rest) = expanded.strip_prefix("~/") {
            expanded = format!("{home}/{rest}");
        }
    }
    PathBuf::from(expanded)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_is_valid() {
        Config::default().validate().unwrap();
    }

    #[test]
    fn example_config_parses() {
        let raw = include_str!("../../../config.example.toml");
        let config: Config = toml::from_str(raw).unwrap();
        config.validate().unwrap();
        assert_eq!(config.web.port, 47831);
        assert_eq!(config.tv.targets.len(), 1);
    }

    #[test]
    fn non_loopback_requires_token() {
        let mut config = Config::default();
        config.web.bind = "0.0.0.0".to_string();
        assert!(config.validate().is_err());
        config.web.auth_token = "secret".to_string();
        assert!(config.validate().is_ok());
    }
}
