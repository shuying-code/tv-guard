use anyhow::{Context, Result}; // 引入模块 anyhow::
use parking_lot::{Condvar, Mutex}; // 引入模块 parking_lot::
use std::path::{Path, PathBuf}; // 引入模块 std::path::
use std::sync::Arc; // 引入模块 std::sync::Arc
use std::time::{Duration, Instant}; // 引入模块 std::time::
use tokio::sync::watch; // 引入模块 tokio::sync::watch
use tracing::{error, info, warn}; // 引入模块 tracing::
use tracing_subscriber::layer::SubscriberExt; // 引入模块 tracing_subscriber::layer::SubscriberExt
use tracing_subscriber::util::SubscriberInitExt; // 引入模块 tracing_subscriber::util::SubscriberI...
use tvg_domain::config::{CameraBackend, Config, TargetMode}; // 引入模块 tvg_domain::config::
use tvg_domain::frame::Frame; // 引入模块 tvg_domain::frame::Frame
use tvg_domain::geometry::{ // 引入模块 tvg_domain::geometry::
    GroundHomography, estimate_height_cm, point_in_polygon, zone_overlap_ratio, // 构造或分支 GroundHomography
}; // 结束代码块
use tvg_domain::policy::{PolicyAction, PolicyEngine, PolicyState, PolicyTiming}; // 引入模块 tvg_domain::policy::
use tvg_domain::state::{AppState, PreviewJob, TrackView, track_view}; // 引入模块 tvg_domain::state::
use tvg_domain::tracker::{TrackedBox, Tracker}; // 引入模块 tvg_domain::tracker::
use tvg_infra_actuators::audio::VoiceService; // 引入模块 tvg_infra_actuators::audio::VoiceService
use tvg_infra_actuators::overlay::{encode_jpeg, render_overlay}; // 引入模块 tvg_infra_actuators::overlay::
use tvg_infra_actuators::tv::TvManager; // 引入模块 tvg_infra_actuators::tv::TvManager
use tvg_infra_camera::camera::create_camera; // 引入模块 tvg_infra_camera::camera::create_camera
use tvg_infra_vision::detector::{PersonDetector, create_detector}; // 引入模块 tvg_infra_vision::detector::
use tvg_interfaces_web as web; // 引入模块 tvg_interfaces_web as web

const PREVIEW_MAX_WIDTH: u32 = 640; // 定义常量 PREVIEW_MAX_WIDTH
const PREVIEW_INTERVAL: Duration = Duration::from_millis(80); // 定义常量 PREVIEW_INTERVAL

#[derive(Debug, Clone)] // 派生常用特征实现
pub struct ProcessedFrame { // 定义结构体 ProcessedFrame
    pub processed_at: Instant, // 字段/参数 processed_at
    pub targets_in_zone: usize, // 字段/参数 targets_in_zone
} // 结束代码块

pub async fn run(config_path: PathBuf) -> Result<()> { // 定义公开异步函数 run
    run_with_shutdown(config_path, None).await // 调用 run_with_shutdown
} // 结束代码块

