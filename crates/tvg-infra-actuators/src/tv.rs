use tvg_domain::config::{TvConfig, TvTargetConfig};
pub use tvg_domain::traits::{AdapterHealth, TvController};
use anyhow::{Context, Result, bail};
use async_trait::async_trait;
use chrono::Local;
use parking_lot::Mutex;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tracing::{info, warn};

#[async_trait]
pub trait TvAdapter: Send + Sync {
    fn name(&self) -> String;
    async fn pause(&self) -> Result<()>;
    async fn block(&self) -> Result<()>;
    async fn resume(&self) -> Result<()>;
    async fn health(&self) -> bool;
}

pub struct TvManager {
    adapters: Vec<Arc<dyn TvAdapter>>,
    health: Mutex<Vec<AdapterHealth>>,
}

impl TvManager {
    pub fn new(config: &TvConfig, project_root: &Path) -> Result<Self> {
        let mut adapters: Vec<Arc<dyn TvAdapter>> = Vec::new();
        for target in &config.targets {
            match target {
                TvTargetConfig::AndroidAdb {
                    name,
                    serial,
                    adb_path,
                    pause_keycode,
                    play_keycode,
                    block_mode,
                    restore_app,
                    blocker_image,
                } => {
                    let blocker_path = if Path::new(blocker_image).is_absolute() {
                        PathBuf::from(blocker_image)
                    } else {
                        project_root.join(blocker_image)
                    };
                    adapters.push(Arc::new(AndroidAdbAdapter {
                        name: name.clone(),
                        serial: serial.clone(),
                        adb_path: adb_path.clone(),
                        pause_keycode: *pause_keycode,
                        play_keycode: *play_keycode,
                        block_mode: block_mode.clone(),
                        restore_app: *restore_app,
                        blocker_image: blocker_path,
                        state: Mutex::new(AndroidState::default()),
                    }));
                }
                TvTargetConfig::Roku {
                    name,
                    host,
                    app_id,
                    timeout_ms,
                } => {
                    adapters.push(Arc::new(RokuAdapter {
                        name: name.clone(),
                        host: host.clone(),
                        app_id: app_id.clone(),
                        client: build_http_client(*timeout_ms)?,
                    }));
                }
                TvTargetConfig::Http {
                    name,
                    pause_url,
                    block_url,
                    resume_url,
                    timeout_ms,
                } => {
                    adapters.push(Arc::new(HttpAdapter {
                        name: name.clone(),
                        pause_url: pause_url.clone(),
                        block_url: block_url.clone(),
                        resume_url: resume_url.clone(),
                        client: build_http_client(*timeout_ms)?,
                    }));
                }
                TvTargetConfig::Command {
                    name,
                    pause_cmd,
                    block_cmd,
                    resume_cmd,
                    timeout_ms,
                } => {
                    adapters.push(Arc::new(CommandAdapter {
                        name: name.clone(),
                        pause_cmd: pause_cmd.clone(),
                        block_cmd: block_cmd.clone(),
                        resume_cmd: resume_cmd.clone(),
                        timeout: Duration::from_millis(*timeout_ms),
                    }));
                }
                TvTargetConfig::Mock { name } => {
                    adapters.push(Arc::new(MockAdapter {
                        name: name.clone(),
                        last: Mutex::new("idle".to_string()),
                    }));
                }
            }
        }
        let health = adapters
            .iter()
            .map(|adapter| AdapterHealth {
                name: adapter.name(),
                healthy: true,
                last_action: "未执行".to_string(),
                last_error: String::new(),
                updated_at: now_string(),
            })
            .collect();
        Ok(Self {
            adapters,
            health: Mutex::new(health),
        })
    }

    pub fn is_empty(&self) -> bool {
        self.adapters.is_empty()
    }

    pub async fn pause_all(&self) -> Vec<Result<()>> {
        self.dispatch("pause").await
    }

    pub async fn block_all(&self) -> Vec<Result<()>> {
        self.dispatch("block").await
    }

    pub async fn resume_all(&self) -> Vec<Result<()>> {
        self.dispatch("resume").await
    }

