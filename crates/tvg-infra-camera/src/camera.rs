use tvg_domain::config::{CameraBackend, CameraConfig}; // 引入模块 tvg_domain::config::
pub use tvg_domain::frame::Frame; // 引入模块 tvg_domain::frame::Frame
use anyhow::{Context, Result, bail}; // 引入模块 anyhow::
use std::io::{BufReader, Read, Write}; // 引入模块 std::io::
use std::process::{Child, ChildStdin, Command, Stdio}; // 引入模块 std::process::
use std::sync::Arc; // 引入模块 std::sync::Arc
use std::time::{Duration, Instant}; // 引入模块 std::time::

#[cfg(windows)] // 条件编译属性
pub(crate) fn assign_to_kill_on_close_job(child: &Child) { // 定义公开函数 assign_to_kill_on_close_job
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

#[cfg(not(windows))] // 条件编译属性
pub(crate) fn assign_to_kill_on_close_job(_child: &Child) {} // 定义公开函数 assign_to_kill_on_close_job

pub(crate) fn wait_child_bounded(child: &mut Child, timeout: Duration) -> bool { // 定义公开函数 wait_child_bounded
    let deadline = Instant::now() + timeout; // 绑定变量 deadline
    while Instant::now() < deadline { // 条件循环
        match child.try_wait() { // 模式匹配分支
            Ok(Some(_)) | Err(_) => return true, // 返回成功结果
            Ok(None) => std::thread::sleep(Duration::from_millis(25)), // 返回成功结果
        } // 结束代码块
    } // 结束代码块
    !matches!(child.try_wait(), Ok(None)) // 执行语句
} // 结束代码块

pub fn frame_to_rgb_image(frame: &Frame) -> Result<image::RgbImage> { // 定义公开函数 frame_to_rgb_image
    image::RgbImage::from_raw(frame.width, frame.height, frame.rgb.as_ref().clone()) // 字段/参数 image
        .context("帧数据尺寸不匹配") // 错误处理与转换
} // 结束代码块

pub trait CameraSource { // 定义特征 CameraSource
    fn description(&self) -> String; // 定义函数 description
    fn next_frame(&mut self) -> Result<Frame>; // 定义函数 next_frame
} // 结束代码块

pub fn create_camera(config: &CameraConfig) -> Result<Box<dyn CameraSource>> { // 定义公开函数 create_camera
    match config.backend { // 模式匹配分支
        CameraBackend::Msmf => create_msmf(config), // 匹配分支处理
        CameraBackend::Rtsp => Ok(Box::new(RtspCamera::new(config)?)), // 匹配分支处理
        CameraBackend::Mock => Ok(Box::new(MockCamera::new(config))), // 匹配分支处理
    } // 结束代码块
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn create_msmf(config: &CameraConfig) -> Result<Box<dyn CameraSource>> { // 定义函数 create_msmf
    Ok(Box::new(MsmfCamera::new(config)?)) // 返回成功结果
} // 结束代码块

#[cfg(not(windows))] // 条件编译属性
fn create_msmf(_config: &CameraConfig) -> Result<Box<dyn CameraSource>> { // 定义函数 create_msmf
    bail!("MSMF 摄像头后端仅支持 Windows；请使用 rtsp 或 mock") // 立即返回错误
} // 结束代码块

#[cfg(windows)] // 条件编译属性
pub struct MsmfCamera { // 定义结构体 MsmfCamera
    camera: nokhwa::Camera, // 字段/参数 camera
    seq: u64, // 字段/参数 seq
    description: String, // 字段/参数 description
} // 结束代码块

#[cfg(windows)] // 条件编译属性
impl MsmfCamera { // 实现方法或特征
    fn new(config: &CameraConfig) -> Result<Self> { // 定义函数 new
        use nokhwa::{ // 引入模块 nokhwa::
            Camera, // 构造或分支 Camera
            pixel_format::RgbFormat, // 字段/参数 pixel_format
            utils::{ // 字段/参数 utils
                CameraFormat, CameraIndex, FrameFormat, RequestedFormat, RequestedFormatType, // 构造或分支 CameraFormat
                Resolution, // 构造或分支 Resolution
            }, // 结束代码块
        }; // 结束代码块
        let requested_format = CameraFormat::new( // 绑定变量 requested_format
            Resolution::new(config.width, config.height), // 执行语句
            FrameFormat::MJPEG, // 执行语句
            config.fps, // 执行语句
        ); // 执行语句
        let requested = // 绑定变量 requested
            RequestedFormat::new::<RgbFormat>(RequestedFormatType::Closest(requested_format)); // 执行语句
        let mut camera = Camera::new(CameraIndex::Index(config.index), requested) // 声明可变变量 camera
            .with_context(|| format!("打开摄像头 index={} 失败", config.index))?; // 错误处理与转换
        let format = camera.camera_format().clone(); // 绑定变量 format
        camera.open_stream().context("启动摄像头视频流失败")?; // 错误向上传播
        let description = format!( // 绑定变量 description
            "USB/MSMF #{} {}x{} (请求 {}fps)", // 执行语句
            config.index, // 执行语句
            format.resolution().width_x, // 执行语句
            format.resolution().height_y, // 执行语句
            config.fps // 执行语句
        ); // 执行语句
        Ok(Self { // 返回成功结果
            camera, // 传入或列举 camera
            seq: 0, // 字段/参数 seq
            description, // 传入或列举 description
        }) // 结束代码块
    } // 结束代码块
} // 结束代码块

#[cfg(windows)] // 条件编译属性
impl CameraSource for MsmfCamera { // 实现方法或特征
    fn description(&self) -> String { // 定义函数 description
        self.description.clone() // 执行语句
    } // 结束代码块

    fn next_frame(&mut self) -> Result<Frame> { // 定义函数 next_frame
        use nokhwa::pixel_format::RgbFormat; // 引入模块 nokhwa::pixel_format::RgbFormat
        let frame = self.camera.frame().context("读取摄像头帧失败")?; // 绑定变量 frame
        let image = frame // 绑定变量 image
            .decode_image::<RgbFormat>() // 调用方法 decode_image
            .context("解码摄像头帧失败")?; // 错误处理与转换
        self.seq += 1; // 执行语句
        Ok(Frame { // 返回成功结果
            width: image.width(), // 字段/参数 width
            height: image.height(), // 字段/参数 height
            rgb: Arc::new(image.into_raw()), // 字段/参数 rgb
            seq: self.seq, // 字段/参数 seq
            captured_at: Instant::now(), // 字段/参数 captured_at
        }) // 结束代码块
    } // 结束代码块
} // 结束代码块

pub struct RtspCamera { // 定义结构体 RtspCamera
    child: Child, // 字段/参数 child
    stdin: Option<ChildStdin>, // 字段/参数 stdin
    reader: BufReader<std::process::ChildStdout>, // 字段/参数 reader
    width: u32, // 字段/参数 width
    height: u32, // 字段/参数 height
    seq: u64, // 字段/参数 seq
    description: String, // 字段/参数 description
} // 结束代码块

impl RtspCamera { // 实现方法或特征
    fn new(config: &CameraConfig) -> Result<Self> { // 定义函数 new
        if config.rtsp_url.trim().is_empty() { // 条件判断
            bail!("RTSP 地址为空"); // 立即返回错误
        } // 结束代码块
        let mut cmd = Command::new(&config.ffmpeg_path); // 声明可变变量 cmd
        cmd.args([ // 执行语句
            "-hide_banner", // 执行语句
            "-loglevel", // 执行语句
            "error", // 执行语句
            "-rtsp_transport", // 执行语句
            "tcp", // 执行语句
            "-i", // 执行语句
            &config.rtsp_url, // 执行语句
            "-an", // 执行语句
            "-vf", // 执行语句
            &format!( // 执行语句
                "fps={},scale={}:{}", // 执行语句
                config.fps.max(1), // 执行语句
                config.width, // 执行语句
                config.height // 执行语句
            ), // 结束代码块
            "-f", // 执行语句
            "rawvideo", // 执行语句
            "-pix_fmt", // 执行语句
            "rgb24", // 执行语句
            "pipe:1", // 执行语句
        ]) // 执行语句
        .stdin(Stdio::piped()) // 调用方法 stdin
        .stdout(Stdio::piped()) // 调用方法 stdout
        .stderr(Stdio::null()); // 调用方法 stderr
        #[cfg(windows)] // 条件编译属性
        { // 开始代码块
            use std::os::windows::process::CommandExt; // 引入模块 std::os::windows::process::CommandExt
            cmd.creation_flags(0x0800_0000); // 执行语句
        } // 结束代码块
        let mut child = cmd // 声明可变变量 child
            .spawn() // 调用方法 spawn
            .with_context(|| format!("启动 ffmpeg 失败: {}", config.ffmpeg_path))?; // 错误处理与转换
        assign_to_kill_on_close_job(&child); // 调用 assign_to_kill_on_close_job
        let stdin = child.stdin.take(); // 绑定变量 stdin
        let stdout = child.stdout.take().context("获取 ffmpeg stdout 失败")?; // 绑定变量 stdout
        Ok(Self { // 返回成功结果
            child, // 传入或列举 child
            stdin, // 传入或列举 stdin
            reader: BufReader::new(stdout), // 字段/参数 reader
            width: config.width, // 字段/参数 width
            height: config.height, // 字段/参数 height
            seq: 0, // 字段/参数 seq
            description: format!("RTSP {}x{}", config.width, config.height), // 字段/参数 description
        }) // 结束代码块
    } // 结束代码块
} // 结束代码块

impl CameraSource for RtspCamera { // 实现方法或特征
    fn description(&self) -> String { // 定义函数 description
        self.description.clone() // 执行语句
    } // 结束代码块

    fn next_frame(&mut self) -> Result<Frame> { // 定义函数 next_frame
        let size = (self.width * self.height * 3) as usize; // 绑定变量 size
        let mut buffer = vec![0u8; size]; // 声明可变变量 buffer
        self.reader // 执行语句
            .read_exact(&mut buffer) // 调用方法 read_exact
            .context("读取 RTSP 原始帧失败（流可能已断开）")?; // 错误处理与转换
        self.seq += 1; // 执行语句
        Ok(Frame { // 返回成功结果
            width: self.width, // 字段/参数 width
            height: self.height, // 字段/参数 height
            rgb: Arc::new(buffer), // 字段/参数 rgb
            seq: self.seq, // 字段/参数 seq
            captured_at: Instant::now(), // 字段/参数 captured_at
        }) // 结束代码块
    } // 结束代码块
} // 结束代码块

impl Drop for RtspCamera { // 实现方法或特征
    fn drop(&mut self) { // 定义函数 drop
        if let Some(mut stdin) = self.stdin.take() { // 模式匹配条件分支
            let _ = stdin.write_all(b"q\n"); // 绑定变量 _
            let _ = stdin.flush(); // 绑定变量 _
        } // 结束代码块
        if !wait_child_bounded(&mut self.child, Duration::from_secs(1)) { // 条件判断
            let _ = self.child.kill(); // 绑定变量 _
            let _ = wait_child_bounded(&mut self.child, Duration::from_secs(2)); // 绑定变量 _
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

pub struct MockCamera { // 定义结构体 MockCamera
    width: u32, // 字段/参数 width
    height: u32, // 字段/参数 height
    seq: u64, // 字段/参数 seq
    started: Instant, // 字段/参数 started
    interval: Duration, // 字段/参数 interval
    last_frame: Option<Instant>, // 字段/参数 last_frame
} // 结束代码块

impl MockCamera { // 实现方法或特征
    fn new(config: &CameraConfig) -> Self { // 定义函数 new
        Self { // 构造或分支 Self
            width: config.width, // 字段/参数 width
            height: config.height, // 字段/参数 height
            seq: 0, // 字段/参数 seq
            started: Instant::now(), // 字段/参数 started
            interval: Duration::from_secs_f64(1.0 / config.fps.max(1) as f64), // 字段/参数 interval
            last_frame: None, // 字段/参数 last_frame
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

impl CameraSource for MockCamera { // 实现方法或特征
    fn description(&self) -> String { // 定义函数 description
        "Mock 模拟摄像头".to_string() // 执行语句
    } // 结束代码块

    fn next_frame(&mut self) -> Result<Frame> { // 定义函数 next_frame
        if let Some(last) = self.last_frame { // 模式匹配条件分支
            let elapsed = last.elapsed(); // 绑定变量 elapsed
            if elapsed < self.interval { // 条件判断
                std::thread::sleep(self.interval - elapsed); // 字段/参数 std
            } // 结束代码块
        } // 结束代码块
        self.last_frame = Some(Instant::now()); // 赋值 self.last_frame
        let width = self.width as usize; // 绑定变量 width
        let height = self.height as usize; // 绑定变量 height
        let mut rgb = [28u8, 32, 42].repeat(width * height); // 声明可变变量 rgb
        let t = self.started.elapsed().as_secs_f32() % 16.0; // 绑定变量 t
        // 0-4s 无人；4-10s 儿童在近区；10-16s 离开
        if (4.0..10.0).contains(&t) { // 条件判断
            let center_x = self.width as f32 * 0.5; // 绑定变量 center_x
            let top = self.height as f32 * 0.35; // 绑定变量 top
            let bottom = self.height as f32 * 0.92; // 绑定变量 bottom
            let half_w = self.width as f32 * 0.09; // 绑定变量 half_w
            let body = [245u8, 140, 40]; // 绑定变量 body
            for y in top as usize..bottom as usize { // 遍历循环
                let start = (y * width + (center_x - half_w) as usize) * 3; // 绑定变量 start
                let end = (y * width + (center_x + half_w) as usize) * 3; // 绑定变量 end
                for pixel in rgb[start..end].chunks_exact_mut(3) { // 遍历循环
                    pixel.copy_from_slice(&body); // 执行语句
                } // 结束代码块
            } // 结束代码块
            // 头部
            let head_r = self.width as f32 * 0.055; // 绑定变量 head_r
            let head_cy = top - head_r * 0.8; // 绑定变量 head_cy
            let head = [245u8, 190, 120]; // 绑定变量 head
            let y_min = (head_cy - head_r).max(0.0) as usize; // 绑定变量 y_min
            let y_max = (head_cy + head_r).min(self.height as f32) as usize; // 绑定变量 y_max
            let x_min = (center_x - head_r).max(0.0) as usize; // 绑定变量 x_min
            let x_max = (center_x + head_r).min(self.width as f32) as usize; // 绑定变量 x_max
            for y in y_min..y_max { // 遍历循环
                for x in x_min..x_max { // 遍历循环
                    let dx = x as f32 - center_x; // 绑定变量 dx
                    let dy = y as f32 - head_cy; // 绑定变量 dy
                    if dx * dx + dy * dy < head_r * head_r { // 条件判断
                        let index = (y * width + x) * 3; // 绑定变量 index
                        rgb[index..index + 3].copy_from_slice(&head); // 执行语句
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        // 简单的地面参考线
        let line_y = (self.height as f32 * 0.55) as usize; // 绑定变量 line_y
        let line_start = line_y * width * 3; // 绑定变量 line_start
        for pixel in rgb[line_start..line_start + width * 3].chunks_exact_mut(3) { // 遍历循环
            pixel.copy_from_slice(&[70u8, 90, 110]); // 执行语句
        } // 结束代码块
        self.seq += 1; // 执行语句
        Ok(Frame { // 返回成功结果
            width: self.width, // 字段/参数 width
            height: self.height, // 字段/参数 height
            rgb: Arc::new(rgb), // 字段/参数 rgb
            seq: self.seq, // 字段/参数 seq
            captured_at: Instant::now(), // 字段/参数 captured_at
        }) // 结束代码块
    } // 结束代码块
} // 结束代码块

#[cfg(windows)] // 条件编译属性
pub fn probe_cameras() -> Result<Vec<String>> { // 定义公开函数 probe_cameras
    use nokhwa::{query, utils::ApiBackend}; // 引入模块 nokhwa::
    let cameras = query(ApiBackend::MediaFoundation).context("枚举 MediaFoundation 摄像头失败")?; // 绑定变量 cameras
    Ok(cameras // 返回成功结果
        .into_iter() // 调用方法 into_iter
        .map(|camera| { // 映射转换值
            format!( // 格式化字符串
                "[{}] {} ({})", // 执行语句
                camera.index(), // 执行语句
                camera.human_name(), // 执行语句
                camera.description() // 执行语句
            ) // 结束代码块
        }) // 结束代码块
        .collect()) // 收集为集合
} // 结束代码块

#[cfg(not(windows))] // 条件编译属性
pub fn probe_cameras() -> Result<Vec<String>> { // 定义公开函数 probe_cameras
    bail!("摄像头枚举仅支持 Windows") // 立即返回错误
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn mock_camera_produces_frame() { // 定义函数 mock_camera_produces_frame
        let config = CameraConfig { // 绑定变量 config
            backend: CameraBackend::Mock, // 字段/参数 backend
            width: 320, // 字段/参数 width
            height: 240, // 字段/参数 height
            ..CameraConfig::default() // 链式调用
        }; // 结束代码块
        let mut camera = create_camera(&config).unwrap(); // 声明可变变量 camera
        let frame = camera.next_frame().unwrap(); // 绑定变量 frame
        assert_eq!(frame.width, 320); // 断言校验结果
        assert_eq!(frame.rgb.len(), 320 * 240 * 3); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn wait_child_bounded_returns_promptly_for_exited_child() { // 定义函数 wait_child_bounded_returns_promptly_for_exited_child
        #[cfg(windows)] // 条件编译属性
        let mut child = Command::new("cmd").args(["/C", "exit 0"]).spawn().unwrap(); // 声明可变变量 child
        #[cfg(not(windows))] // 条件编译属性
        let mut child = Command::new("true").spawn().unwrap(); // 声明可变变量 child
        assert!(wait_child_bounded(&mut child, Duration::from_secs(2))); // 断言校验结果
    } // 结束代码块
} // 结束代码块
