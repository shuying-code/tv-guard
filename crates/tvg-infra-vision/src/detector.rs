use tvg_domain::geometry::{BBox, iou};
use tvg_domain::frame::Frame;
use tvg_domain::config::{CameraBackend, DetectionConfig};
use anyhow::{Context, Result};
use ort::session::Session;
use ort::session::builder::GraphOptimizationLevel;
use ort::value::TensorRef;
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use tracing::{info, warn};

const PAD_VALUE: f32 = 114.0 / 255.0;
const INV_255: f32 = 1.0 / 255.0;

#[derive(Debug, Clone)]
pub struct Detection {
    pub bbox: BBox,
    pub score: f32,
}

#[derive(Debug, Clone)]
pub struct Letterbox {
    pub scale: f32,
    pub pad_x: f32,
    pub pad_y: f32,
}

pub trait PersonDetector {
    fn description(&self) -> String;
    fn detect(&mut self, frame: &Frame) -> Result<Vec<Detection>>;
}

pub fn create_detector(
    config: &DetectionConfig,
    model_path: &std::path::Path,
    camera_backend: &CameraBackend,
    force_cpu: bool,
) -> Result<Box<dyn PersonDetector>> {
    if matches!(camera_backend, CameraBackend::Mock) {
        return Ok(Box::new(MockDetector));
    }
    let mut actual = config.clone();
    if force_cpu {
        actual.execution_provider = "cpu".to_string();
    }
    Ok(Box::new(YoloV8Detector::new(&actual, model_path)?))
}

fn ort_environment() -> Result<&'static ort::environment::Environment> {
    static ENV: OnceLock<Result<ort::environment::Environment, String>> = OnceLock::new();
    match ENV.get_or_init(|| {
        ort::init()
            .with_name("tv-guard")
            .build()
            .map_err(|error| format!("初始化 ONNX Runtime 失败: {error}"))
    }) {
        Ok(environment) => Ok(environment),
        Err(message) => anyhow::bail!("{message}"),
    }
}

#[derive(Clone, Copy)]
#[cfg_attr(not(test), allow(dead_code))]
enum DmlDevice {
    AutoDefault,
    AutoHighPerformance,
    DeviceId(i32),
}

#[derive(Clone, Copy)]
enum Provider {
    Cpu,
    DirectMl(DmlDevice),
}

fn build_session(
    config: &DetectionConfig,
    model_path: &std::path::Path,
    provider: Provider,
) -> Result<Session> {
    let environment = ort_environment()?;
    #[cfg_attr(windows, allow(unused_mut))]
    let mut builder = Session::builder(environment)?
        .with_optimization_level(GraphOptimizationLevel::Level3)
        .map_err(|error| anyhow::anyhow!("设置 ONNX 优化级别失败: {error}"))?
        .with_intra_threads(config.intra_threads.max(1))
        .map_err(|error| anyhow::anyhow!("设置 ONNX 线程数失败: {error}"))?
        .with_inter_threads(1)
        .map_err(|error| anyhow::anyhow!("设置 ONNX 线程数失败: {error}"))?
        .with_intra_op_spinning(false)
        .map_err(|error| anyhow::anyhow!("关闭 ONNX 线程自旋失败: {error}"))?
        .with_inter_op_spinning(false)
        .map_err(|error| anyhow::anyhow!("关闭 ONNX 线程自旋失败: {error}"))?;

    #[cfg(windows)]
    let mut builder = if let Provider::DirectMl(device) = provider {
        let directml = match device {
            DmlDevice::AutoDefault => ort::ep::DirectML::default(),
            DmlDevice::AutoHighPerformance => ort::ep::DirectML::default()
                .with_performance_preference(
                    ort::ep::directml::PerformancePreference::HighPerformance,
                ),
            DmlDevice::DeviceId(device_id) => {
                ort::ep::DirectML::default().with_device_id(device_id)
            }
        };
        builder
            .with_execution_providers([directml.build().error_on_failure()])
            .map_err(|error| anyhow::anyhow!("DirectML 初始化失败: {error}"))?
    } else {
        builder
    };

    #[cfg(not(windows))]
    let _ = provider;

    builder
        .commit_from_file(model_path)
        .with_context(|| format!("加载 ONNX 模型失败: {}", model_path.display()))
}

