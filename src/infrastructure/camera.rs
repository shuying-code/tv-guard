use crate::infrastructure::config::{CameraBackend, CameraConfig};
use anyhow::{Context, Result, bail};
use std::io::{BufReader, Read, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[cfg(windows)]
pub(crate) fn assign_to_kill_on_close_job(child: &Child) {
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

#[cfg(not(windows))]
pub(crate) fn assign_to_kill_on_close_job(_child: &Child) {}

pub(crate) fn wait_child_bounded(child: &mut Child, timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        match child.try_wait() {
            Ok(Some(_)) | Err(_) => return true,
            Ok(None) => std::thread::sleep(Duration::from_millis(25)),
        }
    }
    !matches!(child.try_wait(), Ok(None))
}

#[derive(Debug, Clone)]
pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub rgb: Arc<Vec<u8>>,
    pub seq: u64,
    pub captured_at: Instant,
}

impl Frame {
    pub fn to_rgb_image(&self) -> Result<image::RgbImage> {
        image::RgbImage::from_raw(self.width, self.height, self.rgb.as_ref().clone())
            .context("帧数据尺寸不匹配")
    }
}

pub trait CameraSource {
    fn description(&self) -> String;
    fn next_frame(&mut self) -> Result<Frame>;
}

pub fn create_camera(config: &CameraConfig) -> Result<Box<dyn CameraSource>> {
    match config.backend {
        CameraBackend::Msmf => create_msmf(config),
        CameraBackend::Rtsp => Ok(Box::new(RtspCamera::new(config)?)),
        CameraBackend::Mock => Ok(Box::new(MockCamera::new(config))),
    }
}

#[cfg(windows)]
fn create_msmf(config: &CameraConfig) -> Result<Box<dyn CameraSource>> {
    Ok(Box::new(MsmfCamera::new(config)?))
}

#[cfg(not(windows))]
fn create_msmf(_config: &CameraConfig) -> Result<Box<dyn CameraSource>> {
    bail!("MSMF 摄像头后端仅支持 Windows；请使用 rtsp 或 mock")
}

#[cfg(windows)]
pub struct MsmfCamera {
    camera: nokhwa::Camera,
    seq: u64,
    description: String,
}

#[cfg(windows)]
impl MsmfCamera {
    fn new(config: &CameraConfig) -> Result<Self> {
        use nokhwa::{
            Camera,
            pixel_format::RgbFormat,
            utils::{
                CameraFormat, CameraIndex, FrameFormat, RequestedFormat, RequestedFormatType,
                Resolution,
            },
        };
        let requested_format = CameraFormat::new(
            Resolution::new(config.width, config.height),
            FrameFormat::MJPEG,
            config.fps,
        );
        let requested =
            RequestedFormat::new::<RgbFormat>(RequestedFormatType::Closest(requested_format));
        let mut camera = Camera::new(CameraIndex::Index(config.index), requested)
            .with_context(|| format!("打开摄像头 index={} 失败", config.index))?;
        let format = camera.camera_format().clone();
        camera.open_stream().context("启动摄像头视频流失败")?;
        let description = format!(
            "USB/MSMF #{} {}x{} (请求 {}fps)",
            config.index,
            format.resolution().width_x,
            format.resolution().height_y,
            config.fps
        );
        Ok(Self {
            camera,
            seq: 0,
            description,
        })
    }
}

#[cfg(windows)]
impl CameraSource for MsmfCamera {
    fn description(&self) -> String {
        self.description.clone()
    }

    fn next_frame(&mut self) -> Result<Frame> {
        use nokhwa::pixel_format::RgbFormat;
        let frame = self.camera.frame().context("读取摄像头帧失败")?;
        let image = frame
            .decode_image::<RgbFormat>()
            .context("解码摄像头帧失败")?;
        self.seq += 1;
        Ok(Frame {
            width: image.width(),
            height: image.height(),
            rgb: Arc::new(image.into_raw()),
            seq: self.seq,
            captured_at: Instant::now(),
        })
    }
}

