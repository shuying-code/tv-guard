use tvg_domain::config::VoiceConfig;
use tvg_domain::traits::VoiceNotifier;
use anyhow::{Context, Result};
use rand::Rng;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;
use tracing::{error, info, warn};

#[derive(Debug)]
enum VoiceCommand {
    Speak(String),
    Shutdown,
}

pub struct VoiceService {
    tx: mpsc::Sender<VoiceCommand>,
    messages: Vec<String>,
    enabled: bool,
    cache_dir: PathBuf,
}

impl VoiceService {
    pub fn new(config: &VoiceConfig, cache_dir: PathBuf) -> Result<Self> {
        std::fs::create_dir_all(&cache_dir)
            .with_context(|| format!("创建语音缓存目录失败: {}", cache_dir.display()))?;
        let (tx, rx) = mpsc::channel::<VoiceCommand>();
        let worker_config = config.clone();
        let worker_cache = cache_dir.clone();
        std::thread::Builder::new()
            .name("voice-worker".to_string())
            .spawn(move || voice_worker(rx, worker_config, worker_cache))
            .context("启动语音线程失败")?;
        Ok(Self {
            tx,
            messages: config.messages.clone(),
            enabled: config.enabled && config.engine != "none",
            cache_dir,
        })
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn speak_random(&self) {
        if !self.enabled || self.messages.is_empty() {
            return;
        }
        let index = rand::thread_rng().gen_range(0..self.messages.len());
        self.speak(&self.messages[index]);
    }

    pub fn speak(&self, text: &str) {
        if !self.enabled {
            return;
        }
        let _ = self.tx.send(VoiceCommand::Speak(text.to_string()));
    }

    pub fn cache_dir(&self) -> &Path {
        &self.cache_dir
    }
}

impl VoiceNotifier for VoiceService {
    fn enabled(&self) -> bool {
        self.enabled()
    }

    fn speak_random(&self) {
        self.speak_random();
    }

    fn speak(&self, text: &str) {
        self.speak(text);
    }
}

impl Drop for VoiceService {
    fn drop(&mut self) {
        let _ = self.tx.send(VoiceCommand::Shutdown);
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn voice_worker(rx: mpsc::Receiver<VoiceCommand>, config: VoiceConfig, cache_dir: PathBuf) {
    while let Ok(command) = rx.recv() {
        match command {
            VoiceCommand::Shutdown => break,
            VoiceCommand::Speak(text) => match ensure_voice_wav(&config, &cache_dir, &text) {
                Ok(path) => {
                    if let Err(error) = play_wav(&path) {
                        error!("播放语音失败: {error:#}");
                    }
                }
                Err(error) => {
                    warn!("生成语音失败，尝试提示音: {error:#}");
                    let beep = cache_dir.join("warning-beep.wav");
                    if !beep.exists() {
                        let _ = generate_beep_wav(&beep);
                    }
                    if let Err(error) = play_wav(&beep) {
                        error!("播放提示音失败: {error:#}");
                    }
                }
            },
        }
    }
}

fn ensure_voice_wav(config: &VoiceConfig, cache_dir: &Path, text: &str) -> Result<PathBuf> {
    let mut hasher = Sha256::new();
    hasher.update(text.as_bytes());
    hasher.update(&config.voice_name.as_bytes());
    hasher.update(config.rate.to_le_bytes());
    let hash = hasher.finalize();
    let name = format!(
        "voice-{:x}.wav",
        &hash[..8].iter().fold(0u64, |acc, b| (acc << 8) | *b as u64)
    );
    let path = cache_dir.join(name);
    if path.exists() && path.metadata().map(|m| m.len() > 1024).unwrap_or(false) {
        return Ok(path);
    }
    if config.engine != "sapi" {
        anyhow::bail!("当前只实现了 sapi 语音引擎，engine={}", config.engine);
    }
    #[cfg(windows)]
    {
        generate_sapi_wav(config, text, &path)?;
        if !path.exists() {
            anyhow::bail!("SAPI 没有生成语音文件");
        }
        info!("已生成语音缓存: {}", path.display());
        Ok(path)
    }
    #[cfg(not(windows))]
    {
        anyhow::bail!("SAPI 只在 Windows 可用");
    }
}

#[cfg(windows)]
fn assign_to_kill_on_close_job(child: &std::process::Child) {
    use std::ffi::c_void;
    use std::os::windows::io::AsRawHandle;
    use std::sync::OnceLock;
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
        SetInformationJobObject,
    };

    static JOB: OnceLock<Option<isize>> = OnceLock::new();
    let job_handle = JOB.get_or_init(|| unsafe {
        let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if job.is_null() {
            return None;
        }
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let ok = SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            &info as *const _ as *const c_void,
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        );
        if ok == 0 {
            return None;
        }
        Some(job as isize)
    });
    if let Some(job) = *job_handle {
        unsafe {
            let _ = AssignProcessToJobObject(job as _, child.as_raw_handle() as _);
        }
    }
}

#[cfg(windows)]
fn wait_child_bounded(child: &mut std::process::Child, timeout: Duration) -> bool {
    let deadline = std::time::Instant::now() + timeout;
    while std::time::Instant::now() < deadline {
        match child.try_wait() {
            Ok(Some(_)) | Err(_) => return true,
            Ok(None) => std::thread::sleep(Duration::from_millis(25)),
        }
    }
    !matches!(child.try_wait(), Ok(None))
}

#[cfg(windows)]
fn generate_sapi_wav(config: &VoiceConfig, text: &str, path: &Path) -> Result<()> {
    let escaped_text = text.replace('\'', "''");
    let escaped_voice = config.voice_name.replace('\'', "''");
    let escaped_path = path.to_string_lossy().replace('\'', "''");
    let volume = (config.volume.clamp(0.0, 1.0) * 100.0).round() as i32;
    let script = format!(
        "$ErrorActionPreference='Stop'; Add-Type -AssemblyName System.Speech; \
         $s=New-Object System.Speech.Synthesis.SpeechSynthesizer; \
         try{{$s.SelectVoice('{escaped_voice}')}}catch{{}}; \
         $s.Rate={rate}; $s.Volume={volume}; \
         $s.SetOutputToWaveFile('{escaped_path}'); $s.Speak('{escaped_text}'); $s.Dispose();",
        rate = config.rate.clamp(-10, 10),
    );
    use std::os::windows::process::CommandExt;
    let mut cmd = std::process::Command::new("powershell.exe");
    cmd.args([
        "-NoProfile",
        "-NonInteractive",
        "-ExecutionPolicy",
        "Bypass",
        "-Command",
        &script,
    ])
    .creation_flags(0x0800_0000)
    .stdin(std::process::Stdio::null())
    .stdout(std::process::Stdio::null())
    .stderr(std::process::Stdio::null());
    let mut child = cmd.spawn().context("启动 PowerShell/SAPI 失败")?;
    assign_to_kill_on_close_job(&child);
    let deadline = std::time::Instant::now() + Duration::from_secs(15);
    loop {
        match child.try_wait().context("等待 PowerShell/SAPI 失败")? {
            Some(status) if status.success() => return Ok(()),
            Some(status) => anyhow::bail!("PowerShell/SAPI 返回失败状态: {status}"),
            None if std::time::Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = wait_child_bounded(&mut child, Duration::from_secs(2));
                anyhow::bail!("PowerShell/SAPI 生成语音超时（已强制结束）");
            }
            None => std::thread::sleep(Duration::from_millis(50)),
        }
    }
}