pub struct YoloV8Detector {
    session: Session,
    config: DetectionConfig,
    input_size: usize,
    input: Vec<f32>,
    plan: Option<PreprocessPlan>,
    provider_name: &'static str,
}

impl YoloV8Detector {
    fn from_session(
        session: Session,
        config: &DetectionConfig,
        provider_name: &'static str,
    ) -> Self {
        Self {
            session,
            config: config.clone(),
            input_size: config.input_size as usize,
            input: Vec::new(),
            plan: None,
            provider_name,
        }
    }

    pub fn new(config: &DetectionConfig, model_path: &std::path::Path) -> Result<Self> {
        if !model_path.exists() {
            anyhow::bail!(
                "模型文件不存在: {}（可运行 scripts/download-model.ps1 下载）",
                model_path.display()
            );
        }

        match config.execution_provider.as_str() {
            "cpu" => Ok(Self::from_session(
                build_session(config, model_path, Provider::Cpu)?,
                config,
                "CPU",
            )),
            "directml" => {
                #[cfg(windows)]
                {
                    match build_session(
                        config,
                        model_path,
                        Provider::DirectMl(DmlDevice::AutoHighPerformance),
                    ) {
                        Ok(session) => {
                            info!("检测器使用 DirectML GPU 推理");
                            Ok(Self::from_session(session, config, "DirectML"))
                        }
                        Err(error) => {
                            warn!("DirectML 不可用，回退 CPU 推理: {error:#}");
                            Ok(Self::from_session(
                                build_session(config, model_path, Provider::Cpu)?,
                                config,
                                "CPU",
                            ))
                        }
                    }
                }
                #[cfg(not(windows))]
                {
                    warn!("DirectML 仅支持 Windows，使用 CPU 推理");
                    Ok(Self::from_session(
                        build_session(config, model_path, Provider::Cpu)?,
                        config,
                        "CPU",
                    ))
                }
            }
            _ => {
                #[cfg(windows)]
                {
                    choose_auto_detector(config, model_path)
                }
                #[cfg(not(windows))]
                {
                    Ok(Self::from_session(
                        build_session(config, model_path, Provider::Cpu)?,
                        config,
                        "CPU",
                    ))
                }
            }
        }
    }
}

fn benchmark_detector(
    detector: &mut YoloV8Detector,
    samples: usize,
    spacing: Duration,
) -> Result<f64> {
    let frame = Frame {
        width: 640,
        height: 480,
        rgb: std::sync::Arc::new(vec![114u8; 640 * 480 * 3]),
        seq: 0,
        captured_at: Instant::now(),
    };
    for _ in 0..3 {
        detector.detect(&frame)?;
    }
    let mut total_ms = 0.0;
    for _ in 0..samples {
        if !spacing.is_zero() {
            std::thread::sleep(spacing);
        }
        let start = Instant::now();
        detector.detect(&frame)?;
        total_ms += start.elapsed().as_secs_f64() * 1000.0;
    }
    Ok(total_ms / samples.max(1) as f64)
}

#[cfg(windows)]
fn choose_auto_detector(
    config: &DetectionConfig,
    model_path: &std::path::Path,
) -> Result<YoloV8Detector> {
    let dml_session = match build_session(
        config,
        model_path,
        Provider::DirectMl(DmlDevice::AutoHighPerformance),
    ) {
        Ok(session) => session,
        Err(error) => {
            warn!("DirectML 不可用，使用 CPU 推理: {error:#}");
            return Ok(YoloV8Detector::from_session(
                build_session(config, model_path, Provider::Cpu)?,
                config,
                "CPU",
            ));
        }
    };
    let mut dml = YoloV8Detector::from_session(dml_session, config, "DirectML");
    let spacing = Duration::from_millis(config.interval_ms.clamp(1, 100));
    match benchmark_detector(&mut dml, 3, spacing) {
        Ok(dml_ms) => {
            let budget_ms = config.interval_ms.max(1) as f64 * 0.6;
            if dml_ms <= budget_ms {
                info!(
                    "DirectML 实测 {dml_ms:.1} ms（{} ms 间隔），自动选择 GPU 推理",
                    spacing.as_millis()
                );
                Ok(dml)
            } else {
                let mut cpu = YoloV8Detector::from_session(
                    build_session(config, model_path, Provider::Cpu)?,
                    config,
                    "CPU",
                );
                let cpu_ms = benchmark_detector(&mut cpu, 3, spacing)?;
                info!("检测器基准: CPU {cpu_ms:.1} ms，DirectML {dml_ms:.1} ms");
                if dml_ms <= cpu_ms {
                    info!("自动选择 DirectML GPU 推理");
                    Ok(dml)
                } else {
                    info!("自动选择 CPU 推理（DirectML 更慢）");
                    Ok(cpu)
                }
            }
        }
        Err(error) => {
            warn!("DirectML 基准失败，使用 CPU 推理: {error:#}");
            Ok(YoloV8Detector::from_session(
                build_session(config, model_path, Provider::Cpu)?,
                config,
                "CPU",
            ))
        }
    }
}