pub struct RtspCamera {
    child: Child,
    stdin: Option<ChildStdin>,
    reader: BufReader<std::process::ChildStdout>,
    width: u32,
    height: u32,
    seq: u64,
    description: String,
}

impl RtspCamera {
    fn new(config: &CameraConfig) -> Result<Self> {
        if config.rtsp_url.trim().is_empty() {
            bail!("RTSP 地址为空");
        }
        let mut cmd = Command::new(&config.ffmpeg_path);
        cmd.args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-rtsp_transport",
            "tcp",
            "-i",
            &config.rtsp_url,
            "-an",
            "-vf",
            &format!(
                "fps={},scale={}:{}",
                config.fps.max(1),
                config.width,
                config.height
            ),
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgb24",
            "pipe:1",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000);
        }
        let mut child = cmd
            .spawn()
            .with_context(|| format!("启动 ffmpeg 失败: {}", config.ffmpeg_path))?;
        assign_to_kill_on_close_job(&child);
        let stdin = child.stdin.take();
        let stdout = child.stdout.take().context("获取 ffmpeg stdout 失败")?;
        Ok(Self {
            child,
            stdin,
            reader: BufReader::new(stdout),
            width: config.width,
            height: config.height,
            seq: 0,
            description: format!("RTSP {}x{}", config.width, config.height),
        })
    }
}

impl CameraSource for RtspCamera {
    fn description(&self) -> String {
        self.description.clone()
    }

    fn next_frame(&mut self) -> Result<Frame> {
        let size = (self.width * self.height * 3) as usize;
        let mut buffer = vec![0u8; size];
        self.reader
            .read_exact(&mut buffer)
            .context("读取 RTSP 原始帧失败（流可能已断开）")?;
        self.seq += 1;
        Ok(Frame {
            width: self.width,
            height: self.height,
            rgb: Arc::new(buffer),
            seq: self.seq,
            captured_at: Instant::now(),
        })
    }
}

impl Drop for RtspCamera {
    fn drop(&mut self) {
        if let Some(mut stdin) = self.stdin.take() {
            let _ = stdin.write_all(b"q\n");
            let _ = stdin.flush();
        }
        if !wait_child_bounded(&mut self.child, Duration::from_secs(1)) {
            let _ = self.child.kill();
            let _ = wait_child_bounded(&mut self.child, Duration::from_secs(2));
        }
    }
}

pub struct MockCamera {
    width: u32,
    height: u32,
    seq: u64,
    started: Instant,
    interval: Duration,
    last_frame: Option<Instant>,
}

impl MockCamera {
    fn new(config: &CameraConfig) -> Self {
        Self {
            width: config.width,
            height: config.height,
            seq: 0,
            started: Instant::now(),
            interval: Duration::from_secs_f64(1.0 / config.fps.max(1) as f64),
            last_frame: None,
        }
    }
}

impl CameraSource for MockCamera {
    fn description(&self) -> String {
        "Mock 模拟摄像头".to_string()
    }

