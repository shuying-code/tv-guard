use tvg_domain::config::VoiceConfig; // 引入模块 tvg_domain::config::VoiceConfig
use tvg_domain::traits::VoiceNotifier; // 引入模块 tvg_domain::traits::VoiceNotifier
use anyhow::{Context, Result}; // 引入模块 anyhow::
use rand::Rng; // 引入模块 rand::Rng
use sha2::{Digest, Sha256}; // 引入模块 sha2::
use std::path::{Path, PathBuf}; // 引入模块 std::path::
use std::sync::mpsc; // 引入模块 std::sync::mpsc
use std::time::Duration; // 引入模块 std::time::Duration
use tracing::{error, info, warn}; // 引入模块 tracing::

#[derive(Debug)] // 派生常用特征实现
enum VoiceCommand { // 定义枚举 VoiceCommand
    Speak(String), // 调用 Speak
    Shutdown, // 构造或分支 Shutdown
} // 结束代码块

pub struct VoiceService { // 定义结构体 VoiceService
    tx: mpsc::Sender<VoiceCommand>, // 字段/参数 tx
    messages: Vec<String>, // 字段/参数 messages
    enabled: bool, // 字段/参数 enabled
    cache_dir: PathBuf, // 字段/参数 cache_dir
} // 结束代码块

impl VoiceService { // 实现方法或特征
    pub fn new(config: &VoiceConfig, cache_dir: PathBuf) -> Result<Self> { // 定义公开函数 new
        std::fs::create_dir_all(&cache_dir) // 字段/参数 std
            .with_context(|| format!("创建语音缓存目录失败: {}", cache_dir.display()))?; // 错误处理与转换
        let (tx, rx) = mpsc::channel::<VoiceCommand>(); // 解构绑定变量
        let worker_config = config.clone(); // 绑定变量 worker_config
        let worker_cache = cache_dir.clone(); // 绑定变量 worker_cache
        std::thread::Builder::new() // 字段/参数 std
            .name("voice-worker".to_string()) // 调用方法 name
            .spawn(move || voice_worker(rx, worker_config, worker_cache)) // 调用方法 spawn
            .context("启动语音线程失败")?; // 错误处理与转换
        Ok(Self { // 返回成功结果
            tx, // 传入或列举 tx
            messages: config.messages.clone(), // 字段/参数 messages
            enabled: config.enabled && config.engine != "none", // 字段/参数 enabled
            cache_dir, // 传入或列举 cache_dir
        }) // 结束代码块
    } // 结束代码块

    pub fn enabled(&self) -> bool { // 定义公开函数 enabled
        self.enabled // 执行语句
    } // 结束代码块

    pub fn speak_random(&self) { // 定义公开函数 speak_random
        if !self.enabled || self.messages.is_empty() { // 条件判断
            return; // 返回结果
        } // 结束代码块
        let index = rand::thread_rng().gen_range(0..self.messages.len()); // 绑定变量 index
        self.speak(&self.messages[index]); // 调用 speak
    } // 结束代码块

    pub fn speak(&self, text: &str) { // 定义公开函数 speak
        if !self.enabled { // 条件判断
            return; // 返回结果
        } // 结束代码块
        let _ = self.tx.send(VoiceCommand::Speak(text.to_string())); // 绑定变量 _
    } // 结束代码块

    pub fn cache_dir(&self) -> &Path { // 定义公开函数 cache_dir
        &self.cache_dir // 执行语句
    } // 结束代码块
} // 结束代码块

impl VoiceNotifier for VoiceService { // 实现方法或特征
    fn enabled(&self) -> bool { // 定义函数 enabled
        self.enabled() // 调用 enabled
    } // 结束代码块

    fn speak_random(&self) { // 定义函数 speak_random
        self.speak_random(); // 调用 speak_random
    } // 结束代码块

    fn speak(&self, text: &str) { // 定义函数 speak
        self.speak(text); // 调用 speak
    } // 结束代码块
} // 结束代码块

impl Drop for VoiceService { // 实现方法或特征
    fn drop(&mut self) { // 定义函数 drop
        let _ = self.tx.send(VoiceCommand::Shutdown); // 绑定变量 _
        std::thread::sleep(Duration::from_millis(50)); // 字段/参数 std
    } // 结束代码块
} // 结束代码块