impl PersonDetector for YoloV8Detector {
    fn description(&self) -> String {
        format!(
            "YOLOv8n ONNX {}x{} ({})",
            self.input_size, self.input_size, self.provider_name
        )
    }

    fn detect(&mut self, frame: &Frame) -> Result<Vec<Detection>> {
        let input_size = self.input_size;
        let needs_plan = self
            .plan
            .as_ref()
            .map(|plan| plan.src_w != frame.width || plan.src_h != frame.height)
            .unwrap_or(true);
        if needs_plan {
            self.plan = Some(PreprocessPlan::new(
                frame.width.max(1),
                frame.height.max(1),
                input_size,
            ));
        }

        let letterbox = preprocess_into(
            frame,
            input_size,
            &mut self.input,
            self.plan.as_ref().expect("preprocess plan must exist"),
        );
        let tensor =
            TensorRef::from_array_view(([1usize, 3, input_size, input_size], &self.input[..]))
                .context("创建输入张量失败")?;
        let outputs = self
            .session
            .run(ort::inputs![tensor])
            .context("ONNX 推理失败")?;
        let (shape, data) = outputs[0]
            .try_extract_tensor::<f32>()
            .context("读取模型输出失败")?;
        if shape.len() != 3 || shape[1] != 84 || shape[2] != 8400 {
            anyhow::bail!("不支持的模型输出形状: {:?}", &*shape);
        }
        Ok(postprocess(
            data,
            frame.width,
            frame.height,
            &letterbox,
            self.config.confidence,
            self.config.nms_iou,
            self.config.min_box_area_ratio,
        ))
    }
}

pub struct MockDetector;

impl MockDetector {
    fn scan(frame: &Frame) -> Vec<(BBox, f32)> {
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
                BBox::new(min_x as f32, min_y as f32, max_x as f32, max_y as f32),
                0.99,
            )]
        } else {
            Vec::new()
        }
    }
}

impl PersonDetector for MockDetector {
    fn description(&self) -> String {
        "Mock 检测器（颜色块模拟人体）".to_string()
    }

    fn detect(&mut self, frame: &Frame) -> Result<Vec<Detection>> {
        Ok(Self::scan(frame)
            .into_iter()
            .map(|(bbox, score)| Detection { bbox, score })
            .collect())
    }
}

struct AxisMap {
    low: Vec<u32>,
    high: Vec<u32>,
    weight: Vec<f32>,
}

impl AxisMap {
    fn new(src: u32, dst: u32, scale: f32) -> Self {
        let src_max = src.saturating_sub(1);
        let mut low = Vec::with_capacity(dst as usize);
        let mut high = Vec::with_capacity(dst as usize);
        let mut weight = Vec::with_capacity(dst as usize);
        for d in 0..dst {
            let source = ((d as f32 + 0.5) / scale - 0.5).clamp(0.0, src_max as f32);
            let index = source.floor() as u32;
            low.push(index);
            high.push((index + 1).min(src_max));
            weight.push(source - index as f32);
        }
        Self { low, high, weight }
    }
}

struct PreprocessPlan {
    src_w: u32,
    src_h: u32,
    new_w: u32,
    new_h: u32,
    pad_x: usize,
    pad_y: usize,
    scale: f32,
    x: AxisMap,
    y: AxisMap,
}