pub async fn run_with_shutdown( // 定义公开异步函数 run_with_shutdown
    config_path: PathBuf, // 字段/参数 config_path
    shutdown: Option<tokio::sync::oneshot::Receiver<()>>, // 字段/参数 shutdown
) -> Result<()> { // 执行语句
    let config_path = config_path // 绑定变量 config_path
        .canonicalize() // 调用方法 canonicalize
        .with_context(|| format!("配置文件不存在: {}", config_path.display()))?; // 错误处理与转换
    let config = Config::load(&config_path)?; // 绑定变量 config
    let _log_guard = init_logging(&config, &config_path)?; // 绑定变量 _log_guard
    info!( // 记录运行日志
        "启动 {}，配置文件 {}", // 执行语句
        config.app.name, // 执行语句
        config_path.display() // 执行语句
    ); // 执行语句

    let data_dir = config.data_dir(); // 绑定变量 data_dir
    std::fs::create_dir_all(&data_dir)?; // 字段/参数 std
    let cache_dir = data_dir.join("voice"); // 绑定变量 cache_dir
    let voice = Arc::new(VoiceService::new(&config.voice, cache_dir)?); // 绑定变量 voice
    let project_root = config_path.parent().unwrap_or_else(|| Path::new(".")); // 绑定变量 project_root
    let tv = Arc::new(TvManager::new(&config.tv, project_root)?); // 绑定变量 tv
    let state = AppState::new( // 绑定变量 state
        config.clone(), // 执行语句
        config_path.clone(), // 执行语句
        tv.clone(), // 执行语句
        voice.clone(), // 执行语句
    ); // 执行语句

    if state.previous_enforcement_active() { // 条件判断
        warn!("检测到上次异常退出时电视处于强制状态，正在恢复"); // 记录运行日志
        let _ = tv.resume_all().await; // 绑定变量 _
        state.mark_enforcement(false); // 执行语句
        state.push_event("warn", "recovery", "已恢复上次异常退出时的电视状态"); // 执行语句
    } // 结束代码块

    let bind_addr = format!("{}:{}", config.web.bind, config.web.port); // 绑定变量 bind_addr
    let listener = tokio::net::TcpListener::bind(&bind_addr) // 绑定变量 listener
        .await // 等待异步操作完成
        .with_context(|| format!("Web 控制台端口绑定失败: {bind_addr}"))?; // 错误处理与转换
    info!("Web 控制台: http://{bind_addr}"); // 记录运行日志
    let web_state = state.clone(); // 绑定变量 web_state
    let web_task = tokio::spawn(async move { // 绑定变量 web_task
        if let Err(error) = web::serve(listener, web_state).await { // 模式匹配条件分支
            error!("Web 控制台退出: {error:#}"); // 记录运行日志
        } // 结束代码块
    }); // 结束代码块

    let processed_rx = start_pipeline(state.clone(), config_path.clone(), config.clone()); // 绑定变量 processed_rx
    let policy_state = state.clone(); // 绑定变量 policy_state
    let policy_task = tokio::spawn(async move { // 绑定变量 policy_task
        policy_loop(policy_state, processed_rx).await; // 调用 policy_loop
    }); // 结束代码块
    let health_task = spawn_health_task(state.clone()); // 绑定变量 health_task

    tokio::select! { // 字段/参数 tokio
        _ = tokio::signal::ctrl_c() => { // 匹配分支处理
            info!("收到退出信号"); // 记录运行日志
        } // 结束代码块
        _ = async move { // 赋值 _
            if let Some(receiver) = shutdown { // 模式匹配条件分支
                let _ = receiver.await; // 绑定变量 _
            } else { // 否则分支
                std::future::pending::<()>().await; // 字段/参数 std
            } // 结束代码块
        } => { // 匹配分支处理
            info!("收到服务停止信号"); // 记录运行日志
        } // 结束代码块
    } // 结束代码块

    if state.snapshot.read().state == PolicyState::Enforcing.as_str() { // 条件判断
        info!("退出前恢复电视"); // 记录运行日志
        let _ = tv.resume_all().await; // 绑定变量 _
        state.mark_enforcement(false); // 执行语句
    } // 结束代码块
    policy_task.abort(); // 执行语句
    health_task.abort(); // 执行语句
    web_task.abort(); // 执行语句
    state.push_event("info", "shutdown", "系统已停止"); // 执行语句
    Ok(()) // 返回成功结果
} // 结束代码块

fn init_logging( // 定义函数 init_logging
    config: &Config, // 字段/参数 config
    config_path: &Path, // 字段/参数 config_path
) -> Result<tracing_appender::non_blocking::WorkerGuard> { // 执行语句
    let log_dir = if Path::new(&config.logging.dir).is_absolute() { // 绑定变量 log_dir
        PathBuf::from(&config.logging.dir) // 执行语句
    } else { // 否则分支
        config_path // 执行语句
            .parent() // 调用方法 parent
            .unwrap_or_else(|| Path::new(".")) // 调用方法 unwrap_or_else
            .join(&config.logging.dir) // 调用方法 join
    }; // 结束代码块
    std::fs::create_dir_all(&log_dir)?; // 字段/参数 std
    let file_appender = tracing_appender::rolling::daily(&log_dir, "tv-guard.log"); // 绑定变量 file_appender
    let (non_blocking, guard) = tracing_appender::non_blocking(file_appender); // 解构绑定变量
    let level = std::env::var("TV_GUARD_LOG").unwrap_or_else(|_| config.logging.level.clone()); // 绑定变量 level
    let filter = tracing_subscriber::EnvFilter::new(format!("{level},ort=warn")); // 绑定变量 filter
    tracing_subscriber::registry() // 字段/参数 tracing_subscriber
        .with(filter) // 调用方法 with
        .with( // 调用方法 with
            tracing_subscriber::fmt::layer() // 字段/参数 tracing_subscriber
                .with_writer(non_blocking) // 调用方法 with_writer
                .with_ansi(false), // 调用方法 with_ansi
        ) // 结束代码块
        .with(tracing_subscriber::fmt::layer()) // 调用方法 with
        .init(); // 调用方法 init
    Ok(guard) // 返回成功结果
} // 结束代码块