    fn next_frame(&mut self) -> Result<Frame> {
        if let Some(last) = self.last_frame {
            let elapsed = last.elapsed();
            if elapsed < self.interval {
                std::thread::sleep(self.interval - elapsed);
            }
        }
        self.last_frame = Some(Instant::now());
        let width = self.width as usize;
        let height = self.height as usize;
        let mut rgb = [28u8, 32, 42].repeat(width * height);
        let t = self.started.elapsed().as_secs_f32() % 16.0;
        // 0-4s 无人；4-10s 儿童在近区；10-16s 离开
        if (4.0..10.0).contains(&t) {
            let center_x = self.width as f32 * 0.5;
            let top = self.height as f32 * 0.35;
            let bottom = self.height as f32 * 0.92;
            let half_w = self.width as f32 * 0.09;
            let body = [245u8, 140, 40];
            for y in top as usize..bottom as usize {
                let start = (y * width + (center_x - half_w) as usize) * 3;
                let end = (y * width + (center_x + half_w) as usize) * 3;
                for pixel in rgb[start..end].chunks_exact_mut(3) {
                    pixel.copy_from_slice(&body);
                }
            }
            // 头部
            let head_r = self.width as f32 * 0.055;
            let head_cy = top - head_r * 0.8;
            let head = [245u8, 190, 120];
            let y_min = (head_cy - head_r).max(0.0) as usize;
            let y_max = (head_cy + head_r).min(self.height as f32) as usize;
            let x_min = (center_x - head_r).max(0.0) as usize;
            let x_max = (center_x + head_r).min(self.width as f32) as usize;
            for y in y_min..y_max {
                for x in x_min..x_max {
                    let dx = x as f32 - center_x;
                    let dy = y as f32 - head_cy;
                    if dx * dx + dy * dy < head_r * head_r {
                        let index = (y * width + x) * 3;
                        rgb[index..index + 3].copy_from_slice(&head);
                    }
                }
            }
        }
        // 简单的地面参考线
        let line_y = (self.height as f32 * 0.55) as usize;
        let line_start = line_y * width * 3;
        for pixel in rgb[line_start..line_start + width * 3].chunks_exact_mut(3) {
            pixel.copy_from_slice(&[70u8, 90, 110]);
        }
        self.seq += 1;
        Ok(Frame {
            width: self.width,
            height: self.height,
            rgb: Arc::new(rgb),
            seq: self.seq,
            captured_at: Instant::now(),
        })
    }
}

pub struct MockDetectorScanner;

impl MockDetectorScanner {
    pub fn scan(frame: &Frame) -> Vec<(crate::domain::geometry::BBox, f32)> {
        let mut min_x = u32::MAX;
        let mut min_y = u32::MAX;
        let mut max_x = 0u32;
        let mut max_y = 0u32;
        let mut found = false;
        let width = frame.width;
        for (index, pixel) in frame.rgb.chunks_exact(3).enumerate() {
            if pixel[0] > 220 && pixel[1] > 80 && pixel[1] < 220 && pixel[2] < 80 {
                let x = index as u32 % width;
                let y = index as u32 / width;
                found = true;
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
        if found && max_x > min_x && max_y > min_y {
            vec![(
                crate::domain::geometry::BBox::new(
                    min_x as f32,
                    min_y as f32,
                    max_x as f32,
                    max_y as f32,
                ),
                0.99,
            )]
        } else {
            Vec::new()
        }
    }
}

#[cfg(windows)]
pub fn probe_cameras() -> Result<Vec<String>> {
    use nokhwa::{query, utils::ApiBackend};
    let cameras = query(ApiBackend::MediaFoundation).context("枚举 MediaFoundation 摄像头失败")?;
    Ok(cameras
        .into_iter()
        .map(|camera| {
            format!(
                "[{}] {} ({})",
                camera.index(),
                camera.human_name(),
                camera.description()
            )
        })
        .collect())
}

#[cfg(not(windows))]
pub fn probe_cameras() -> Result<Vec<String>> {
    bail!("摄像头枚举仅支持 Windows")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mock_camera_produces_frame() {
        let config = CameraConfig {
            backend: CameraBackend::Mock,
            width: 320,
            height: 240,
            ..CameraConfig::default()
        };
        let mut camera = create_camera(&config).unwrap();
        let frame = camera.next_frame().unwrap();
        assert_eq!(frame.width, 320);
        assert_eq!(frame.rgb.len(), 320 * 240 * 3);
    }

    #[test]
    fn wait_child_bounded_returns_promptly_for_exited_child() {
        #[cfg(windows)]
        let mut child = Command::new("cmd").args(["/C", "exit 0"]).spawn().unwrap();
        #[cfg(not(windows))]
        let mut child = Command::new("true").spawn().unwrap();
        assert!(wait_child_bounded(&mut child, Duration::from_secs(2)));
    }
}
