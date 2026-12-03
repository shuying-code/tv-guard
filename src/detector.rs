use crate::camera::{Frame, MockDetectorScanner};
use crate::config::{CameraBackend, DetectionConfig};
use crate::geometry::{BBox, iou};
use anyhow::{Context, Result};
use image::{Rgb, RgbImage, imageops::FilterType};
use ort::session::{Session, builder::GraphOptimizationLevel};
use ort::value::Tensor;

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
) -> Result<Box<dyn PersonDetector>> {
    if matches!(camera_backend, CameraBackend::Mock) {
        return Ok(Box::new(MockDetector));
    }
    Ok(Box::new(YoloV8Detector::new(config, model_path)?))
}

pub struct YoloV8Detector {
    session: Session,
    config: DetectionConfig,
    input_size: usize,
}

impl YoloV8Detector {
    pub fn new(config: &DetectionConfig, model_path: &std::path::Path) -> Result<Self> {
        if !model_path.exists() {
            anyhow::bail!(
                "模型文件不存在: {}（可运行 scripts/download-model.ps1 下载）",
                model_path.display()
            );
        }
        let environment = ort::init()
            .with_name("tv-guard")
            .build()
            .context("初始化 ONNX Runtime 失败")?;
        let session = Session::builder(&environment)?
            .with_optimization_level(GraphOptimizationLevel::Level3)
            .map_err(|error| anyhow::anyhow!("设置 ONNX 优化级别失败: {error}"))?
            .with_intra_threads(config.intra_threads.max(1))
            .map_err(|error| anyhow::anyhow!("设置 ONNX 线程数失败: {error}"))?
            .commit_from_file(model_path)
            .with_context(|| format!("加载 ONNX 模型失败: {}", model_path.display()))?;
        Ok(Self {
            session,
            config: config.clone(),
            input_size: config.input_size as usize,
        })
    }
}

impl PersonDetector for YoloV8Detector {
    fn description(&self) -> String {
        format!("YOLOv8n ONNX {}x{}", self.input_size, self.input_size)
    }

    fn detect(&mut self, frame: &Frame) -> Result<Vec<Detection>> {
        let (input, letterbox) = preprocess(frame, self.input_size)?;
        let tensor = Tensor::from_array(([1usize, 3, self.input_size, self.input_size], input))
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

impl PersonDetector for MockDetector {
    fn description(&self) -> String {
        "Mock 检测器（颜色块模拟人体）".to_string()
    }

    fn detect(&mut self, frame: &Frame) -> Result<Vec<Detection>> {
        Ok(MockDetectorScanner::scan(frame)
            .into_iter()
            .map(|(bbox, score)| Detection { bbox, score })
            .collect())
    }
}

pub fn preprocess(frame: &Frame, input_size: usize) -> Result<(Vec<f32>, Letterbox)> {
    let src = image::RgbImage::from_raw(frame.width, frame.height, frame.rgb.as_ref().clone())
        .context("帧数据尺寸不匹配")?;
    let (sw, sh) = (frame.width as f32, frame.height as f32);
    let scale = (input_size as f32 / sw).min(input_size as f32 / sh);
    let new_w = (sw * scale).round().max(1.0) as u32;
    let new_h = (sh * scale).round().max(1.0) as u32;
    let resized = image::imageops::resize(&src, new_w, new_h, FilterType::Triangle);
    let pad_x = (input_size as u32 - new_w) / 2;
    let pad_y = (input_size as u32 - new_h) / 2;
    let mut canvas =
        RgbImage::from_pixel(input_size as u32, input_size as u32, Rgb([114, 114, 114]));
    image::imageops::replace(&mut canvas, &resized, pad_x as i64, pad_y as i64);

    let mut input = vec![0.0_f32; 3 * input_size * input_size];
    let plane = input_size * input_size;
    for (x, y, pixel) in canvas.enumerate_pixels() {
        let idx = y as usize * input_size + x as usize;
        input[idx] = pixel[0] as f32 / 255.0;
        input[plane + idx] = pixel[1] as f32 / 255.0;
        input[2 * plane + idx] = pixel[2] as f32 / 255.0;
    }
    Ok((
        input,
        Letterbox {
            scale,
            pad_x: pad_x as f32,
            pad_y: pad_y as f32,
        },
    ))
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
    const NUM_CLASSES: usize = 80;
    const NUM_PREDS: usize = 8400;
    let mut detections = Vec::new();
    for i in 0..NUM_PREDS {
        let mut best_score = 0.0_f32;
        let mut best_class = 0usize;
        for class in 0..NUM_CLASSES {
            let score = data[(4 + class) * NUM_PREDS + i];
            if score > best_score {
                best_score = score;
                best_class = class;
            }
        }
        if best_class != 0 || best_score < confidence {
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
        if bbox.area() / (orig_w as f32 * orig_h as f32) < min_area_ratio {
            continue;
        }
        detections.push(Detection {
            bbox,
            score: best_score,
        });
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
    fn yolo_model_loads_and_runs() {
        let path = std::path::Path::new("models/yolov8n.onnx");
        if !path.exists() {
            return;
        }
        let config = crate::config::DetectionConfig {
            intra_threads: 2,
            ..crate::config::DetectionConfig::default()
        };
        let mut detector = YoloV8Detector::new(&config, path).unwrap();
        let frame = Frame {
            width: 640,
            height: 480,
            rgb: std::sync::Arc::new(vec![30u8; 640 * 480 * 3]),
            seq: 1,
            captured_at: std::time::Instant::now(),
        };
        let detections = detector.detect(&frame).unwrap();
        assert!(detections.is_empty());
    }
}