fn start_pipeline( // 定义函数 start_pipeline
    state: Arc<AppState>, // 字段/参数 state
    config_path: PathBuf, // 字段/参数 config_path
    config: Config, // 字段/参数 config
) -> watch::Receiver<Option<Arc<ProcessedFrame>>> { // 执行语句
    let (processed_tx, processed_rx) = watch::channel::<Option<Arc<ProcessedFrame>>>(None); // 解构绑定变量
    let latest = Arc::new(LatestFrame::new()); // 绑定变量 latest

    let camera_state = state.clone(); // 绑定变量 camera_state
    let camera_config = config.camera.clone(); // 绑定变量 camera_config
    let camera_latest = latest.clone(); // 绑定变量 camera_latest
    std::thread::Builder::new() // 字段/参数 std
        .name("camera".to_string()) // 调用方法 name
        .spawn(move || camera_loop(camera_state, camera_config, camera_latest)) // 调用方法 spawn
        .expect("spawn camera thread"); // 提取结果值

    let detector_state = state.clone(); // 绑定变量 detector_state
    let detector_config = config.detection.clone(); // 绑定变量 detector_config
    let model_path = config.model_path(&config_path); // 绑定变量 model_path
    let camera_backend = config.camera.backend.clone(); // 绑定变量 camera_backend
    std::thread::Builder::new() // 字段/参数 std
        .name("detector".to_string()) // 调用方法 name
        .spawn(move || { // 调用方法 spawn
            detector_loop( // 调用 detector_loop
                detector_state, // 传入或列举 detector_state
                detector_config, // 传入或列举 detector_config
                model_path, // 传入或列举 model_path
                camera_backend, // 传入或列举 camera_backend
                latest, // 传入或列举 latest
                processed_tx, // 传入或列举 processed_tx
            ) // 结束代码块
        }) // 结束代码块
        .expect("spawn detector thread"); // 提取结果值

    let preview_state = state.clone(); // 绑定变量 preview_state
    std::thread::Builder::new() // 字段/参数 std
        .name("preview".to_string()) // 调用方法 name
        .spawn(move || preview_loop(preview_state)) // 调用方法 spawn
        .expect("spawn preview thread"); // 提取结果值

    processed_rx // 执行语句
} // 结束代码块

struct LatestFrame { // 定义结构体 LatestFrame
    slot: Mutex<Option<Frame>>, // 字段/参数 slot
    cv: Condvar, // 字段/参数 cv
} // 结束代码块

impl LatestFrame { // 实现方法或特征
    fn new() -> Self { // 定义函数 new
        Self { // 构造或分支 Self
            slot: Mutex::new(None), // 字段/参数 slot
            cv: Condvar::new(), // 字段/参数 cv
        } // 结束代码块
    } // 结束代码块

    fn push(&self, frame: Frame) { // 定义函数 push
        *self.slot.lock() = Some(frame); // 赋值 *self.slot.lock()
        self.cv.notify_one(); // 执行语句
    } // 结束代码块

    fn wait_take(&self) -> Frame { // 定义函数 wait_take
        let mut slot = self.slot.lock(); // 声明可变变量 slot
        while slot.is_none() { // 条件循环
            self.cv.wait(&mut slot); // 执行语句
        } // 结束代码块
        slot.take().expect("frame slot must be filled") // 执行语句
    } // 结束代码块