impl PreprocessPlan {
    fn new(src_w: u32, src_h: u32, input_size: usize) -> Self {
        let size = input_size as f32;
        let scale = (size / src_w as f32).min(size / src_h as f32);
        let new_w = (src_w as f32 * scale).round().max(1.0) as u32;
        let new_h = (src_h as f32 * scale).round().max(1.0) as u32;
        let pad_x = (input_size as u32 - new_w) / 2;
        let pad_y = (input_size as u32 - new_h) / 2;
        Self {
            src_w,
            src_h,
            new_w,
            new_h,
            pad_x: pad_x as usize,
            pad_y: pad_y as usize,
            scale,
            x: AxisMap::new(src_w, new_w, scale),
            y: AxisMap::new(src_h, new_h, scale),
        }
    }
}

fn preprocess_into(
    frame: &Frame,
    input_size: usize,
    input: &mut Vec<f32>,
    plan: &PreprocessPlan,
) -> Letterbox {
    let plane = input_size * input_size;
    let total = plane * 3;
    if input.len() != total {
        input.resize(total, PAD_VALUE);
    } else {
        input.fill(PAD_VALUE);
    }

    let rgb = frame.rgb.as_ref();
    let src_w = plan.src_w as usize;
    let new_w = plan.new_w as usize;
    let new_h = plan.new_h as usize;
    let identity = plan.new_w == plan.src_w && plan.new_h == plan.src_h;

    if identity {
        for y in 0..new_h {
            let src = y * src_w * 3;
            let dst = (plan.pad_y + y) * input_size + plan.pad_x;
            for x in 0..new_w {
                let pixel = src + x * 3;
                let index = dst + x;
                input[index] = rgb[pixel] as f32 * INV_255;
                input[plane + index] = rgb[pixel + 1] as f32 * INV_255;
                input[2 * plane + index] = rgb[pixel + 2] as f32 * INV_255;
            }
        }
    } else {
        for y in 0..new_h {
            let y0 = plan.y.low[y] as usize;
            let y1 = plan.y.high[y] as usize;
            let wy = plan.y.weight[y];
            let row0 = y0 * src_w * 3;
            let row1 = y1 * src_w * 3;
            let dst = (plan.pad_y + y) * input_size + plan.pad_x;
            for x in 0..new_w {
                let x0 = plan.x.low[x] as usize;
                let x1 = plan.x.high[x] as usize;
                let wx = plan.x.weight[x];
                let p00 = row0 + x0 * 3;
                let p01 = row0 + x1 * 3;
                let p10 = row1 + x0 * 3;
                let p11 = row1 + x1 * 3;
                let index = dst + x;

                let top_r = rgb[p00] as f32 + (rgb[p01] as f32 - rgb[p00] as f32) * wx;
                let bottom_r = rgb[p10] as f32 + (rgb[p11] as f32 - rgb[p10] as f32) * wx;
                input[index] = (top_r + (bottom_r - top_r) * wy) * INV_255;

                let top_g = rgb[p00 + 1] as f32 + (rgb[p01 + 1] as f32 - rgb[p00 + 1] as f32) * wx;
                let bottom_g =
                    rgb[p10 + 1] as f32 + (rgb[p11 + 1] as f32 - rgb[p10 + 1] as f32) * wx;
                input[plane + index] = (top_g + (bottom_g - top_g) * wy) * INV_255;

                let top_b = rgb[p00 + 2] as f32 + (rgb[p01 + 2] as f32 - rgb[p00 + 2] as f32) * wx;
                let bottom_b =
                    rgb[p10 + 2] as f32 + (rgb[p11 + 2] as f32 - rgb[p10 + 2] as f32) * wx;
                input[2 * plane + index] = (top_b + (bottom_b - top_b) * wy) * INV_255;
            }
        }
    }

    Letterbox {
        scale: plan.scale,
        pad_x: plan.pad_x as f32,
        pad_y: plan.pad_y as f32,
    }
}

