use tvg_domain::config::{TvConfig, TvTargetConfig}; // 引入模块 tvg_domain::config::
pub use tvg_domain::traits::{AdapterHealth, TvController}; // 引入模块 tvg_domain::traits::
use anyhow::{Context, Result, bail}; // 引入模块 anyhow::
use async_trait::async_trait; // 引入模块 async_trait::async_trait
use chrono::Local; // 引入模块 chrono::Local
use parking_lot::Mutex; // 引入模块 parking_lot::Mutex
use std::path::{Path, PathBuf}; // 引入模块 std::path::
use std::sync::Arc; // 引入模块 std::sync::Arc
use std::time::Duration; // 引入模块 std::time::Duration
use tracing::{info, warn}; // 引入模块 tracing::

#[async_trait] // 启用异步特征支持
pub trait TvAdapter: Send + Sync { // 定义特征 TvAdapter
    fn name(&self) -> String; // 定义函数 name
    async fn pause(&self) -> Result<()>; // 定义异步函数 pause
    async fn block(&self) -> Result<()>; // 定义异步函数 block
    async fn resume(&self) -> Result<()>; // 定义异步函数 resume
    async fn health(&self) -> bool; // 定义异步函数 health
} // 结束代码块

pub struct TvManager { // 定义结构体 TvManager
    adapters: Vec<Arc<dyn TvAdapter>>, // 字段/参数 adapters
    health: Mutex<Vec<AdapterHealth>>, // 字段/参数 health
} // 结束代码块