fn generate_beep_wav(path: &Path) -> Result<()> {
    let sample_rate = 22_050u32;
    let duration_s = 0.35f32;
    let samples = (sample_rate as f32 * duration_s) as usize;
    let mut data = Vec::with_capacity(44 + samples * 2);
    let data_len = (samples * 2) as u32;
    data.extend_from_slice(b"RIFF");
    data.extend_from_slice(&(36 + data_len).to_le_bytes());
    data.extend_from_slice(b"WAVEfmt ");
    data.extend_from_slice(&16u32.to_le_bytes());
    data.extend_from_slice(&1u16.to_le_bytes());
    data.extend_from_slice(&1u16.to_le_bytes());
    data.extend_from_slice(&sample_rate.to_le_bytes());
    data.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    data.extend_from_slice(&2u16.to_le_bytes());
    data.extend_from_slice(&16u16.to_le_bytes());
    data.extend_from_slice(b"data");
    data.extend_from_slice(&data_len.to_le_bytes());
    for i in 0..samples {
        let t = i as f32 / sample_rate as f32;
        let envelope = (1.0 - t / duration_s).max(0.0);
        let value = (880.0 * std::f32::consts::TAU * t).sin() * envelope * 0.25;
        data.extend_from_slice(&((value * i16::MAX as f32) as i16).to_le_bytes());
    }
    std::fs::write(path, data)?;
    Ok(())
}

#[cfg(windows)]
fn play_wav(path: &Path) -> Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_FILENAME, SND_NODEFAULT};
    let wide: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let ok = unsafe {
        PlaySoundW(
            wide.as_ptr(),
            std::ptr::null_mut(),
            SND_FILENAME | SND_ASYNC | SND_NODEFAULT,
        )
    };
    if ok == 0 {
        anyhow::bail!("Windows PlaySoundW 返回 0");
    }
    Ok(())
}

#[cfg(not(windows))]
fn play_wav(path: &Path) -> Result<()> {
    let status = std::process::Command::new("aplay")
        .arg(path)
        .status()
        .context("启动 aplay 失败")?;
    if !status.success() {
        anyhow::bail!("aplay 播放失败: {status}");
    }
    Ok(())
}