    async fn dispatch(&self, action: &str) -> Vec<Result<()>> {
        let mut results = Vec::new();
        for adapter in &self.adapters {
            let result = match action {
                "pause" => adapter.pause().await,
                "block" => adapter.block().await,
                "resume" => adapter.resume().await,
                _ => Ok(()),
            };
            {
                let mut health = self.health.lock();
                if let Some(item) = health.iter_mut().find(|h| h.name == adapter.name()) {
                    item.updated_at = now_string();
                    item.last_action = action.to_string();
                    match &result {
                        Ok(()) => {
                            item.healthy = true;
                            item.last_error.clear();
                        }
                        Err(error) => {
                            item.healthy = false;
                            item.last_error = format!("{error:#}");
                        }
                    }
                }
            }
            if let Err(error) = &result {
                warn!(
                    "电视适配器 {} 执行 {} 失败: {error:#}",
                    adapter.name(),
                    action
                );
            }
            results.push(result);
        }
        results
    }

    pub fn health_snapshot(&self) -> Vec<AdapterHealth> {
        self.health.lock().clone()
    }

    pub async fn refresh_health(&self) {
        for adapter in &self.adapters {
            let healthy = adapter.health().await;
            let mut health = self.health.lock();
            if let Some(item) = health.iter_mut().find(|h| h.name == adapter.name()) {
                item.healthy = healthy;
                item.updated_at = now_string();
                if healthy {
                    item.last_error.clear();
                } else if item.last_error.is_empty() {
                    item.last_error = "健康检查失败".to_string();
                }
            }
        }
    }
}

#[async_trait]
impl TvController for TvManager {
    fn is_empty(&self) -> bool {
        self.is_empty()
    }

    fn health_snapshot(&self) -> Vec<AdapterHealth> {
        self.health_snapshot()
    }

    async fn pause_all(&self) -> Vec<Result<()>> {
        self.pause_all().await
    }

    async fn block_all(&self) -> Vec<Result<()>> {
        self.block_all().await
    }

    async fn resume_all(&self) -> Vec<Result<()>> {
        self.resume_all().await
    }

    async fn refresh_health(&self) {
        self.refresh_health().await
    }
}

fn build_http_client(timeout_ms: u64) -> Result<reqwest::Client> {
    reqwest::Client::builder()
        .timeout(Duration::from_millis(timeout_ms.max(500)))
        .build()
        .context("创建 HTTP 客户端失败")
}

fn now_string() -> String {
    Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

#[derive(Default)]
struct AndroidState {
    foreground_package: Option<String>,
    saved_brightness: Option<i32>,
    blocked: bool,
}

struct AndroidAdbAdapter {
    name: String,
    serial: String,
    adb_path: String,
    pause_keycode: u32,
    play_keycode: u32,
    block_mode: String,
    restore_app: bool,
    blocker_image: PathBuf,
    state: Mutex<AndroidState>,
}

impl AndroidAdbAdapter {
    async fn adb(&self, args: &[&str]) -> Result<String> {
        let mut command = tokio::process::Command::new(&self.adb_path);
        if !self.serial.trim().is_empty() {
            command.args(["-s", self.serial.trim()]);
        }
        command.args(args);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.as_std_mut().creation_flags(0x0800_0000);
        }
        let output = command
            .output()
            .await
            .with_context(|| format!("执行 adb 失败: {}", self.adb_path))?;
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        if !output.status.success() {
            bail!("adb 返回失败: {} {}", stdout, stderr);
        }
        Ok(stdout)
    }

    async fn capture_foreground(&self) {
        let Ok(output) = self.adb(&["shell", "dumpsys", "window", "windows"]).await else {
            return;
        };
        for line in output.lines() {
            if line.contains("mCurrentFocus") {
                if let Some(package) = parse_package_from_focus(line) {
                    self.state.lock().foreground_package = Some(package);
                }
                break;
            }
        }
    }

    async fn set_brightness_zero(&self) -> Result<()> {
        let current = self
            .adb(&["shell", "settings", "get", "system", "screen_brightness"])
            .await?;
        if let Ok(value) = current.trim().parse::<i32>() {
            self.state.lock().saved_brightness = Some(value);
        }
        self.adb(&[
            "shell",
            "settings",
            "put",
            "system",
            "screen_brightness_mode",
            "0",
        ])
        .await?;
        self.adb(&[
            "shell",
            "settings",
            "put",
            "system",
            "screen_brightness",
            "0",
        ])
        .await?;
        Ok(())
    }

    async fn restore_brightness(&self) -> Result<()> {
        let value = self.state.lock().saved_brightness.take();
        if let Some(value) = value {
            self.adb(&[
                "shell",
                "settings",
                "put",
                "system",
                "screen_brightness",
                &value.to_string(),
            ])
            .await?;
        }
        Ok(())
    }
}