fn postprocess(
    data: &[f32],
    orig_w: u32,
    orig_h: u32,
    letterbox: &Letterbox,
    confidence: f32,
    nms_iou: f32,
    min_area_ratio: f32,
) -> Vec<Detection> {
    const NUM_PREDS: usize = 8400;
    const PERSON_CLASS_OFFSET: usize = 4 * NUM_PREDS;
    let frame_area = orig_w as f32 * orig_h as f32;
    let mut detections = Vec::new();
    for i in 0..NUM_PREDS {
        let score = data[PERSON_CLASS_OFFSET + i];
        if score < confidence {
            continue;
        }
        let cx = data[i];
        let cy = data[NUM_PREDS + i];
        let w = data[2 * NUM_PREDS + i];
        let h = data[3 * NUM_PREDS + i];
        let x1 = ((cx - w * 0.5) - letterbox.pad_x) / letterbox.scale;
        let y1 = ((cy - h * 0.5) - letterbox.pad_y) / letterbox.scale;
        let x2 = ((cx + w * 0.5) - letterbox.pad_x) / letterbox.scale;
        let y2 = ((cy + h * 0.5) - letterbox.pad_y) / letterbox.scale;
        let bbox = BBox::new(x1, y1, x2, y2).clip(orig_w, orig_h);
        if bbox.area() / frame_area < min_area_ratio {
            continue;
        }
        detections.push(Detection { bbox, score });
    }
    nms(detections, nms_iou)
}

