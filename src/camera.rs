use crate::config::{CameraBackend, CameraConfig};
use anyhow::{Context, Result, bail};
use std::io::{BufReader, Read};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::Instant;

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
        let mut child = Command::new(&config.ffmpeg_path)
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-rtsp_transport",
                "tcp",
                "-i",
                &config.rtsp_url,
                "-an",
                "-vf",
                &format!("scale={}:{}", config.width, config.height),
                "-f",
                "rawvideo",
                "-pix_fmt",
                "rgb24",
                "pipe:1",
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .with_context(|| format!("启动 ffmpeg 失败: {}", config.ffmpeg_path))?;
        let stdout = child.stdout.take().context("获取 ffmpeg stdout 失败")?;
        Ok(Self {
            child,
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
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub struct MockCamera {
    width: u32,
    height: u32,
    seq: u64,
    started: Instant,
}

impl MockCamera {
    fn new(config: &CameraConfig) -> Self {
        Self {
            width: config.width,
            height: config.height,
            seq: 0,
            started: Instant::now(),
        }
    }
}

impl CameraSource for MockCamera {
    fn description(&self) -> String {
        "Mock 模拟摄像头".to_string()
    }

    fn next_frame(&mut self) -> Result<Frame> {
        use image::{Rgb, RgbImage};
        let mut image = RgbImage::from_pixel(self.width, self.height, Rgb([28, 32, 42]));
        let t = self.started.elapsed().as_secs_f32() % 16.0;
        // 0-4s 无人；4-10s 儿童在近区；10-16s 离开
        if (4.0..10.0).contains(&t) {
            let center_x = self.width as f32 * 0.5;
            let top = self.height as f32 * 0.35;
            let bottom = self.height as f32 * 0.92;
            let half_w = self.width as f32 * 0.09;
            for y in top as u32..bottom as u32 {
                for x in (center_x - half_w) as u32..(center_x + half_w) as u32 {
                    if x < self.width && y < self.height {
                        image.put_pixel(x, y, Rgb([245, 140, 40]));
                    }
                }
            }
            // 头部
            let head_r = self.width as f32 * 0.055;
            let head_cy = top - head_r * 0.8;
            for y in 0..self.height {
                for x in 0..self.width {
                    let dx = x as f32 - center_x;
                    let dy = y as f32 - head_cy;
                    if dx * dx + dy * dy < head_r * head_r {
                        image.put_pixel(x, y, Rgb([245, 190, 120]));
                    }
                }
            }
        }
        // 简单的地面参考线
        for x in 0..self.width {
            let y = (self.height as f32 * 0.55) as u32;
            image.put_pixel(x, y, Rgb([70, 90, 110]));
        }
        self.seq += 1;
        Ok(Frame {
            width: self.width,
            height: self.height,
            rgb: Arc::new(image.into_raw()),
            seq: self.seq,
            captured_at: Instant::now(),
        })
    }
}

pub struct MockDetectorScanner;

impl MockDetectorScanner {
    pub fn scan(frame: &Frame) -> Vec<(crate::geometry::BBox, f32)> {
        let mut min_x = u32::MAX;
        let mut min_y = u32::MAX;
        let mut max_x = 0u32;
        let mut max_y = 0u32;
        let mut found = false;
        for y in 0..frame.height {
            for x in 0..frame.width {
                let idx = ((y * frame.width + x) * 3) as usize;
                let r = frame.rgb[idx];
                let g = frame.rgb[idx + 1];
                let b = frame.rgb[idx + 2];
                if r > 220 && g > 80 && g < 220 && b < 80 {
                    found = true;
                    min_x = min_x.min(x);
                    min_y = min_y.min(y);
                    max_x = max_x.max(x);
                    max_y = max_y.max(y);
                }
            }
        }
        if found && max_x > min_x && max_y > min_y {
            vec![(
                crate::geometry::BBox::new(min_x as f32, min_y as f32, max_x as f32, max_y as f32),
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
}