#[async_trait]
impl TvAdapter for AndroidAdbAdapter {
    fn name(&self) -> String {
        self.name.clone()
    }

    async fn pause(&self) -> Result<()> {
        self.adb(&[
            "shell",
            "input",
            "keyevent",
            &self.pause_keycode.to_string(),
        ])
        .await?;
        info!("Android TV 已发送暂停键 {}", self.pause_keycode);
        Ok(())
    }

    async fn block(&self) -> Result<()> {
        if self.state.lock().blocked {
            return Ok(());
        }
        self.capture_foreground().await;
        match self.block_mode.as_str() {
            "home" => {
                self.adb(&["shell", "input", "keyevent", "3"]).await?;
            }
            "brightness" => {
                self.set_brightness_zero().await?;
            }
            "image" => {
                if self.blocker_image.exists() {
                    let remote = "/sdcard/Download/tv-guard-block.png";
                    self.adb(&["push", &self.blocker_image.to_string_lossy(), remote])
                        .await?;
                    let start_result = self
                        .adb(&[
                            "shell",
                            "am",
                            "start",
                            "-a",
                            "android.intent.action.VIEW",
                            "-d",
                            "file:///sdcard/Download/tv-guard-block.png",
                            "-t",
                            "image/png",
                        ])
                        .await;
                    if start_result.is_err() {
                        warn!("图片遮罩启动失败，回退到 Home 键");
                        self.adb(&["shell", "input", "keyevent", "3"]).await?;
                    }
                } else {
                    warn!(
                        "遮罩图片不存在: {}，回退到 Home 键",
                        self.blocker_image.display()
                    );
                    self.adb(&["shell", "input", "keyevent", "3"]).await?;
                }
            }
            _ => {}
        }
        self.state.lock().blocked = true;
        info!("Android TV 已执行遮挡模式 {}", self.block_mode);
        Ok(())
    }

    async fn resume(&self) -> Result<()> {
        let (blocked, package) = {
            let mut state = self.state.lock();
            let blocked = state.blocked;
            state.blocked = false;
            (blocked, state.foreground_package.take())
        };
        if blocked {
            let _ = self.restore_brightness().await;
            if self.block_mode == "image" {
                let _ = self.adb(&["shell", "input", "keyevent", "4"]).await;
            }
            if self.restore_app {
                if let Some(package) = package {
                    let _ = self
                        .adb(&[
                            "shell",
                            "monkey",
                            "-p",
                            &package,
                            "-c",
                            "android.intent.category.LAUNCHER",
                            "1",
                        ])
                        .await;
                }
            }
        }
        self.adb(&["shell", "input", "keyevent", &self.play_keycode.to_string()])
            .await?;
        info!("Android TV 已恢复播放");
        Ok(())
    }

    async fn health(&self) -> bool {
        self.adb(&["get-state"])
            .await
            .map(|s| s.contains("device"))
            .unwrap_or(false)
    }
}

fn parse_package_from_focus(line: &str) -> Option<String> {
    let start = line.find(" u0 ").or_else(|| line.find('{'))?;
    let tail = &line[start..];
    let token = tail.split_whitespace().find(|part| part.contains('/'))?;
    let package = token.split('/').next()?.trim();
    if package.is_empty() {
        None
    } else {
        Some(package.to_string())
    }
}

struct RokuAdapter {
    name: String,
    host: String,
    app_id: String,
    client: reqwest::Client,
}

impl RokuAdapter {
    async fn keypress(&self, key: &str) -> Result<()> {
        let url = format!("http://{}/keypress/{}", self.host, key);
        let response = self
            .client
            .post(&url)
            .send()
            .await
            .context("Roku ECP 请求失败")?;
        if !response.status().is_success() {
            bail!("Roku 返回 {}", response.status());
        }
        Ok(())
    }
}