pub fn nms(mut detections: Vec<Detection>, threshold: f32) -> Vec<Detection> {
    detections.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut kept: Vec<Detection> = Vec::new();
    for detection in detections {
        if kept
            .iter()
            .all(|existing| iou(&existing.bbox, &detection.bbox) <= threshold)
        {
            kept.push(detection);
        }
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_frame(width: u32, height: u32) -> Frame {
        Frame {
            width,
            height,
            rgb: std::sync::Arc::new(vec![30u8; width as usize * height as usize * 3]),
            seq: 1,
            captured_at: std::time::Instant::now(),
        }
    }

    #[test]
    fn nms_suppresses_overlap() {
        let detections = vec![
            Detection {
                bbox: BBox::new(0.0, 0.0, 10.0, 10.0),
                score: 0.9,
            },
            Detection {
                bbox: BBox::new(1.0, 1.0, 11.0, 11.0),
                score: 0.8,
            },
            Detection {
                bbox: BBox::new(30.0, 30.0, 40.0, 40.0),
                score: 0.7,
            },
        ];
        let kept = nms(detections, 0.45);
        assert_eq!(kept.len(), 2);
    }

    #[test]
    fn decodes_single_yolo_detection() {
        let mut data = vec![0.0_f32; 84 * 8400];
        let i = 0usize;
        data[i] = 320.0;
        data[8400 + i] = 320.0;
        data[2 * 8400 + i] = 100.0;
        data[3 * 8400 + i] = 200.0;
        data[4 * 8400 + i] = 0.95;
        let detections = postprocess(
            &data,
            640,
            640,
            &Letterbox {
                scale: 1.0,
                pad_x: 0.0,
                pad_y: 0.0,
            },
            0.35,
            0.45,
            0.0,
        );
        assert_eq!(detections.len(), 1);
        assert!((detections[0].bbox.x1 - 270.0).abs() < 1e-3);
        assert!((detections[0].bbox.y2 - 420.0).abs() < 1e-3);
    }

    #[test]
    fn reads_person_score_without_scanning_all_classes() {
        let mut data = vec![0.0_f32; 84 * 8400];
        let i = 2usize;
        data[i] = 320.0;
        data[8400 + i] = 320.0;
        data[2 * 8400 + i] = 100.0;
        data[3 * 8400 + i] = 200.0;
        data[4 * 8400 + i] = 0.60;
        data[5 * 8400 + i] = 0.90;
        let detections = postprocess(
            &data,
            640,
            640,
            &Letterbox {
                scale: 1.0,
                pad_x: 0.0,
                pad_y: 0.0,
            },
            0.35,
            0.45,
            0.0,
        );
        assert_eq!(detections.len(), 1);
        assert!((detections[0].score - 0.60).abs() < 1e-5);
    }

    #[test]
    fn preprocess_letterboxes_without_copying_frame() {
        let frame = test_frame(640, 480);
        let plan = PreprocessPlan::new(640, 480, 640);
        let mut input = Vec::new();
        let letterbox = preprocess_into(&frame, 640, &mut input, &plan);
        assert_eq!(letterbox.scale, 1.0);
        assert_eq!(letterbox.pad_y, 80.0);
        assert_eq!(input.len(), 3 * 640 * 640);
        assert!((input[0] - PAD_VALUE).abs() < 1e-6);
        assert!((input[80 * 640] - 30.0 / 255.0).abs() < 1e-6);
    }

    #[test]
    fn yolo_model_loads_and_runs() {
        let path = std::path::Path::new("models/yolov8n.onnx");
        if !path.exists() {
            return;
        }
        let config = tvg_domain::config::DetectionConfig {
            intra_threads: 2,
            execution_provider: "cpu".to_string(),
            ..tvg_domain::config::DetectionConfig::default()
        };
        let mut detector = YoloV8Detector::new(&config, path).unwrap();
        let frame = test_frame(640, 480);
        let detections = detector.detect(&frame).unwrap();
        assert!(detections.is_empty());
    }

    #[test]
    #[ignore = "manual performance benchmark"]
    fn benchmark_yolo_providers() {
        let path = std::path::Path::new("models/yolov8n.onnx");
        if !path.exists() {
            return;
        }
        let frame = std::env::var("TV_GUARD_BENCH_IMAGE")
            .ok()
            .and_then(|path| image::open(path).ok())
            .map(|image| {
                let rgb = image.to_rgb8();
                Frame {
                    width: rgb.width(),
                    height: rgb.height(),
                    rgb: std::sync::Arc::new(rgb.into_raw()),
                    seq: 0,
                    captured_at: std::time::Instant::now(),
                }
            })
            .unwrap_or_else(|| test_frame(640, 480));
        println!("benchmark frame: {}x{}", frame.width, frame.height);
        let config = tvg_domain::config::DetectionConfig {
            intra_threads: 4,
            execution_provider: "auto".to_string(),
            ..tvg_domain::config::DetectionConfig::default()
        };
        let variants = [
            ("CPU", Provider::Cpu),
            (
                "DirectML default",
                Provider::DirectMl(DmlDevice::AutoDefault),
            ),
            (
                "DirectML high-performance",
                Provider::DirectMl(DmlDevice::AutoHighPerformance),
            ),
            (
                "DirectML device 0",
                Provider::DirectMl(DmlDevice::DeviceId(0)),
            ),
            (
                "DirectML device 1",
                Provider::DirectMl(DmlDevice::DeviceId(1)),
            ),
            (
                "DirectML device 2",
                Provider::DirectMl(DmlDevice::DeviceId(2)),
            ),
            (
                "DirectML device 3",
                Provider::DirectMl(DmlDevice::DeviceId(3)),
            ),
        ];
        for (label, provider) in variants {
            let mut detector = match build_session(&config, path, provider) {
                Ok(session) => YoloV8Detector {
                    session,
                    config: config.clone(),
                    input_size: config.input_size as usize,
                    input: Vec::new(),
                    plan: None,
                    provider_name: "bench",
                },
                Err(error) => {
                    println!("{label}: unavailable ({error:#})");
                    continue;
                }
            };
            for _ in 0..3 {
                detector.detect(&frame).unwrap();
            }
            let start = std::time::Instant::now();
            let iterations = 20;
            for _ in 0..iterations {
                detector.detect(&frame).unwrap();
            }
            let average = start.elapsed().as_secs_f64() * 1000.0 / iterations as f64;
            let spaced_iterations = 5;
            let mut spaced_total = 0.0;
            for _ in 0..spaced_iterations {
                std::thread::sleep(std::time::Duration::from_millis(100));
                let iteration_start = std::time::Instant::now();
                detector.detect(&frame).unwrap();
                spaced_total += iteration_start.elapsed().as_secs_f64() * 1000.0;
            }
            let spaced_average = spaced_total / spaced_iterations as f64;
            println!("{label}: dense {average:.2} ms/frame, spaced {spaced_average:.2} ms/frame");
        }
    }
}