impl TvManager { // 实现方法或特征
    pub fn new(config: &TvConfig, project_root: &Path) -> Result<Self> { // 定义公开函数 new
        let mut adapters: Vec<Arc<dyn TvAdapter>> = Vec::new(); // 声明可变变量 adapters
        for target in &config.targets { // 遍历循环
            match target { // 模式匹配分支
                TvTargetConfig::AndroidAdb { // 执行语句
                    name, // 传入或列举 name
                    serial, // 传入或列举 serial
                    adb_path, // 传入或列举 adb_path
                    pause_keycode, // 传入或列举 pause_keycode
                    play_keycode, // 传入或列举 play_keycode
                    block_mode, // 传入或列举 block_mode
                    restore_app, // 传入或列举 restore_app
                    blocker_image, // 传入或列举 blocker_image
                } => { // 匹配分支处理
                    let blocker_path = if Path::new(blocker_image).is_absolute() { // 绑定变量 blocker_path
                        PathBuf::from(blocker_image) // 执行语句
                    } else { // 否则分支
                        project_root.join(blocker_image) // 执行语句
                    }; // 结束代码块
                    adapters.push(Arc::new(AndroidAdbAdapter { // 执行语句
                        name: name.clone(), // 字段/参数 name
                        serial: serial.clone(), // 字段/参数 serial
                        adb_path: adb_path.clone(), // 字段/参数 adb_path
                        pause_keycode: *pause_keycode, // 字段/参数 pause_keycode
                        play_keycode: *play_keycode, // 字段/参数 play_keycode
                        block_mode: block_mode.clone(), // 字段/参数 block_mode
                        restore_app: *restore_app, // 字段/参数 restore_app
                        blocker_image: blocker_path, // 字段/参数 blocker_image
                        state: Mutex::new(AndroidState::default()), // 字段/参数 state
                    })); // 执行语句
                } // 结束代码块
                TvTargetConfig::Roku { // 执行语句
                    name, // 传入或列举 name
                    host, // 传入或列举 host
                    app_id, // 传入或列举 app_id
                    timeout_ms, // 传入或列举 timeout_ms
                } => { // 匹配分支处理
                    adapters.push(Arc::new(RokuAdapter { // 执行语句
                        name: name.clone(), // 字段/参数 name
                        host: host.clone(), // 字段/参数 host
                        app_id: app_id.clone(), // 字段/参数 app_id
                        client: build_http_client(*timeout_ms)?, // 字段/参数 client
                    })); // 执行语句
                } // 结束代码块
                TvTargetConfig::Http { // 执行语句
                    name, // 传入或列举 name
                    pause_url, // 传入或列举 pause_url
                    block_url, // 传入或列举 block_url
                    resume_url, // 传入或列举 resume_url
                    timeout_ms, // 传入或列举 timeout_ms
                } => { // 匹配分支处理
                    adapters.push(Arc::new(HttpAdapter { // 执行语句
                        name: name.clone(), // 字段/参数 name
                        pause_url: pause_url.clone(), // 字段/参数 pause_url
                        block_url: block_url.clone(), // 字段/参数 block_url
                        resume_url: resume_url.clone(), // 字段/参数 resume_url
                        client: build_http_client(*timeout_ms)?, // 字段/参数 client
                    })); // 执行语句
                } // 结束代码块
                TvTargetConfig::Command { // 执行语句
                    name, // 传入或列举 name
                    pause_cmd, // 传入或列举 pause_cmd
                    block_cmd, // 传入或列举 block_cmd
                    resume_cmd, // 传入或列举 resume_cmd
                    timeout_ms, // 传入或列举 timeout_ms
                } => { // 匹配分支处理
                    adapters.push(Arc::new(CommandAdapter { // 执行语句
                        name: name.clone(), // 字段/参数 name
                        pause_cmd: pause_cmd.clone(), // 字段/参数 pause_cmd
                        block_cmd: block_cmd.clone(), // 字段/参数 block_cmd
                        resume_cmd: resume_cmd.clone(), // 字段/参数 resume_cmd
                        timeout: Duration::from_millis(*timeout_ms), // 字段/参数 timeout
                    })); // 执行语句
                } // 结束代码块
                TvTargetConfig::Mock { name } => { // 匹配分支处理
                    adapters.push(Arc::new(MockAdapter { // 执行语句
                        name: name.clone(), // 字段/参数 name
                        last: Mutex::new("idle".to_string()), // 字段/参数 last
                    })); // 执行语句
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        let health = adapters // 绑定变量 health
            .iter() // 调用方法 iter
            .map(|adapter| AdapterHealth { // 映射转换值
                name: adapter.name(), // 字段/参数 name
                healthy: true, // 字段/参数 healthy
                last_action: "未执行".to_string(), // 字段/参数 last_action
                last_error: String::new(), // 字段/参数 last_error
                updated_at: now_string(), // 字段/参数 updated_at
            }) // 结束代码块
            .collect(); // 收集为集合
        Ok(Self { // 返回成功结果
            adapters, // 传入或列举 adapters
            health: Mutex::new(health), // 字段/参数 health
        }) // 结束代码块
    } // 结束代码块

    pub fn is_empty(&self) -> bool { // 定义公开函数 is_empty
        self.adapters.is_empty() // 执行语句
    } // 结束代码块

    pub async fn pause_all(&self) -> Vec<Result<()>> { // 定义公开异步函数 pause_all
        self.dispatch("pause").await // 调用 dispatch
    } // 结束代码块

    pub async fn block_all(&self) -> Vec<Result<()>> { // 定义公开异步函数 block_all
        self.dispatch("block").await // 调用 dispatch
    } // 结束代码块

    pub async fn resume_all(&self) -> Vec<Result<()>> { // 定义公开异步函数 resume_all
        self.dispatch("resume").await // 调用 dispatch
    } // 结束代码块

    async fn dispatch(&self, action: &str) -> Vec<Result<()>> { // 定义异步函数 dispatch
        let mut results = Vec::new(); // 声明可变变量 results
        for adapter in &self.adapters { // 遍历循环
            let result = match action { // 绑定变量 result
                "pause" => adapter.pause().await, // 匹配分支处理
                "block" => adapter.block().await, // 匹配分支处理
                "resume" => adapter.resume().await, // 匹配分支处理
                _ => Ok(()), // 匹配分支处理
            }; // 结束代码块
            { // 开始代码块
                let mut health = self.health.lock(); // 声明可变变量 health
                if let Some(item) = health.iter_mut().find(|h| h.name == adapter.name()) { // 模式匹配条件分支
                    item.updated_at = now_string(); // 赋值 item.updated_at
                    item.last_action = action.to_string(); // 赋值 item.last_action
                    match &result { // 模式匹配分支
                        Ok(()) => { // 返回成功结果
                            item.healthy = true; // 赋值 item.healthy
                            item.last_error.clear(); // 执行语句
                        } // 结束代码块
                        Err(error) => { // 返回错误结果
                            item.healthy = false; // 赋值 item.healthy
                            item.last_error = format!("{error:#}"); // 赋值 item.last_error
                        } // 结束代码块
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
            if let Err(error) = &result { // 模式匹配条件分支
                warn!( // 记录运行日志
                    "电视适配器 {} 执行 {} 失败: {error:#}", // 执行语句
                    adapter.name(), // 执行语句
                    action // 执行语句
                ); // 执行语句
            } // 结束代码块
            results.push(result); // 执行语句
        } // 结束代码块
        results // 执行语句
    } // 结束代码块

    pub fn health_snapshot(&self) -> Vec<AdapterHealth> { // 定义公开函数 health_snapshot
        self.health.lock().clone() // 执行语句
    } // 结束代码块

    pub async fn refresh_health(&self) { // 定义公开异步函数 refresh_health
        for adapter in &self.adapters { // 遍历循环
            let healthy = adapter.health().await; // 绑定变量 healthy
            let mut health = self.health.lock(); // 声明可变变量 health
            if let Some(item) = health.iter_mut().find(|h| h.name == adapter.name()) { // 模式匹配条件分支
                item.healthy = healthy; // 赋值 item.healthy
                item.updated_at = now_string(); // 赋值 item.updated_at
                if healthy { // 条件判断
                    item.last_error.clear(); // 执行语句
                } else if item.last_error.is_empty() { // 否则若满足条件
                    item.last_error = "健康检查失败".to_string(); // 赋值 item.last_error
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[async_trait] // 启用异步特征支持
impl TvController for TvManager { // 实现方法或特征
    fn is_empty(&self) -> bool { // 定义函数 is_empty
        self.is_empty() // 调用 is_empty
    } // 结束代码块

    fn health_snapshot(&self) -> Vec<AdapterHealth> { // 定义函数 health_snapshot
        self.health_snapshot() // 调用 health_snapshot
    } // 结束代码块

    async fn pause_all(&self) -> Vec<Result<()>> { // 定义异步函数 pause_all
        self.pause_all().await // 调用 pause_all
    } // 结束代码块

    async fn block_all(&self) -> Vec<Result<()>> { // 定义异步函数 block_all
        self.block_all().await // 调用 block_all
    } // 结束代码块

    async fn resume_all(&self) -> Vec<Result<()>> { // 定义异步函数 resume_all
        self.resume_all().await // 调用 resume_all
    } // 结束代码块

    async fn refresh_health(&self) { // 定义异步函数 refresh_health
        self.refresh_health().await // 调用 refresh_health
    } // 结束代码块
} // 结束代码块

fn build_http_client(timeout_ms: u64) -> Result<reqwest::Client> { // 定义函数 build_http_client
    reqwest::Client::builder() // 字段/参数 reqwest
        .timeout(Duration::from_millis(timeout_ms.max(500))) // 调用方法 timeout
        .build() // 调用方法 build
        .context("创建 HTTP 客户端失败") // 错误处理与转换
} // 结束代码块

fn now_string() -> String { // 定义函数 now_string
    Local::now().format("%Y-%m-%d %H:%M:%S").to_string() // 执行语句
} // 结束代码块

#[derive(Default)] // 派生常用特征实现
struct AndroidState { // 定义结构体 AndroidState
    foreground_package: Option<String>, // 字段/参数 foreground_package
    saved_brightness: Option<i32>, // 字段/参数 saved_brightness
    blocked: bool, // 字段/参数 blocked
} // 结束代码块

struct AndroidAdbAdapter { // 定义结构体 AndroidAdbAdapter
    name: String, // 字段/参数 name
    serial: String, // 字段/参数 serial
    adb_path: String, // 字段/参数 adb_path
    pause_keycode: u32, // 字段/参数 pause_keycode
    play_keycode: u32, // 字段/参数 play_keycode
    block_mode: String, // 字段/参数 block_mode
    restore_app: bool, // 字段/参数 restore_app
    blocker_image: PathBuf, // 字段/参数 blocker_image
    state: Mutex<AndroidState>, // 字段/参数 state
} // 结束代码块

impl AndroidAdbAdapter { // 实现方法或特征
    async fn adb(&self, args: &[&str]) -> Result<String> { // 定义异步函数 adb
        let mut command = tokio::process::Command::new(&self.adb_path); // 声明可变变量 command
        if !self.serial.trim().is_empty() { // 条件判断
            command.args(["-s", self.serial.trim()]); // 执行语句
        } // 结束代码块
        command.args(args); // 执行语句
        #[cfg(windows)] // 条件编译属性
        { // 开始代码块
            use std::os::windows::process::CommandExt; // 引入模块 std::os::windows::process::CommandExt
            command.as_std_mut().creation_flags(0x0800_0000); // 执行语句
        } // 结束代码块
        let output = command // 绑定变量 output
            .output() // 调用方法 output
            .await // 等待异步操作完成
            .with_context(|| format!("执行 adb 失败: {}", self.adb_path))?; // 错误处理与转换
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string(); // 绑定变量 stdout
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string(); // 绑定变量 stderr
        if !output.status.success() { // 条件判断
            bail!("adb 返回失败: {} {}", stdout, stderr); // 立即返回错误
        } // 结束代码块
        Ok(stdout) // 返回成功结果
    } // 结束代码块

    async fn capture_foreground(&self) { // 定义异步函数 capture_foreground
        let Ok(output) = self.adb(&["shell", "dumpsys", "window", "windows"]).await else { // 绑定变量 Ok
            return; // 返回结果
        }; // 结束代码块
        for line in output.lines() { // 遍历循环
            if line.contains("mCurrentFocus") { // 条件判断
                if let Some(package) = parse_package_from_focus(line) { // 模式匹配条件分支
                    self.state.lock().foreground_package = Some(package); // 赋值 self.state.lock().for...
                } // 结束代码块
                break; // 跳出循环
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    async fn set_brightness_zero(&self) -> Result<()> { // 定义异步函数 set_brightness_zero
        let current = self // 绑定变量 current
            .adb(&["shell", "settings", "get", "system", "screen_brightness"]) // 调用方法 adb
            .await?; // 等待异步操作完成
        if let Ok(value) = current.trim().parse::<i32>() { // 模式匹配条件分支
            self.state.lock().saved_brightness = Some(value); // 赋值 self.state.lock().sav...
        } // 结束代码块
        self.adb(&[ // 调用 adb
            "shell", // 执行语句
            "settings", // 执行语句
            "put", // 执行语句
            "system", // 执行语句
            "screen_brightness_mode", // 执行语句
            "0", // 执行语句
        ]) // 执行语句
        .await?; // 等待异步操作完成
        self.adb(&[ // 调用 adb
            "shell", // 执行语句
            "settings", // 执行语句
            "put", // 执行语句
            "system", // 执行语句
            "screen_brightness", // 执行语句
            "0", // 执行语句
        ]) // 执行语句
        .await?; // 等待异步操作完成
        Ok(()) // 返回成功结果
    } // 结束代码块

    async fn restore_brightness(&self) -> Result<()> { // 定义异步函数 restore_brightness
        let value = self.state.lock().saved_brightness.take(); // 绑定变量 value
        if let Some(value) = value { // 模式匹配条件分支
            self.adb(&[ // 调用 adb
                "shell", // 执行语句
                "settings", // 执行语句
                "put", // 执行语句
                "system", // 执行语句
                "screen_brightness", // 执行语句
                &value.to_string(), // 执行语句
            ]) // 执行语句
            .await?; // 等待异步操作完成
        } // 结束代码块
        Ok(()) // 返回成功结果
    } // 结束代码块
} // 结束代码块

#[async_trait] // 启用异步特征支持
impl TvAdapter for AndroidAdbAdapter { // 实现方法或特征
    fn name(&self) -> String { // 定义函数 name
        self.name.clone() // 执行语句
    } // 结束代码块

    async fn pause(&self) -> Result<()> { // 定义异步函数 pause
        self.adb(&[ // 调用 adb
            "shell", // 执行语句
            "input", // 执行语句
            "keyevent", // 执行语句
            &self.pause_keycode.to_string(), // 执行语句
        ]) // 执行语句
        .await?; // 等待异步操作完成
        info!("Android TV 已发送暂停键 {}", self.pause_keycode); // 记录运行日志
        Ok(()) // 返回成功结果
    } // 结束代码块

    async fn block(&self) -> Result<()> { // 定义异步函数 block
        if self.state.lock().blocked { // 条件判断
            return Ok(()); // 返回结果
        } // 结束代码块
        self.capture_foreground().await; // 调用 capture_foreground
        match self.block_mode.as_str() { // 模式匹配分支
            "home" => { // 匹配分支处理
                self.adb(&["shell", "input", "keyevent", "3"]).await?; // 调用 adb
            } // 结束代码块
            "brightness" => { // 匹配分支处理
                self.set_brightness_zero().await?; // 调用 set_brightness_zero
            } // 结束代码块
            "image" => { // 匹配分支处理
                if self.blocker_image.exists() { // 条件判断
                    let remote = "/sdcard/Download/tv-guard-block.png"; // 绑定变量 remote
                    self.adb(&["push", &self.blocker_image.to_string_lossy(), remote]) // 调用 adb
                        .await?; // 等待异步操作完成
                    let start_result = self // 绑定变量 start_result
                        .adb(&[ // 调用方法 adb
                            "shell", // 执行语句
                            "am", // 执行语句
                            "start", // 执行语句
                            "-a", // 执行语句
                            "android.intent.action.VIEW", // 执行语句
                            "-d", // 执行语句
                            "file:///sdcard/Download/tv-guard-block.png", // 执行语句
                            "-t", // 执行语句
                            "image/png", // 执行语句
                        ]) // 执行语句
                        .await; // 等待异步操作完成
                    if start_result.is_err() { // 条件判断
                        warn!("图片遮罩启动失败，回退到 Home 键"); // 记录运行日志
                        self.adb(&["shell", "input", "keyevent", "3"]).await?; // 调用 adb
                    } // 结束代码块
                } else { // 否则分支
                    warn!( // 记录运行日志
                        "遮罩图片不存在: {}，回退到 Home 键", // 执行语句
                        self.blocker_image.display() // 执行语句
                    ); // 执行语句
                    self.adb(&["shell", "input", "keyevent", "3"]).await?; // 调用 adb
                } // 结束代码块
            } // 结束代码块
            _ => {} // 匹配分支处理
        } // 结束代码块
        self.state.lock().blocked = true; // 赋值 self.state.lock().blo...
        info!("Android TV 已执行遮挡模式 {}", self.block_mode); // 记录运行日志
        Ok(()) // 返回成功结果
    } // 结束代码块

    async fn resume(&self) -> Result<()> { // 定义异步函数 resume
        let (blocked, package) = { // 解构绑定变量
            let mut state = self.state.lock(); // 声明可变变量 state
            let blocked = state.blocked; // 绑定变量 blocked
            state.blocked = false; // 赋值 state.blocked
            (blocked, state.foreground_package.take()) // 执行语句
        }; // 结束代码块
        if blocked { // 条件判断
            let _ = self.restore_brightness().await; // 绑定变量 _
            if self.block_mode == "image" { // 条件判断
                let _ = self.adb(&["shell", "input", "keyevent", "4"]).await; // 绑定变量 _
            } // 结束代码块
            if self.restore_app { // 条件判断
                if let Some(package) = package { // 模式匹配条件分支
                    let _ = self // 绑定变量 _
                        .adb(&[ // 调用方法 adb
                            "shell", // 执行语句
                            "monkey", // 执行语句
                            "-p", // 执行语句
                            &package, // 执行语句
                            "-c", // 执行语句
                            "android.intent.category.LAUNCHER", // 执行语句
                            "1", // 执行语句
                        ]) // 执行语句
                        .await; // 等待异步操作完成
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        self.adb(&["shell", "input", "keyevent", &self.play_keycode.to_string()]) // 调用 adb
            .await?; // 等待异步操作完成
        info!("Android TV 已恢复播放"); // 记录运行日志
        Ok(()) // 返回成功结果
    } // 结束代码块

    async fn health(&self) -> bool { // 定义异步函数 health
        self.adb(&["get-state"]) // 调用 adb
            .await // 等待异步操作完成
            .map(|s| s.contains("device")) // 映射转换值
            .unwrap_or(false) // 调用方法 unwrap_or
    } // 结束代码块
} // 结束代码块

fn parse_package_from_focus(line: &str) -> Option<String> { // 定义函数 parse_package_from_focus
    let start = line.find(" u0 ").or_else(|| line.find('{'))?; // 绑定变量 start
    let tail = &line[start..]; // 绑定变量 tail
    let token = tail.split_whitespace().find(|part| part.contains('/'))?; // 绑定变量 token
    let package = token.split('/').next()?.trim(); // 绑定变量 package
    if package.is_empty() { // 条件判断
        None // 空选项值
    } else { // 否则分支
        Some(package.to_string()) // 构造有值选项
    } // 结束代码块
} // 结束代码块

struct RokuAdapter { // 定义结构体 RokuAdapter
    name: String, // 字段/参数 name
    host: String, // 字段/参数 host
    app_id: String, // 字段/参数 app_id
    client: reqwest::Client, // 字段/参数 client
} // 结束代码块

impl RokuAdapter { // 实现方法或特征
    async fn keypress(&self, key: &str) -> Result<()> { // 定义异步函数 keypress
        let url = format!("http://{}/keypress/{}", self.host, key); // 绑定变量 url
        let response = self // 绑定变量 response
            .client // 调用方法 client
            .post(&url) // 调用方法 post
            .send() // 调用方法 send
            .await // 等待异步操作完成
            .context("Roku ECP 请求失败")?; // 错误处理与转换
        if !response.status().is_success() { // 条件判断
            bail!("Roku 返回 {}", response.status()); // 立即返回错误
        } // 结束代码块
        Ok(()) // 返回成功结果
    } // 结束代码块
} // 结束代码块

#[async_trait] // 启用异步特征支持
impl TvAdapter for RokuAdapter { // 实现方法或特征
    fn name(&self) -> String { // 定义函数 name
        self.name.clone() // 执行语句
    } // 结束代码块
    async fn pause(&self) -> Result<()> { // 定义异步函数 pause
        self.keypress("Play").await // 调用 keypress
    } // 结束代码块
    async fn block(&self) -> Result<()> { // 定义异步函数 block
        self.keypress("Home").await // 调用 keypress
    } // 结束代码块
    async fn resume(&self) -> Result<()> { // 定义异步函数 resume
        if !self.app_id.is_empty() { // 条件判断
            let url = format!("http://{}/launch/{}", self.host, self.app_id); // 绑定变量 url
            let _ = self.client.post(&url).send().await; // 绑定变量 _
        } // 结束代码块
        self.keypress("Play").await // 调用 keypress
    } // 结束代码块
    async fn health(&self) -> bool { // 定义异步函数 health
        self.client // 执行语句
            .get(format!("http://{}/query/device-info", self.host)) // 调用方法 get
            .send() // 调用方法 send
            .await // 等待异步操作完成
            .map(|r| r.status().is_success()) // 映射转换值
            .unwrap_or(false) // 调用方法 unwrap_or
    } // 结束代码块
} // 结束代码块

struct HttpAdapter { // 定义结构体 HttpAdapter
    name: String, // 字段/参数 name
    pause_url: String, // 字段/参数 pause_url
    block_url: String, // 字段/参数 block_url
    resume_url: String, // 字段/参数 resume_url
    client: reqwest::Client, // 字段/参数 client
} // 结束代码块

impl HttpAdapter { // 实现方法或特征
    async fn send(&self, action: &str, url: &str) -> Result<()> { // 定义异步函数 send
        if url.trim().is_empty() { // 条件判断
            return Ok(()); // 返回结果
        } // 结束代码块
        let response = self // 绑定变量 response
            .client // 调用方法 client
            .post(url) // 调用方法 post
            .json(&serde_json::json!({ // 调用方法 json
                "action": action, // 执行语句
                "reason": "child_near_tv", // 执行语句
                "source": "tv-guard" // 执行语句
            })) // 执行语句
            .send() // 调用方法 send
            .await // 等待异步操作完成
            .context("HTTP 电视控制请求失败")?; // 错误处理与转换
        if !response.status().is_success() { // 条件判断
            bail!("HTTP 适配器返回 {}", response.status()); // 立即返回错误
        } // 结束代码块
        Ok(()) // 返回成功结果
    } // 结束代码块
} // 结束代码块

#[async_trait] // 启用异步特征支持
impl TvAdapter for HttpAdapter { // 实现方法或特征
    fn name(&self) -> String { // 定义函数 name
        self.name.clone() // 执行语句
    } // 结束代码块
    async fn pause(&self) -> Result<()> { // 定义异步函数 pause
        self.send("pause", &self.pause_url).await // 调用 send
    } // 结束代码块
    async fn block(&self) -> Result<()> { // 定义异步函数 block
        self.send("block", &self.block_url).await // 调用 send
    } // 结束代码块
    async fn resume(&self) -> Result<()> { // 定义异步函数 resume
        self.send("resume", &self.resume_url).await // 调用 send
    } // 结束代码块
    async fn health(&self) -> bool { // 定义异步函数 health
        true // 布尔常量值
    } // 结束代码块
} // 结束代码块

struct CommandAdapter { // 定义结构体 CommandAdapter
    name: String, // 字段/参数 name
    pause_cmd: String, // 字段/参数 pause_cmd
    block_cmd: String, // 字段/参数 block_cmd
    resume_cmd: String, // 字段/参数 resume_cmd
    timeout: Duration, // 字段/参数 timeout
} // 结束代码块

impl CommandAdapter { // 实现方法或特征
    async fn run(&self, template: &str, action: &str) -> Result<()> { // 定义异步函数 run
        if template.trim().is_empty() { // 条件判断
            return Ok(()); // 返回结果
        } // 结束代码块
        let command = template.replace("{action}", action); // 绑定变量 command
        #[cfg(windows)] // 条件编译属性
        let mut child = tokio::process::Command::new("cmd") // 声明可变变量 child
            .args(["/C", &command]) // 调用方法 args
            .kill_on_drop(true) // 调用方法 kill_on_drop
            .spawn() // 调用方法 spawn
            .context("启动命令适配器失败")?; // 错误处理与转换
        #[cfg(not(windows))] // 条件编译属性
        let mut child = tokio::process::Command::new("sh") // 声明可变变量 child
            .args(["-c", &command]) // 调用方法 args
            .kill_on_drop(true) // 调用方法 kill_on_drop
            .spawn() // 调用方法 spawn
            .context("启动命令适配器失败")?; // 错误处理与转换
        let status = tokio::time::timeout(self.timeout, child.wait()) // 绑定变量 status
            .await // 等待异步操作完成
            .context("命令适配器超时")??; // 错误处理与转换
        if !status.success() { // 条件判断
            bail!("命令适配器返回失败: {status}"); // 立即返回错误
        } // 结束代码块
        Ok(()) // 返回成功结果
    } // 结束代码块
} // 结束代码块

#[async_trait] // 启用异步特征支持
impl TvAdapter for CommandAdapter { // 实现方法或特征
    fn name(&self) -> String { // 定义函数 name
        self.name.clone() // 执行语句
    } // 结束代码块
    async fn pause(&self) -> Result<()> { // 定义异步函数 pause
        self.run(&self.pause_cmd, "pause").await // 调用 run
    } // 结束代码块
    async fn block(&self) -> Result<()> { // 定义异步函数 block
        self.run(&self.block_cmd, "block").await // 调用 run
    } // 结束代码块
    async fn resume(&self) -> Result<()> { // 定义异步函数 resume
        self.run(&self.resume_cmd, "resume").await // 调用 run
    } // 结束代码块
    async fn health(&self) -> bool { // 定义异步函数 health
        true // 布尔常量值
    } // 结束代码块
} // 结束代码块

struct MockAdapter { // 定义结构体 MockAdapter
    name: String, // 字段/参数 name
    last: Mutex<String>, // 字段/参数 last
} // 结束代码块

#[async_trait] // 启用异步特征支持
impl TvAdapter for MockAdapter { // 实现方法或特征
    fn name(&self) -> String { // 定义函数 name
        self.name.clone() // 执行语句
    } // 结束代码块
    async fn pause(&self) -> Result<()> { // 定义异步函数 pause
        *self.last.lock() = "pause".to_string(); // 赋值 *self.last.lock()
        Ok(()) // 返回成功结果
    } // 结束代码块
    async fn block(&self) -> Result<()> { // 定义异步函数 block
        *self.last.lock() = "block".to_string(); // 赋值 *self.last.lock()
        Ok(()) // 返回成功结果
    } // 结束代码块
    async fn resume(&self) -> Result<()> { // 定义异步函数 resume
        *self.last.lock() = "resume".to_string(); // 赋值 *self.last.lock()
        Ok(()) // 返回成功结果
    } // 结束代码块
    async fn health(&self) -> bool { // 定义异步函数 health
        true // 布尔常量值
    } // 结束代码块
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[tokio::test] // 异步单元测试标记
    async fn mock_adapter_works() { // 定义异步函数 mock_adapter_works
        let manager = TvManager::new( // 绑定变量 manager
            &TvConfig { // 执行语句
                targets: vec![TvTargetConfig::Mock { // 字段/参数 targets
                    name: "测试".to_string(), // 字段/参数 name
                }], // 执行语句
            }, // 结束代码块
            Path::new("."), // 执行语句
        ) // 结束代码块
        .unwrap(); // 提取结果值
        assert!(!manager.is_empty()); // 断言校验结果
        assert!(manager.pause_all().await[0].is_ok()); // 断言校验结果
        assert!(manager.block_all().await[0].is_ok()); // 断言校验结果
        assert!(manager.resume_all().await[0].is_ok()); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn parses_package() { // 定义函数 parses_package
        let line = "  mCurrentFocus=Window{2f9 u0 com.android.tv/com.android.tv.MainActivity}"; // 绑定变量 line
        assert_eq!( // 断言校验结果
            parse_package_from_focus(line).as_deref(), // 调用 parse_package_from_focus
            Some("com.android.tv") // 构造有值选项
        ); // 执行语句
    } // 结束代码块
} // 结束代码块