    fn wait_until_replace(&self, mut current: Frame, deadline: Instant) -> Frame { // 定义函数 wait_until_replace
        let mut slot = self.slot.lock(); // 声明可变变量 slot
        loop { // 持续循环
            if let Some(newer) = slot.take() { // 模式匹配条件分支
                current = newer; // 赋值 current
            } // 结束代码块
            let remaining = deadline.saturating_duration_since(Instant::now()); // 绑定变量 remaining
            if remaining.is_zero() { // 条件判断
                return current; // 返回结果
            } // 结束代码块
            self.cv.wait_for(&mut slot, remaining); // 执行语句
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

fn camera_loop( // 定义函数 camera_loop
    state: Arc<AppState>, // 字段/参数 state
    config: tvg_domain::config::CameraConfig, // 字段/参数 config
    latest: Arc<LatestFrame>, // 字段/参数 latest
) { // 执行语句
    let mut last_ok: Option<bool> = None; // 声明可变变量 last_ok
    let mut retry_delay = Duration::from_secs(2); // 声明可变变量 retry_delay
    loop { // 持续循环
        match create_camera(&config) { // 模式匹配分支
            Ok(mut camera) => { // 返回成功结果
                retry_delay = Duration::from_secs(2); // 赋值 retry_delay
                let description = camera.description(); // 绑定变量 description
                { // 开始代码块
                    let mut snapshot = state.snapshot.write(); // 声明可变变量 snapshot
                    snapshot.camera = description.clone(); // 赋值 snapshot.camera
                    snapshot.camera_ok = true; // 赋值 snapshot.camera_ok
                } // 结束代码块
                if last_ok != Some(true) { // 条件判断
                    state.push_event("info", "camera", format!("摄像头已连接: {description}")); // 执行语句
                    last_ok = Some(true); // 赋值 last_ok
                } // 结束代码块
                loop { // 持续循环
                    match camera.next_frame() { // 模式匹配分支
                        Ok(frame) => latest.push(frame), // 返回成功结果
                        Err(error) => { // 返回错误结果
                            { // 开始代码块
                                let mut snapshot = state.snapshot.write(); // 声明可变变量 snapshot
                                snapshot.camera_ok = false; // 赋值 snapshot.camera_ok
                                snapshot.camera = format!("{description}（重连中）"); // 赋值 snapshot.camera
                            } // 结束代码块
                            if last_ok != Some(false) { // 条件判断
                                state.push_event( // 执行语句
                                    "error", // 执行语句
                                    "camera", // 执行语句
                                    format!("摄像头掉线: {error:#}"), // 格式化字符串
                                ); // 执行语句
                                last_ok = Some(false); // 赋值 last_ok
                            } // 结束代码块
                            break; // 跳出循环
                        } // 结束代码块
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
            Err(error) => { // 返回错误结果
                { // 开始代码块
                    let mut snapshot = state.snapshot.write(); // 声明可变变量 snapshot
                    snapshot.camera_ok = false; // 赋值 snapshot.camera_ok
                    snapshot.camera = "重连中".to_string(); // 赋值 snapshot.camera
                } // 结束代码块
                if last_ok != Some(false) { // 条件判断
                    state.push_event("error", "camera", format!("摄像头打开失败: {error:#}")); // 执行语句
                    last_ok = Some(false); // 赋值 last_ok
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        std::thread::sleep(retry_delay); // 字段/参数 std
        retry_delay = (retry_delay * 2).min(Duration::from_secs(30)); // 赋值 retry_delay
    } // 结束代码块
} // 结束代码块

fn detector_loop( // 定义函数 detector_loop
    state: Arc<AppState>, // 字段/参数 state
    config: tvg_domain::config::DetectionConfig, // 字段/参数 config
    model_path: PathBuf, // 字段/参数 model_path
    camera_backend: CameraBackend, // 字段/参数 camera_backend
    latest: Arc<LatestFrame>, // 字段/参数 latest
    processed_tx: watch::Sender<Option<Arc<ProcessedFrame>>>, // 字段/参数 processed_tx
) { // 执行语句
    let mut force_cpu = false; // 声明可变变量 force_cpu
    let mut detector: Option<Box<dyn PersonDetector>> = // 声明可变变量 detector
        match create_detector(&config, &model_path, &camera_backend, force_cpu) { // 模式匹配分支
            Ok(detector) => { // 返回成功结果
                let description = detector.description(); // 绑定变量 description
                { // 开始代码块
                    let mut snapshot = state.snapshot.write(); // 声明可变变量 snapshot
                    snapshot.detector = description.clone(); // 赋值 snapshot.detector
                    snapshot.detector_ok = true; // 赋值 snapshot.detector_ok
                } // 结束代码块
                state.push_event("info", "detector", format!("检测器已加载: {description}")); // 执行语句
                Some(detector) // 构造有值选项
            } // 结束代码块
            Err(error) => { // 返回错误结果
                state.snapshot.write().detector_ok = false; // 赋值 state.snapshot.write(...
                state.push_event("error", "detector", format!("检测器加载失败: {error:#}")); // 执行语句
                None // 空选项值
            } // 结束代码块
        }; // 结束代码块
    let mut tracker = Tracker::default(); // 声明可变变量 tracker
    let mut fps = 0.0_f32; // 声明可变变量 fps
    let mut inference_ms = 0.0_f32; // 声明可变变量 inference_ms
    let mut last_processed_at: Option<Instant> = None; // 声明可变变量 last_processed_at
    let mut last_start: Option<Instant> = None; // 声明可变变量 last_start
    let mut detector_failures = 0u32; // 声明可变变量 detector_failures
    let interval = Duration::from_millis(config.interval_ms.max(1)); // 绑定变量 interval
    let mut cached_config = state.config(); // 声明可变变量 cached_config
    let mut homography = build_homography(&cached_config); // 声明可变变量 homography

    loop { // 持续循环
        let mut frame = latest.wait_take(); // 声明可变变量 frame
        if let Some(last) = last_start { // 模式匹配条件分支
            frame = latest.wait_until_replace(frame, last + interval); // 赋值 frame
        } // 结束代码块
        let now = Instant::now(); // 绑定变量 now
        last_start = Some(now); // 赋值 last_start
        if let Some(last) = last_processed_at { // 模式匹配条件分支
            let instant_fps = 1.0 / now.duration_since(last).as_secs_f32().max(0.001); // 绑定变量 instant_fps
            fps = if fps <= 0.0 { // 赋值 fps
                instant_fps // 执行语句
            } else { // 否则分支
                fps * 0.85 + instant_fps * 0.15 // 执行语句
            }; // 结束代码块
        } // 结束代码块
        last_processed_at = Some(now); // 赋值 last_processed_at
        let detect_start = Instant::now(); // 绑定变量 detect_start
        let mut rebuild_detector = false; // 声明可变变量 rebuild_detector
        let detections = if let Some(detector) = detector.as_mut() { // 绑定变量 detections
            match detector.detect(&frame) { // 模式匹配分支
                Ok(detections) => { // 返回成功结果
                    detector_failures = 0; // 赋值 detector_failures
                    detections // 执行语句
                } // 结束代码块
                Err(error) => { // 返回错误结果
                    detector_failures += 1; // 执行语句
                    if detector_failures <= 3 || detector_failures % 20 == 0 { // 条件判断
                        state.push_event("error", "detector", format!("推理失败: {error:#}")); // 执行语句
                    } // 结束代码块
                    state.snapshot.write().detector_ok = false; // 赋值 state.snapshot.write(...
                    if detector_failures % 5 == 0 { // 条件判断
                        rebuild_detector = true; // 赋值 rebuild_detector
                    } // 结束代码块
                    Vec::new() // 执行语句
                } // 结束代码块
            } // 结束代码块
        } else { // 否则分支
            Vec::new() // 执行语句
        }; // 结束代码块
        if rebuild_detector { // 条件判断
            if detector_failures >= 5 { // 条件判断
                force_cpu = true; // 赋值 force_cpu
            } // 结束代码块
            state.push_event("warn", "detector", "推理连续失败，尝试重建 ONNX 会话"); // 执行语句
            match create_detector(&config, &model_path, &camera_backend, force_cpu) { // 模式匹配分支
                Ok(fresh) => { // 返回成功结果
                    let description = fresh.description(); // 绑定变量 description
                    { // 开始代码块
                        let mut snapshot = state.snapshot.write(); // 声明可变变量 snapshot
                        snapshot.detector = description.clone(); // 赋值 snapshot.detector
                        snapshot.detector_ok = true; // 赋值 snapshot.detector_ok
                    } // 结束代码块
                    detector = Some(fresh); // 赋值 detector
                    detector_failures = 0; // 赋值 detector_failures
                    state.push_event("info", "detector", format!("检测器已重建: {description}")); // 执行语句
                } // 结束代码块
                Err(error) => { // 返回错误结果
                    state.snapshot.write().detector_ok = false; // 赋值 state.snapshot.write(...
                    state.push_event("error", "detector", format!("检测器重建失败: {error:#}")); // 执行语句
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        let detect_ms = detect_start.elapsed().as_secs_f32() * 1000.0; // 绑定变量 detect_ms
        inference_ms = if inference_ms <= 0.0 { // 赋值 inference_ms
            detect_ms // 执行语句
        } else { // 否则分支
            inference_ms * 0.8 + detect_ms * 0.2 // 执行语句
        }; // 结束代码块

        let boxes: Vec<(tvg_domain::geometry::BBox, f32)> = // 绑定变量 boxes
            detections.iter().map(|d| (d.bbox, d.score)).collect(); // 执行语句
        let tracked = tracker.update(&boxes, now); // 绑定变量 tracked
        let current_config = state.config(); // 绑定变量 current_config
        if !Arc::ptr_eq(&current_config, &cached_config) { // 条件判断
            cached_config = current_config; // 赋值 cached_config
            homography = build_homography(&cached_config); // 赋值 homography
        } // 结束代码块
        let (track_views, targets_in_zone) = evaluate_tracks( // 解构绑定变量
            &tracked, // 执行语句
            &cached_config, // 执行语句
            frame.width, // 执行语句
            frame.height, // 执行语句
            homography.as_ref(), // 执行语句
        ); // 执行语句
        let active = { // 绑定变量 active
            let snapshot = state.snapshot.read(); // 绑定变量 snapshot
            snapshot.state == "enforcing" || snapshot.state == "warning" // 执行语句
        }; // 结束代码块
        { // 开始代码块
            let mut snapshot = state.snapshot.write(); // 声明可变变量 snapshot
            snapshot.fps = fps; // 赋值 snapshot.fps
            snapshot.inference_ms = inference_ms; // 赋值 snapshot.inference_ms
            snapshot.camera_ok = true; // 赋值 snapshot.camera_ok
            if detector.is_some() && detector_failures == 0 { // 条件判断
                snapshot.detector_ok = true; // 赋值 snapshot.detector_ok
            } // 结束代码块
            snapshot.people = track_views.len(); // 赋值 snapshot.people
            snapshot.targets_in_zone = targets_in_zone; // 赋值 snapshot.targets_in_zone
            snapshot.tracks = track_views.clone(); // 赋值 snapshot.tracks
        } // 结束代码块
        state.push_preview(Arc::new(PreviewJob { // 执行语句
            frame: frame.clone(), // 字段/参数 frame
            tracks: track_views.clone(), // 字段/参数 tracks
            polygon: cached_config.zone.polygon.clone(), // 字段/参数 polygon
            active, // 传入或列举 active
        })); // 执行语句
        let processed = ProcessedFrame { // 绑定变量 processed
            processed_at: now, // 字段/参数 processed_at
            targets_in_zone, // 传入或列举 targets_in_zone
        }; // 结束代码块
        let _ = processed_tx.send(Some(Arc::new(processed))); // 绑定变量 _
    } // 结束代码块
} // 结束代码块

fn preview_loop(state: Arc<AppState>) { // 定义函数 preview_loop
    let mut last_encode = Instant::now() // 声明可变变量 last_encode
        .checked_sub(PREVIEW_INTERVAL) // 调用方法 checked_sub
        .unwrap_or_else(Instant::now); // 调用方法 unwrap_or_else
    loop { // 持续循环
        let mut job = state.wait_preview_job(); // 声明可变变量 job
        let remaining = PREVIEW_INTERVAL.saturating_sub(last_encode.elapsed()); // 绑定变量 remaining
        if !remaining.is_zero() { // 条件判断
            std::thread::sleep(remaining); // 字段/参数 std
            job = state.latest_preview_job().unwrap_or(job); // 赋值 job
        } // 结束代码块
        if !state.has_preview_clients() { // 条件判断
            continue; // 跳过本轮继续循环
        } // 结束代码块
        let result = render_overlay( // 绑定变量 result
            &job.frame, // 执行语句
            &job.polygon, // 执行语句
            &job.tracks, // 执行语句
            job.active, // 执行语句
            PREVIEW_MAX_WIDTH, // 构造或分支 PREVIEW_MAX_WIDTH
        ) // 结束代码块
        .and_then(|image| encode_jpeg(&image, 78)); // 映射转换值
        match result { // 模式匹配分支
            Ok(jpeg) => { // 返回成功结果
                state.publish_jpeg(jpeg); // 执行语句
                last_encode = Instant::now(); // 赋值 last_encode
            } // 结束代码块
            Err(error) => warn!("预览帧编码失败: {error:#}"), // 返回错误结果
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

fn evaluate_tracks( // 定义函数 evaluate_tracks
    tracked: &[TrackedBox], // 字段/参数 tracked
    config: &Config, // 字段/参数 config
    frame_w: u32, // 字段/参数 frame_w
    frame_h: u32, // 字段/参数 frame_h
    homography: Option<&GroundHomography>, // 字段/参数 homography
) -> (Vec<TrackView>, usize) { // 执行语句
    let mut views = Vec::with_capacity(tracked.len()); // 声明可变变量 views
    let mut targets = 0usize; // 声明可变变量 targets
    for track in tracked { // 遍历循环
        let foot = track.bbox.foot_point(); // 绑定变量 foot
        let foot_in_zone = point_in_polygon( // 绑定变量 foot_in_zone
            foot.0 / frame_w as f32, // 执行语句
            foot.1 / frame_h as f32, // 执行语句
            &config.zone.polygon, // 执行语句
        ); // 执行语句
        let overlap = if config.zone.use_foot_point { // 绑定变量 overlap
            0.0 // 执行语句
        } else { // 否则分支
            zone_overlap_ratio(&track.bbox, &config.zone.polygon, frame_w, frame_h) // 调用 zone_overlap_ratio
        }; // 结束代码块
        let in_zone = if config.zone.use_foot_point { // 绑定变量 in_zone
            foot_in_zone // 执行语句
        } else { // 否则分支
            overlap >= config.zone.overlap_threshold // 执行语句
        }; // 结束代码块
        let (distance_m, estimated_height_cm) = if let Some(h) = homography { // 解构绑定变量
            let (_, gy) = h.map(foot.0 / frame_w as f32, foot.1 / frame_h as f32); // 解构绑定变量
            let distance = gy.max(0.0); // 绑定变量 distance
            let height = estimate_height_cm( // 绑定变量 height
                track.bbox.height(), // 执行语句
                distance, // 传入或列举 distance
                frame_h as f32, // 执行语句
                config.calibration.vertical_fov_deg, // 执行语句
            ); // 执行语句
            (Some(distance), Some(height)) // 执行语句
        } else { // 否则分支
            (None, None) // 执行语句
        }; // 结束代码块
        let mature = track.hits >= 2; // 绑定变量 mature
        let qualifies = in_zone // 绑定变量 qualifies
            && mature // 执行语句
            && match config.policy.target_mode { // 执行语句
                TargetMode::AnyPerson => true, // 匹配分支处理
                TargetMode::ChildHeight => match estimated_height_cm { // 匹配分支处理
                    Some(height) => height <= config.policy.child_max_height_cm, // 构造有值选项
                    None => track.bbox.height() / frame_h as f32 <= 0.55, // 匹配分支处理
                }, // 结束代码块
                TargetMode::ChildRatio => match (distance_m, homography.is_some()) { // 匹配分支处理
                    (Some(distance), true) => { // 匹配分支处理
                        let normalized = track.bbox.height() * distance // 绑定变量 normalized
                            / config.calibration.adult_reference_distance_m.max(0.1); // 执行语句
                        normalized // 执行语句
                            <= config.calibration.adult_reference_height_px.max(1.0) // 执行语句
                                * config.policy.child_height_ratio // 执行语句
                    } // 结束代码块
                    _ => track.bbox.height() / frame_h as f32 <= 0.55, // 匹配分支处理
                }, // 结束代码块
            }; // 结束代码块
        if qualifies { // 条件判断
            targets += 1; // 执行语句
        } // 结束代码块
        views.push(track_view(track, in_zone, estimated_height_cm, distance_m)); // 执行语句
    } // 结束代码块
    (views, targets) // 执行语句
} // 结束代码块

fn build_homography(config: &Config) -> Option<GroundHomography> { // 定义函数 build_homography
    if !config.calibration.enabled || config.calibration.floor_quad.len() != 4 { // 条件判断
        return None; // 返回结果
    } // 结束代码块
    let image = [ // 绑定变量 image
        config.calibration.floor_quad[0], // 执行语句
        config.calibration.floor_quad[1], // 执行语句
        config.calibration.floor_quad[2], // 执行语句
        config.calibration.floor_quad[3], // 执行语句
    ]; // 执行语句
    let ground = [ // 绑定变量 ground
        [0.0, 0.0], // 执行语句
        [config.calibration.width_m, 0.0], // 执行语句
        [config.calibration.width_m, config.calibration.depth_m], // 执行语句
        [0.0, config.calibration.depth_m], // 执行语句
    ]; // 执行语句
    GroundHomography::from_points(&image, &ground) // 执行语句
} // 结束代码块

async fn policy_loop( // 定义异步函数 policy_loop
    state: Arc<AppState>, // 字段/参数 state
    processed_rx: watch::Receiver<Option<Arc<ProcessedFrame>>>, // 字段/参数 processed_rx
) { // 执行语句
    let config = state.config(); // 绑定变量 config
    let timing = PolicyTiming { // 绑定变量 timing
        trigger: Duration::from_millis(config.policy.trigger_ms), // 字段/参数 trigger
        grace: Duration::from_millis(config.policy.grace_ms), // 字段/参数 grace
        repeat_warn: Duration::from_millis(config.policy.repeat_warn_ms), // 字段/参数 repeat_warn
        clear: Duration::from_millis(config.policy.clear_ms), // 字段/参数 clear
        cooldown: Duration::from_millis(config.policy.cooldown_ms), // 字段/参数 cooldown
    }; // 结束代码块
    let mut policy = PolicyEngine::new(state.is_armed(), timing); // 声明可变变量 policy
    let mut ticker = tokio::time::interval(Duration::from_millis(100)); // 声明可变变量 ticker
    let mut policy_armed = state.is_armed(); // 声明可变变量 policy_armed
    let mut parent_active = false; // 声明可变变量 parent_active
    let mut last_state = policy.state(); // 声明可变变量 last_state
    let mut last_tv_retry: Option<Instant> = None; // 声明可变变量 last_tv_retry
    loop { // 持续循环
        ticker.tick().await; // 执行语句
        let now = Instant::now(); // 绑定变量 now
        let current = processed_rx.borrow().clone(); // 绑定变量 current
        let present = current // 绑定变量 present
            .as_ref() // 调用方法 as_ref
            .map(|frame| { // 映射转换值
                now.duration_since(frame.processed_at) < Duration::from_secs(2) // 执行语句
                    && frame.targets_in_zone > 0 // 执行语句
            }) // 结束代码块
            .unwrap_or(false); // 调用方法 unwrap_or

        if state.is_armed() != policy_armed { // 条件判断
            policy_armed = state.is_armed(); // 赋值 policy_armed
            let actions = policy.set_armed(policy_armed, now); // 绑定变量 actions
            run_actions(&state, actions).await; // 调用 run_actions
            state.push_event( // 执行语句
                "info", // 执行语句
                "policy", // 执行语句
                if policy_armed { // 条件判断
                    "已布防" // 执行语句
                } else { // 否则分支
                    "已撤防" // 执行语句
                }, // 结束代码块
            ); // 执行语句
        } // 结束代码块

        let parent_until = *state.parent_until.read(); // 绑定变量 parent_until
        match parent_until { // 模式匹配分支
            Some(until) if now < until => { // 构造有值选项
                if !parent_active { // 条件判断
                    let actions = policy.set_parent_mode(until, now); // 绑定变量 actions
                    run_actions(&state, actions).await; // 调用 run_actions
                    parent_active = true; // 赋值 parent_active
                    state.push_event("info", "policy", "已进入家长模式"); // 执行语句
                } // 结束代码块
            } // 结束代码块
            Some(_) => { // 构造有值选项
                state.clear_parent_mode(); // 执行语句
                policy.clear_parent_mode(now); // 执行语句
                parent_active = false; // 赋值 parent_active
                state.push_event("info", "policy", "家长模式已结束"); // 执行语句
            } // 结束代码块
            None => { // 匹配分支处理
                if parent_active { // 条件判断
                    policy.clear_parent_mode(now); // 执行语句
                    parent_active = false; // 赋值 parent_active
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块

        let actions = policy.update(present, now); // 绑定变量 actions
        if !actions.is_empty() { // 条件判断
            run_actions(&state, actions).await; // 调用 run_actions
            last_tv_retry = Some(now); // 赋值 last_tv_retry
        } else if policy.state() == PolicyState::Enforcing // 否则若满足条件
            && !state.is_enforcement_ok() // 执行语句
            && !state.tv.is_empty() // 执行语句
            && last_tv_retry // 执行语句
                .map(|at| now.duration_since(at) >= Duration::from_secs(10)) // 映射转换值
                .unwrap_or(true) // 调用方法 unwrap_or
        { // 开始代码块
            state.push_event("warn", "tv", "电视控制未确认，正在重试"); // 执行语句
            run_actions(&state, vec![PolicyAction::PauseTv, PolicyAction::BlockTv]).await; // 调用 run_actions
            last_tv_retry = Some(now); // 赋值 last_tv_retry
        } // 结束代码块
        if policy.state() != last_state { // 条件判断
            state.set_state(policy.state().as_str()); // 执行语句
            state.push_event( // 执行语句
                "info", // 执行语句
                "policy", // 执行语句
                format!( // 格式化字符串
                    "状态切换: {} -> {}", // 执行语句
                    last_state.as_str(), // 执行语句
                    policy.state().as_str() // 执行语句
                ), // 结束代码块
            ); // 执行语句
            last_state = policy.state(); // 赋值 last_state
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

async fn run_actions(state: &Arc<AppState>, actions: Vec<PolicyAction>) { // 定义异步函数 run_actions
    let mut pause_ok: Option<bool> = None; // 声明可变变量 pause_ok
    let mut block_ok: Option<bool> = None; // 声明可变变量 block_ok
    for action in actions { // 遍历循环
        match action { // 模式匹配分支
            PolicyAction::PlayWarning => { // 匹配分支处理
                state.voice.speak_random(); // 执行语句
                state.push_event("info", "voice", "播放语音提醒"); // 执行语句
            } // 结束代码块
            PolicyAction::PauseTv => { // 匹配分支处理
                let results = state.tv.pause_all().await; // 绑定变量 results
                if results.is_empty() { // 条件判断
                    state.push_event("warn", "tv", "未配置电视控制适配器，仅播放语音"); // 执行语句
                    pause_ok = Some(false); // 赋值 pause_ok
                } else if results.iter().any(|r| r.is_ok()) { // 否则若满足条件
                    pause_ok = Some(true); // 赋值 pause_ok
                    state.push_event("warn", "tv", "儿童仍在近区，已暂停电视"); // 执行语句
                } else { // 否则分支
                    pause_ok = Some(false); // 赋值 pause_ok
                    state.push_event("error", "tv", "暂停电视失败"); // 执行语句
                } // 结束代码块
            } // 结束代码块
            PolicyAction::BlockTv => { // 匹配分支处理
                let results = state.tv.block_all().await; // 绑定变量 results
                if results.iter().any(|r| r.is_ok()) { // 条件判断
                    block_ok = Some(true); // 赋值 block_ok
                    state.push_event("warn", "tv", "已遮挡电视画面"); // 执行语句
                } else { // 否则分支
                    block_ok = Some(false); // 赋值 block_ok
                    state.push_event("error", "tv", "遮挡电视失败"); // 执行语句
                } // 结束代码块
            } // 结束代码块
            PolicyAction::ResumeTv => { // 匹配分支处理
                let results = state.tv.resume_all().await; // 绑定变量 results
                state.mark_enforcement(false); // 执行语句
                if results.is_empty() || results.iter().any(|r| r.is_ok()) { // 条件判断
                    state.push_event("info", "tv", "儿童已离开，恢复电视播放"); // 执行语句
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    if let (Some(pause), Some(block)) = (pause_ok, block_ok) { // 模式匹配条件分支
        state.mark_enforcement(pause && block); // 执行语句
    } // 结束代码块
} // 结束代码块

pub fn spawn_health_task(state: Arc<AppState>) -> tokio::task::JoinHandle<()> { // 定义公开函数 spawn_health_task
    tokio::spawn(async move { // 字段/参数 tokio
        let mut interval = tokio::time::interval(Duration::from_secs(30)); // 声明可变变量 interval
        loop { // 持续循环
            interval.tick().await; // 执行语句
            state.tv.refresh_health().await; // 执行语句
        } // 结束代码块
    }) // 结束代码块
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    fn test_frame(seq: u64) -> Frame { // 定义函数 test_frame
        Frame { // 构造或分支 Frame
            width: 16, // 字段/参数 width
            height: 16, // 字段/参数 height
            rgb: Arc::new(vec![0u8; 16 * 16 * 3]), // 字段/参数 rgb
            seq, // 传入或列举 seq
            captured_at: Instant::now(), // 字段/参数 captured_at
        } // 结束代码块
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn latest_frame_keeps_only_newest() { // 定义函数 latest_frame_keeps_only_newest
        let latest = LatestFrame::new(); // 绑定变量 latest
        latest.push(test_frame(1)); // 执行语句
        latest.push(test_frame(2)); // 执行语句
        assert_eq!(latest.wait_take().seq, 2); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn wait_until_replace_prefers_newer_frame() { // 定义函数 wait_until_replace_prefers_newer_frame
        let latest = Arc::new(LatestFrame::new()); // 绑定变量 latest
        latest.push(test_frame(1)); // 执行语句
        let first = latest.wait_take(); // 绑定变量 first
        let deadline = Instant::now() + Duration::from_millis(100); // 绑定变量 deadline
        let writer = latest.clone(); // 绑定变量 writer
        let handle = std::thread::spawn(move || { // 绑定变量 handle
            std::thread::sleep(Duration::from_millis(20)); // 字段/参数 std
            writer.push(test_frame(2)); // 执行语句
        }); // 结束代码块
        let selected = latest.wait_until_replace(first, deadline); // 绑定变量 selected
        handle.join().unwrap(); // 执行语句
        assert_eq!(selected.seq, 2); // 断言校验结果
    } // 结束代码块
} // 结束代码块