#[async_trait]
impl TvAdapter for RokuAdapter {
    fn name(&self) -> String {
        self.name.clone()
    }
    async fn pause(&self) -> Result<()> {
        self.keypress("Play").await
    }
    async fn block(&self) -> Result<()> {
        self.keypress("Home").await
    }
    async fn resume(&self) -> Result<()> {
        if !self.app_id.is_empty() {
            let url = format!("http://{}/launch/{}", self.host, self.app_id);
            let _ = self.client.post(&url).send().await;
        }
        self.keypress("Play").await
    }
    async fn health(&self) -> bool {
        self.client
            .get(format!("http://{}/query/device-info", self.host))
            .send()
            .await
            .map(|r| r.status().is_success())
            .unwrap_or(false)
    }
}

struct HttpAdapter {
    name: String,
    pause_url: String,
    block_url: String,
    resume_url: String,
    client: reqwest::Client,
}

impl HttpAdapter {
    async fn send(&self, action: &str, url: &str) -> Result<()> {
        if url.trim().is_empty() {
            return Ok(());
        }
        let response = self
            .client
            .post(url)
            .json(&serde_json::json!({
                "action": action,
                "reason": "child_near_tv",
                "source": "tv-guard"
            }))
            .send()
            .await
            .context("HTTP 电视控制请求失败")?;
        if !response.status().is_success() {
            bail!("HTTP 适配器返回 {}", response.status());
        }
        Ok(())
    }
}

#[async_trait]
impl TvAdapter for HttpAdapter {
    fn name(&self) -> String {
        self.name.clone()
    }
    async fn pause(&self) -> Result<()> {
        self.send("pause", &self.pause_url).await
    }
    async fn block(&self) -> Result<()> {
        self.send("block", &self.block_url).await
    }
    async fn resume(&self) -> Result<()> {
        self.send("resume", &self.resume_url).await
    }
    async fn health(&self) -> bool {
        true
    }
}

struct CommandAdapter {
    name: String,
    pause_cmd: String,
    block_cmd: String,
    resume_cmd: String,
    timeout: Duration,
}

impl CommandAdapter {
    async fn run(&self, template: &str, action: &str) -> Result<()> {
        if template.trim().is_empty() {
            return Ok(());
        }
        let command = template.replace("{action}", action);
        #[cfg(windows)]
        let mut child = tokio::process::Command::new("cmd")
            .args(["/C", &command])
            .kill_on_drop(true)
            .spawn()
            .context("启动命令适配器失败")?;
        #[cfg(not(windows))]
        let mut child = tokio::process::Command::new("sh")
            .args(["-c", &command])
            .kill_on_drop(true)
            .spawn()
            .context("启动命令适配器失败")?;
        let status = tokio::time::timeout(self.timeout, child.wait())
            .await
            .context("命令适配器超时")??;
        if !status.success() {
            bail!("命令适配器返回失败: {status}");
        }
        Ok(())
    }
}

#[async_trait]
impl TvAdapter for CommandAdapter {
    fn name(&self) -> String {
        self.name.clone()
    }
    async fn pause(&self) -> Result<()> {
        self.run(&self.pause_cmd, "pause").await
    }
    async fn block(&self) -> Result<()> {
        self.run(&self.block_cmd, "block").await
    }
    async fn resume(&self) -> Result<()> {
        self.run(&self.resume_cmd, "resume").await
    }
    async fn health(&self) -> bool {
        true
    }
}

struct MockAdapter {
    name: String,
    last: Mutex<String>,
}

#[async_trait]
impl TvAdapter for MockAdapter {
    fn name(&self) -> String {
        self.name.clone()
    }
    async fn pause(&self) -> Result<()> {
        *self.last.lock() = "pause".to_string();
        Ok(())
    }
    async fn block(&self) -> Result<()> {
        *self.last.lock() = "block".to_string();
        Ok(())
    }
    async fn resume(&self) -> Result<()> {
        *self.last.lock() = "resume".to_string();
        Ok(())
    }
    async fn health(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn mock_adapter_works() {
        let manager = TvManager::new(
            &TvConfig {
                targets: vec![TvTargetConfig::Mock {
                    name: "测试".to_string(),
                }],
            },
            Path::new("."),
        )
        .unwrap();
        assert!(!manager.is_empty());
        assert!(manager.pause_all().await[0].is_ok());
        assert!(manager.block_all().await[0].is_ok());
        assert!(manager.resume_all().await[0].is_ok());
    }

    #[test]
    fn parses_package() {
        let line = "  mCurrentFocus=Window{2f9 u0 com.android.tv/com.android.tv.MainActivity}";
        assert_eq!(
            parse_package_from_focus(line).as_deref(),
            Some("com.android.tv")
        );
    }
}