fn voice_worker(rx: mpsc::Receiver<VoiceCommand>, config: VoiceConfig, cache_dir: PathBuf) { // 定义函数 voice_worker
    while let Ok(command) = rx.recv() { // 模式匹配循环
        match command { // 模式匹配分支
            VoiceCommand::Shutdown => break, // 匹配分支处理
            VoiceCommand::Speak(text) => match ensure_voice_wav(&config, &cache_dir, &text) { // 匹配分支处理
                Ok(path) => { // 返回成功结果
                    if let Err(error) = play_wav(&path) { // 模式匹配条件分支
                        error!("播放语音失败: {error:#}"); // 记录运行日志
                    } // 结束代码块
                } // 结束代码块
                Err(error) => { // 返回错误结果
                    warn!("生成语音失败，尝试提示音: {error:#}"); // 记录运行日志
                    let beep = cache_dir.join("warning-beep.wav"); // 绑定变量 beep
                    if !beep.exists() { // 条件判断
                        let _ = generate_beep_wav(&beep); // 绑定变量 _
                    } // 结束代码块
                    if let Err(error) = play_wav(&beep) { // 模式匹配条件分支
                        error!("播放提示音失败: {error:#}"); // 记录运行日志
                    } // 结束代码块
                } // 结束代码块
            }, // 结束代码块
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

fn ensure_voice_wav(config: &VoiceConfig, cache_dir: &Path, text: &str) -> Result<PathBuf> { // 定义函数 ensure_voice_wav
    let mut hasher = Sha256::new(); // 声明可变变量 hasher
    hasher.update(text.as_bytes()); // 执行语句
    hasher.update(&config.voice_name.as_bytes()); // 执行语句
    hasher.update(config.rate.to_le_bytes()); // 执行语句
    let hash = hasher.finalize(); // 绑定变量 hash
    let name = format!( // 绑定变量 name
        "voice-{:x}.wav", // 执行语句
        &hash[..8].iter().fold(0u64, |acc, b| (acc << 8) | *b as u64) // 执行语句
    ); // 执行语句
    let path = cache_dir.join(name); // 绑定变量 path
    if path.exists() && path.metadata().map(|m| m.len() > 1024).unwrap_or(false) { // 条件判断
        return Ok(path); // 返回结果
    } // 结束代码块
    if config.engine != "sapi" { // 条件判断
        anyhow::bail!("当前只实现了 sapi 语音引擎，engine={}", config.engine); // 立即返回错误
    } // 结束代码块
    #[cfg(windows)] // 条件编译属性
    { // 开始代码块
        generate_sapi_wav(config, text, &path)?; // 调用 generate_sapi_wav
        if !path.exists() { // 条件判断
            anyhow::bail!("SAPI 没有生成语音文件"); // 立即返回错误
        } // 结束代码块
        info!("已生成语音缓存: {}", path.display()); // 记录运行日志
        Ok(path) // 返回成功结果
    } // 结束代码块
    #[cfg(not(windows))] // 条件编译属性
    { // 开始代码块
        anyhow::bail!("SAPI 只在 Windows 可用"); // 立即返回错误
    } // 结束代码块
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn assign_to_kill_on_close_job(child: &std::process::Child) { // 定义函数 assign_to_kill_on_close_job
    use std::ffi::c_void; // 引入模块 std::ffi::c_void
    use std::os::windows::io::AsRawHandle; // 引入模块 std::os::windows::io::AsRawHandle
    use std::sync::OnceLock; // 引入模块 std::sync::OnceLock
    use windows_sys::Win32::System::JobObjects::{ // 引入模块 windows_sys::Win32::System::JobObjects::
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, // 构造或分支 AssignProcessToJobObject
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation, // 构造或分支 JOBOBJECT_EXTENDED_LIMIT_INFORMATION
        SetInformationJobObject, // 构造或分支 SetInformationJobObject
    }; // 结束代码块

    static JOB: OnceLock<Option<isize>> = OnceLock::new(); // 定义静态变量 JOB
    let job_handle = JOB.get_or_init(|| unsafe { // 绑定变量 job_handle
        let job = CreateJobObjectW(std::ptr::null(), std::ptr::null()); // 绑定变量 job
        if job.is_null() { // 条件判断
            return None; // 返回结果
        } // 结束代码块
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed(); // 声明可变变量 info
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE; // 赋值 info.BasicLimitInform...
        let ok = SetInformationJobObject( // 绑定变量 ok
            job, // 传入或列举 job
            JobObjectExtendedLimitInformation, // 构造或分支 JobObjectExtendedLimitInformation
            &info as *const _ as *const c_void, // 执行语句
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32, // 字段/参数 std
        ); // 执行语句
        if ok == 0 { // 条件判断
            return None; // 返回结果
        } // 结束代码块
        Some(job as isize) // 构造有值选项
    }); // 结束代码块
    if let Some(job) = *job_handle { // 模式匹配条件分支
        unsafe { // 不安全代码块
            let _ = AssignProcessToJobObject(job as _, child.as_raw_handle() as _); // 绑定变量 _
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn wait_child_bounded(child: &mut std::process::Child, timeout: Duration) -> bool { // 定义函数 wait_child_bounded
    let deadline = std::time::Instant::now() + timeout; // 绑定变量 deadline
    while std::time::Instant::now() < deadline { // 条件循环
        match child.try_wait() { // 模式匹配分支
            Ok(Some(_)) | Err(_) => return true, // 返回成功结果
            Ok(None) => std::thread::sleep(Duration::from_millis(25)), // 返回成功结果
        } // 结束代码块
    } // 结束代码块
    !matches!(child.try_wait(), Ok(None)) // 执行语句
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn generate_sapi_wav(config: &VoiceConfig, text: &str, path: &Path) -> Result<()> { // 定义函数 generate_sapi_wav
    let escaped_text = text.replace('\'', "''"); // 绑定变量 escaped_text
    let escaped_voice = config.voice_name.replace('\'', "''"); // 绑定变量 escaped_voice
    let escaped_path = path.to_string_lossy().replace('\'', "''"); // 绑定变量 escaped_path
    let volume = (config.volume.clamp(0.0, 1.0) * 100.0).round() as i32; // 绑定变量 volume
    let script = format!( // 绑定变量 script
        "$ErrorActionPreference='Stop'; Add-Type -AssemblyName System.Speech; \
         $s=New-Object System.Speech.Synthesis.SpeechSynthesizer; \
         try{{$s.SelectVoice('{escaped_voice}')}}catch{{}}; \
         $s.Rate={rate}; $s.Volume={volume}; \
         $s.SetOutputToWaveFile('{escaped_path}'); $s.Speak('{escaped_text}'); $s.Dispose();", // 执行语句
        rate = config.rate.clamp(-10, 10), // 赋值 rate
    ); // 执行语句
    use std::os::windows::process::CommandExt; // 引入模块 std::os::windows::process::CommandExt
    let mut cmd = std::process::Command::new("powershell.exe"); // 声明可变变量 cmd
    cmd.args([ // 执行语句
        "-NoProfile", // 执行语句
        "-NonInteractive", // 执行语句
        "-ExecutionPolicy", // 执行语句
        "Bypass", // 执行语句
        "-Command", // 执行语句
        &script, // 执行语句
    ]) // 执行语句
    .creation_flags(0x0800_0000) // 调用方法 creation_flags
    .stdin(std::process::Stdio::null()) // 调用方法 stdin
    .stdout(std::process::Stdio::null()) // 调用方法 stdout
    .stderr(std::process::Stdio::null()); // 调用方法 stderr
    let mut child = cmd.spawn().context("启动 PowerShell/SAPI 失败")?; // 声明可变变量 child
    assign_to_kill_on_close_job(&child); // 调用 assign_to_kill_on_close_job
    let deadline = std::time::Instant::now() + Duration::from_secs(15); // 绑定变量 deadline
    loop { // 持续循环
        match child.try_wait().context("等待 PowerShell/SAPI 失败")? { // 模式匹配分支
            Some(status) if status.success() => return Ok(()), // 构造有值选项
            Some(status) => anyhow::bail!("PowerShell/SAPI 返回失败状态: {status}"), // 构造有值选项
            None if std::time::Instant::now() >= deadline => { // 匹配分支处理
                let _ = child.kill(); // 绑定变量 _
                let _ = wait_child_bounded(&mut child, Duration::from_secs(2)); // 绑定变量 _
                anyhow::bail!("PowerShell/SAPI 生成语音超时（已强制结束）"); // 立即返回错误
            } // 结束代码块
            None => std::thread::sleep(Duration::from_millis(50)), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

fn generate_beep_wav(path: &Path) -> Result<()> { // 定义函数 generate_beep_wav
    let sample_rate = 22_050u32; // 绑定变量 sample_rate
    let duration_s = 0.35f32; // 绑定变量 duration_s
    let samples = (sample_rate as f32 * duration_s) as usize; // 绑定变量 samples
    let mut data = Vec::with_capacity(44 + samples * 2); // 声明可变变量 data
    let data_len = (samples * 2) as u32; // 绑定变量 data_len
    data.extend_from_slice(b"RIFF"); // 执行语句
    data.extend_from_slice(&(36 + data_len).to_le_bytes()); // 执行语句
    data.extend_from_slice(b"WAVEfmt "); // 执行语句
    data.extend_from_slice(&16u32.to_le_bytes()); // 执行语句
    data.extend_from_slice(&1u16.to_le_bytes()); // 执行语句
    data.extend_from_slice(&1u16.to_le_bytes()); // 执行语句
    data.extend_from_slice(&sample_rate.to_le_bytes()); // 执行语句
    data.extend_from_slice(&(sample_rate * 2).to_le_bytes()); // 执行语句
    data.extend_from_slice(&2u16.to_le_bytes()); // 执行语句
    data.extend_from_slice(&16u16.to_le_bytes()); // 执行语句
    data.extend_from_slice(b"data"); // 执行语句
    data.extend_from_slice(&data_len.to_le_bytes()); // 执行语句
    for i in 0..samples { // 遍历循环
        let t = i as f32 / sample_rate as f32; // 绑定变量 t
        let envelope = (1.0 - t / duration_s).max(0.0); // 绑定变量 envelope
        let value = (880.0 * std::f32::consts::TAU * t).sin() * envelope * 0.25; // 绑定变量 value
        data.extend_from_slice(&((value * i16::MAX as f32) as i16).to_le_bytes()); // 执行语句
    } // 结束代码块
    std::fs::write(path, data)?; // 字段/参数 std
    Ok(()) // 返回成功结果
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn play_wav(path: &Path) -> Result<()> { // 定义函数 play_wav
    use std::os::windows::ffi::OsStrExt; // 引入模块 std::os::windows::ffi::OsStrExt
    use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_FILENAME, SND_NODEFAULT}; // 引入模块 windows_sys::Win32::Media::Audio::
    let wide: Vec<u16> = path // 绑定变量 wide
        .as_os_str() // 调用方法 as_os_str
        .encode_wide() // 调用方法 encode_wide
        .chain(std::iter::once(0)) // 调用方法 chain
        .collect(); // 收集为集合
    let ok = unsafe { // 绑定变量 ok
        PlaySoundW( // 调用 PlaySoundW
            wide.as_ptr(), // 执行语句
            std::ptr::null_mut(), // 字段/参数 std
            SND_FILENAME | SND_ASYNC | SND_NODEFAULT, // 执行语句
        ) // 结束代码块
    }; // 结束代码块
    if ok == 0 { // 条件判断
        anyhow::bail!("Windows PlaySoundW 返回 0"); // 立即返回错误
    } // 结束代码块
    Ok(()) // 返回成功结果
} // 结束代码块

#[cfg(not(windows))] // 条件编译属性
fn play_wav(path: &Path) -> Result<()> { // 定义函数 play_wav
    let status = std::process::Command::new("aplay") // 绑定变量 status
        .arg(path) // 调用方法 arg
        .status() // 调用方法 status
        .context("启动 aplay 失败")?; // 错误处理与转换
    if !status.success() { // 条件判断
        anyhow::bail!("aplay 播放失败: {status}"); // 立即返回错误
    } // 结束代码块
    Ok(()) // 返回成功结果
} // 结束代码块
