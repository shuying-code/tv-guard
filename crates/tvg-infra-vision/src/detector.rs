use tvg_domain::geometry::{BBox, iou}; // 引入模块 tvg_domain::geometry::
use tvg_domain::frame::Frame; // 引入模块 tvg_domain::frame::Frame
use tvg_domain::config::{CameraBackend, DetectionConfig}; // 引入模块 tvg_domain::config::
use anyhow::{Context, Result}; // 引入模块 anyhow::
use ort::session::Session; // 引入模块 ort::session::Session
use ort::session::builder::GraphOptimizationLevel; // 引入模块 ort::session::builder::GraphOptimizat...
use ort::value::TensorRef; // 引入模块 ort::value::TensorRef
use std::sync::OnceLock; // 引入模块 std::sync::OnceLock
use std::time::{Duration, Instant}; // 引入模块 std::time::
use tracing::{info, warn}; // 引入模块 tracing::

const PAD_VALUE: f32 = 114.0 / 255.0; // 定义常量 PAD_VALUE
const INV_255: f32 = 1.0 / 255.0; // 定义常量 INV_255

#[derive(Debug, Clone)] // 派生常用特征实现
pub struct Detection { // 定义结构体 Detection
    pub bbox: BBox, // 字段/参数 bbox
    pub score: f32, // 字段/参数 score
} // 结束代码块

#[derive(Debug, Clone)] // 派生常用特征实现
pub struct Letterbox { // 定义结构体 Letterbox
    pub scale: f32, // 字段/参数 scale
    pub pad_x: f32, // 字段/参数 pad_x
    pub pad_y: f32, // 字段/参数 pad_y
} // 结束代码块

pub trait PersonDetector { // 定义特征 PersonDetector
    fn description(&self) -> String; // 定义函数 description
    fn detect(&mut self, frame: &Frame) -> Result<Vec<Detection>>; // 定义函数 detect
} // 结束代码块

pub fn create_detector( // 定义公开函数 create_detector
    config: &DetectionConfig, // 字段/参数 config
    model_path: &std::path::Path, // 字段/参数 model_path
    camera_backend: &CameraBackend, // 字段/参数 camera_backend
    force_cpu: bool, // 字段/参数 force_cpu
) -> Result<Box<dyn PersonDetector>> { // 执行语句
    if matches!(camera_backend, CameraBackend::Mock) { // 条件判断
        return Ok(Box::new(MockDetector)); // 返回结果
    } // 结束代码块
    let mut actual = config.clone(); // 声明可变变量 actual
    if force_cpu { // 条件判断
        actual.execution_provider = "cpu".to_string(); // 赋值 actual.execution_prov...
    } // 结束代码块
    Ok(Box::new(YoloV8Detector::new(&actual, model_path)?)) // 返回成功结果
} // 结束代码块

fn ort_environment() -> Result<&'static ort::environment::Environment> { // 定义函数 ort_environment
    static ENV: OnceLock<Result<ort::environment::Environment, String>> = OnceLock::new(); // 定义静态变量 ENV
    match ENV.get_or_init(|| { // 模式匹配分支
        ort::init() // 字段/参数 ort
            .with_name("tv-guard") // 调用方法 with_name
            .build() // 调用方法 build
            .map_err(|error| format!("初始化 ONNX Runtime 失败: {error}")) // 错误处理与转换
    }) { // 执行语句
        Ok(environment) => Ok(environment), // 返回成功结果
        Err(message) => anyhow::bail!("{message}"), // 返回错误结果
    } // 结束代码块
} // 结束代码块

#[derive(Clone, Copy)] // 派生常用特征实现
#[cfg_attr(not(test), allow(dead_code))] // 条件属性配置
enum DmlDevice { // 定义枚举 DmlDevice
    AutoDefault, // 构造或分支 AutoDefault
    AutoHighPerformance, // 构造或分支 AutoHighPerformance
    DeviceId(i32), // 调用 DeviceId
} // 结束代码块

#[derive(Clone, Copy)] // 派生常用特征实现
enum Provider { // 定义枚举 Provider
    Cpu, // 构造或分支 Cpu
    DirectMl(DmlDevice), // 调用 DirectMl
} // 结束代码块

fn build_session( // 定义函数 build_session
    config: &DetectionConfig, // 字段/参数 config
    model_path: &std::path::Path, // 字段/参数 model_path
    provider: Provider, // 字段/参数 provider
) -> Result<Session> { // 执行语句
    let environment = ort_environment()?; // 绑定变量 environment
    #[cfg_attr(windows, allow(unused_mut))] // 条件属性配置
    let mut builder = Session::builder(environment)? // 声明可变变量 builder
        .with_optimization_level(GraphOptimizationLevel::Level3) // 调用方法 with_optimization_level
        .map_err(|error| anyhow::anyhow!("设置 ONNX 优化级别失败: {error}"))? // 错误处理与转换
        .with_intra_threads(config.intra_threads.max(1)) // 调用方法 with_intra_threads
        .map_err(|error| anyhow::anyhow!("设置 ONNX 线程数失败: {error}"))? // 错误处理与转换
        .with_inter_threads(1) // 调用方法 with_inter_threads
        .map_err(|error| anyhow::anyhow!("设置 ONNX 线程数失败: {error}"))? // 错误处理与转换
        .with_intra_op_spinning(false) // 调用方法 with_intra_op_spinning
        .map_err(|error| anyhow::anyhow!("关闭 ONNX 线程自旋失败: {error}"))? // 错误处理与转换
        .with_inter_op_spinning(false) // 调用方法 with_inter_op_spinning
        .map_err(|error| anyhow::anyhow!("关闭 ONNX 线程自旋失败: {error}"))?; // 错误处理与转换

    #[cfg(windows)] // 条件编译属性
    let mut builder = if let Provider::DirectMl(device) = provider { // 声明可变变量 builder
        let directml = match device { // 绑定变量 directml
            DmlDevice::AutoDefault => ort::ep::DirectML::default(), // 匹配分支处理
            DmlDevice::AutoHighPerformance => ort::ep::DirectML::default() // 匹配分支处理
                .with_performance_preference( // 调用方法 with_performance_preference
                    ort::ep::directml::PerformancePreference::HighPerformance, // 字段/参数 ort
                ), // 结束代码块
            DmlDevice::DeviceId(device_id) => { // 匹配分支处理
                ort::ep::DirectML::default().with_device_id(device_id) // 字段/参数 ort
            } // 结束代码块
        }; // 结束代码块
        builder // 执行语句
            .with_execution_providers([directml.build().error_on_failure()]) // 调用方法 with_execution_providers
            .map_err(|error| anyhow::anyhow!("DirectML 初始化失败: {error}"))? // 错误处理与转换
    } else { // 否则分支
        builder // 执行语句
    }; // 结束代码块

    #[cfg(not(windows))] // 条件编译属性
    let _ = provider; // 绑定变量 _

    builder // 执行语句
        .commit_from_file(model_path) // 调用方法 commit_from_file
        .with_context(|| format!("加载 ONNX 模型失败: {}", model_path.display())) // 错误处理与转换
} // 结束代码块

pub struct YoloV8Detector { // 定义结构体 YoloV8Detector
    session: Session, // 字段/参数 session
    config: DetectionConfig, // 字段/参数 config
    input_size: usize, // 字段/参数 input_size
    input: Vec<f32>, // 字段/参数 input
    plan: Option<PreprocessPlan>, // 字段/参数 plan
    provider_name: &'static str, // 字段/参数 provider_name
} // 结束代码块

impl YoloV8Detector { // 实现方法或特征
    fn from_session( // 定义函数 from_session
        session: Session, // 字段/参数 session
        config: &DetectionConfig, // 字段/参数 config
        provider_name: &'static str, // 字段/参数 provider_name
    ) -> Self { // 执行语句
        Self { // 构造或分支 Self
            session, // 传入或列举 session
            config: config.clone(), // 字段/参数 config
            input_size: config.input_size as usize, // 字段/参数 input_size
            input: Vec::new(), // 字段/参数 input
            plan: None, // 字段/参数 plan
            provider_name, // 传入或列举 provider_name
        } // 结束代码块
    } // 结束代码块

    pub fn new(config: &DetectionConfig, model_path: &std::path::Path) -> Result<Self> { // 定义公开函数 new
        if !model_path.exists() { // 条件判断
            anyhow::bail!( // 立即返回错误
                "模型文件不存在: {}（可运行 scripts/download-model.ps1 下载）", // 执行语句
                model_path.display() // 执行语句
            ); // 执行语句
        } // 结束代码块

        match config.execution_provider.as_str() { // 模式匹配分支
            "cpu" => Ok(Self::from_session( // 匹配分支处理
                build_session(config, model_path, Provider::Cpu)?, // 调用 build_session
                config, // 传入或列举 config
                "CPU", // 执行语句
            )), // 执行语句
            "directml" => { // 匹配分支处理
                #[cfg(windows)] // 条件编译属性
                { // 开始代码块
                    match build_session( // 模式匹配分支
                        config, // 传入或列举 config
                        model_path, // 传入或列举 model_path
                        Provider::DirectMl(DmlDevice::AutoHighPerformance), // 执行语句
                    ) { // 执行语句
                        Ok(session) => { // 返回成功结果
                            info!("检测器使用 DirectML GPU 推理"); // 记录运行日志
                            Ok(Self::from_session(session, config, "DirectML")) // 返回成功结果
                        } // 结束代码块
                        Err(error) => { // 返回错误结果
                            warn!("DirectML 不可用，回退 CPU 推理: {error:#}"); // 记录运行日志
                            Ok(Self::from_session( // 返回成功结果
                                build_session(config, model_path, Provider::Cpu)?, // 调用 build_session
                                config, // 传入或列举 config
                                "CPU", // 执行语句
                            )) // 执行语句
                        } // 结束代码块
                    } // 结束代码块
                } // 结束代码块
                #[cfg(not(windows))] // 条件编译属性
                { // 开始代码块
                    warn!("DirectML 仅支持 Windows，使用 CPU 推理"); // 记录运行日志
                    Ok(Self::from_session( // 返回成功结果
                        build_session(config, model_path, Provider::Cpu)?, // 调用 build_session
                        config, // 传入或列举 config
                        "CPU", // 执行语句
                    )) // 执行语句
                } // 结束代码块
            } // 结束代码块
            _ => { // 匹配分支处理
                #[cfg(windows)] // 条件编译属性
                { // 开始代码块
                    choose_auto_detector(config, model_path) // 调用 choose_auto_detector
                } // 结束代码块
                #[cfg(not(windows))] // 条件编译属性
                { // 开始代码块
                    Ok(Self::from_session( // 返回成功结果
                        build_session(config, model_path, Provider::Cpu)?, // 调用 build_session
                        config, // 传入或列举 config
                        "CPU", // 执行语句
                    )) // 执行语句
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

fn benchmark_detector( // 定义函数 benchmark_detector
    detector: &mut YoloV8Detector, // 字段/参数 detector
    samples: usize, // 字段/参数 samples
    spacing: Duration, // 字段/参数 spacing
) -> Result<f64> { // 执行语句
    let frame = Frame { // 绑定变量 frame
        width: 640, // 字段/参数 width
        height: 480, // 字段/参数 height
        rgb: std::sync::Arc::new(vec![114u8; 640 * 480 * 3]), // 字段/参数 rgb
        seq: 0, // 字段/参数 seq
        captured_at: Instant::now(), // 字段/参数 captured_at
    }; // 结束代码块
    for _ in 0..3 { // 遍历循环
        detector.detect(&frame)?; // 错误向上传播
    } // 结束代码块
    let mut total_ms = 0.0; // 声明可变变量 total_ms
    for _ in 0..samples { // 遍历循环
        if !spacing.is_zero() { // 条件判断
            std::thread::sleep(spacing); // 字段/参数 std
        } // 结束代码块
        let start = Instant::now(); // 绑定变量 start
        detector.detect(&frame)?; // 错误向上传播
        total_ms += start.elapsed().as_secs_f64() * 1000.0; // 执行语句
    } // 结束代码块
    Ok(total_ms / samples.max(1) as f64) // 返回成功结果
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn choose_auto_detector( // 定义函数 choose_auto_detector
    config: &DetectionConfig, // 字段/参数 config
    model_path: &std::path::Path, // 字段/参数 model_path
) -> Result<YoloV8Detector> { // 执行语句
    let dml_session = match build_session( // 绑定变量 dml_session
        config, // 传入或列举 config
        model_path, // 传入或列举 model_path
        Provider::DirectMl(DmlDevice::AutoHighPerformance), // 执行语句
    ) { // 执行语句
        Ok(session) => session, // 返回成功结果
        Err(error) => { // 返回错误结果
            warn!("DirectML 不可用，使用 CPU 推理: {error:#}"); // 记录运行日志
            return Ok(YoloV8Detector::from_session( // 返回结果
                build_session(config, model_path, Provider::Cpu)?, // 调用 build_session
                config, // 传入或列举 config
                "CPU", // 执行语句
            )); // 执行语句
        } // 结束代码块
    }; // 结束代码块
    let mut dml = YoloV8Detector::from_session(dml_session, config, "DirectML"); // 声明可变变量 dml
    let spacing = Duration::from_millis(config.interval_ms.clamp(1, 100)); // 绑定变量 spacing
    match benchmark_detector(&mut dml, 3, spacing) { // 模式匹配分支
        Ok(dml_ms) => { // 返回成功结果
            let budget_ms = config.interval_ms.max(1) as f64 * 0.6; // 绑定变量 budget_ms
            if dml_ms <= budget_ms { // 条件判断
                info!( // 记录运行日志
                    "DirectML 实测 {dml_ms:.1} ms（{} ms 间隔），自动选择 GPU 推理", // 执行语句
                    spacing.as_millis() // 执行语句
                ); // 执行语句
                Ok(dml) // 返回成功结果
            } else { // 否则分支
                let mut cpu = YoloV8Detector::from_session( // 声明可变变量 cpu
                    build_session(config, model_path, Provider::Cpu)?, // 调用 build_session
                    config, // 传入或列举 config
                    "CPU", // 执行语句
                ); // 执行语句
                let cpu_ms = benchmark_detector(&mut cpu, 3, spacing)?; // 绑定变量 cpu_ms
                info!("检测器基准: CPU {cpu_ms:.1} ms，DirectML {dml_ms:.1} ms"); // 记录运行日志
                if dml_ms <= cpu_ms { // 条件判断
                    info!("自动选择 DirectML GPU 推理"); // 记录运行日志
                    Ok(dml) // 返回成功结果
                } else { // 否则分支
                    info!("自动选择 CPU 推理（DirectML 更慢）"); // 记录运行日志
                    Ok(cpu) // 返回成功结果
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        Err(error) => { // 返回错误结果
            warn!("DirectML 基准失败，使用 CPU 推理: {error:#}"); // 记录运行日志
            Ok(YoloV8Detector::from_session( // 返回成功结果
                build_session(config, model_path, Provider::Cpu)?, // 调用 build_session
                config, // 传入或列举 config
                "CPU", // 执行语句
            )) // 执行语句
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

impl PersonDetector for YoloV8Detector { // 实现方法或特征
    fn description(&self) -> String { // 定义函数 description
        format!( // 格式化字符串
            "YOLOv8n ONNX {}x{} ({})", // 执行语句
            self.input_size, self.input_size, self.provider_name // 执行语句
        ) // 结束代码块
    } // 结束代码块

    fn detect(&mut self, frame: &Frame) -> Result<Vec<Detection>> { // 定义函数 detect
        let input_size = self.input_size; // 绑定变量 input_size
        let needs_plan = self // 绑定变量 needs_plan
            .plan // 调用方法 plan
            .as_ref() // 调用方法 as_ref
            .map(|plan| plan.src_w != frame.width || plan.src_h != frame.height) // 映射转换值
            .unwrap_or(true); // 调用方法 unwrap_or
        if needs_plan { // 条件判断
            self.plan = Some(PreprocessPlan::new( // 赋值 self.plan
                frame.width.max(1), // 执行语句
                frame.height.max(1), // 执行语句
                input_size, // 传入或列举 input_size
            )); // 执行语句
        } // 结束代码块

        let letterbox = preprocess_into( // 绑定变量 letterbox
            frame, // 传入或列举 frame
            input_size, // 传入或列举 input_size
            &mut self.input, // 执行语句
            self.plan.as_ref().expect("preprocess plan must exist"), // 执行语句
        ); // 执行语句
        let tensor = // 绑定变量 tensor
            TensorRef::from_array_view(([1usize, 3, input_size, input_size], &self.input[..])) // 执行语句
                .context("创建输入张量失败")?; // 错误处理与转换
        let outputs = self // 绑定变量 outputs
            .session // 调用方法 session
            .run(ort::inputs![tensor]) // 调用方法 run
            .context("ONNX 推理失败")?; // 错误处理与转换
        let (shape, data) = outputs[0] // 解构绑定变量
            .try_extract_tensor::<f32>() // 调用方法 try_extract_tensor
            .context("读取模型输出失败")?; // 错误处理与转换
        if shape.len() != 3 || shape[1] != 84 || shape[2] != 8400 { // 条件判断
            anyhow::bail!("不支持的模型输出形状: {:?}", &*shape); // 立即返回错误
        } // 结束代码块
        Ok(postprocess( // 返回成功结果
            data, // 传入或列举 data
            frame.width, // 执行语句
            frame.height, // 执行语句
            &letterbox, // 执行语句
            self.config.confidence, // 执行语句
            self.config.nms_iou, // 执行语句
            self.config.min_box_area_ratio, // 执行语句
        )) // 执行语句
    } // 结束代码块
} // 结束代码块

pub struct MockDetector; // 定义结构体 MockDetector

impl MockDetector { // 实现方法或特征
    fn scan(frame: &Frame) -> Vec<(BBox, f32)> { // 定义函数 scan
        let mut min_x = u32::MAX; // 声明可变变量 min_x
        let mut min_y = u32::MAX; // 声明可变变量 min_y
        let mut max_x = 0u32; // 声明可变变量 max_x
        let mut max_y = 0u32; // 声明可变变量 max_y
        let mut found = false; // 声明可变变量 found
        let width = frame.width; // 绑定变量 width
        for (index, pixel) in frame.rgb.chunks_exact(3).enumerate() { // 遍历循环
            if pixel[0] > 220 && pixel[1] > 80 && pixel[1] < 220 && pixel[2] < 80 { // 条件判断
                let x = index as u32 % width; // 绑定变量 x
                let y = index as u32 / width; // 绑定变量 y
                found = true; // 赋值 found
                min_x = min_x.min(x); // 赋值 min_x
                min_y = min_y.min(y); // 赋值 min_y
                max_x = max_x.max(x); // 赋值 max_x
                max_y = max_y.max(y); // 赋值 max_y
            } // 结束代码块
        } // 结束代码块
        if found && max_x > min_x && max_y > min_y { // 条件判断
            vec![( // 执行语句
                BBox::new(min_x as f32, min_y as f32, max_x as f32, max_y as f32), // 执行语句
                0.99, // 执行语句
            )] // 执行语句
        } else { // 否则分支
            Vec::new() // 执行语句
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

impl PersonDetector for MockDetector { // 实现方法或特征
    fn description(&self) -> String { // 定义函数 description
        "Mock 检测器（颜色块模拟人体）".to_string() // 执行语句
    } // 结束代码块

    fn detect(&mut self, frame: &Frame) -> Result<Vec<Detection>> { // 定义函数 detect
        Ok(Self::scan(frame) // 返回成功结果
            .into_iter() // 调用方法 into_iter
            .map(|(bbox, score)| Detection { bbox, score }) // 映射转换值
            .collect()) // 收集为集合
    } // 结束代码块
} // 结束代码块

struct AxisMap { // 定义结构体 AxisMap
    low: Vec<u32>, // 字段/参数 low
    high: Vec<u32>, // 字段/参数 high
    weight: Vec<f32>, // 字段/参数 weight
} // 结束代码块

impl AxisMap { // 实现方法或特征
    fn new(src: u32, dst: u32, scale: f32) -> Self { // 定义函数 new
        let src_max = src.saturating_sub(1); // 绑定变量 src_max
        let mut low = Vec::with_capacity(dst as usize); // 声明可变变量 low
        let mut high = Vec::with_capacity(dst as usize); // 声明可变变量 high
        let mut weight = Vec::with_capacity(dst as usize); // 声明可变变量 weight
        for d in 0..dst { // 遍历循环
            let source = ((d as f32 + 0.5) / scale - 0.5).clamp(0.0, src_max as f32); // 绑定变量 source
            let index = source.floor() as u32; // 绑定变量 index
            low.push(index); // 执行语句
            high.push((index + 1).min(src_max)); // 执行语句
            weight.push(source - index as f32); // 执行语句
        } // 结束代码块
        Self { low, high, weight } // 构造或分支 Self
    } // 结束代码块
} // 结束代码块

struct PreprocessPlan { // 定义结构体 PreprocessPlan
    src_w: u32, // 字段/参数 src_w
    src_h: u32, // 字段/参数 src_h
    new_w: u32, // 字段/参数 new_w
    new_h: u32, // 字段/参数 new_h
    pad_x: usize, // 字段/参数 pad_x
    pad_y: usize, // 字段/参数 pad_y
    scale: f32, // 字段/参数 scale
    x: AxisMap, // 字段/参数 x
    y: AxisMap, // 字段/参数 y
} // 结束代码块

impl PreprocessPlan { // 实现方法或特征
    fn new(src_w: u32, src_h: u32, input_size: usize) -> Self { // 定义函数 new
        let size = input_size as f32; // 绑定变量 size
        let scale = (size / src_w as f32).min(size / src_h as f32); // 绑定变量 scale
        let new_w = (src_w as f32 * scale).round().max(1.0) as u32; // 绑定变量 new_w
        let new_h = (src_h as f32 * scale).round().max(1.0) as u32; // 绑定变量 new_h
        let pad_x = (input_size as u32 - new_w) / 2; // 绑定变量 pad_x
        let pad_y = (input_size as u32 - new_h) / 2; // 绑定变量 pad_y
        Self { // 构造或分支 Self
            src_w, // 传入或列举 src_w
            src_h, // 传入或列举 src_h
            new_w, // 传入或列举 new_w
            new_h, // 传入或列举 new_h
            pad_x: pad_x as usize, // 字段/参数 pad_x
            pad_y: pad_y as usize, // 字段/参数 pad_y
            scale, // 传入或列举 scale
            x: AxisMap::new(src_w, new_w, scale), // 字段/参数 x
            y: AxisMap::new(src_h, new_h, scale), // 字段/参数 y
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

fn preprocess_into( // 定义函数 preprocess_into
    frame: &Frame, // 字段/参数 frame
    input_size: usize, // 字段/参数 input_size
    input: &mut Vec<f32>, // 字段/参数 input
    plan: &PreprocessPlan, // 字段/参数 plan
) -> Letterbox { // 执行语句
    let plane = input_size * input_size; // 绑定变量 plane
    let total = plane * 3; // 绑定变量 total
    if input.len() != total { // 条件判断
        input.resize(total, PAD_VALUE); // 执行语句
    } else { // 否则分支
        input.fill(PAD_VALUE); // 执行语句
    } // 结束代码块

    let rgb = frame.rgb.as_ref(); // 绑定变量 rgb
    let src_w = plan.src_w as usize; // 绑定变量 src_w
    let new_w = plan.new_w as usize; // 绑定变量 new_w
    let new_h = plan.new_h as usize; // 绑定变量 new_h
    let identity = plan.new_w == plan.src_w && plan.new_h == plan.src_h; // 绑定变量 identity

    if identity { // 条件判断
        for y in 0..new_h { // 遍历循环
            let src = y * src_w * 3; // 绑定变量 src
            let dst = (plan.pad_y + y) * input_size + plan.pad_x; // 绑定变量 dst
            for x in 0..new_w { // 遍历循环
                let pixel = src + x * 3; // 绑定变量 pixel
                let index = dst + x; // 绑定变量 index
                input[index] = rgb[pixel] as f32 * INV_255; // 赋值 input[index]
                input[plane + index] = rgb[pixel + 1] as f32 * INV_255; // 赋值 input[plane + index]
                input[2 * plane + index] = rgb[pixel + 2] as f32 * INV_255; // 赋值 input[2 * plane + index]
            } // 结束代码块
        } // 结束代码块
    } else { // 否则分支
        for y in 0..new_h { // 遍历循环
            let y0 = plan.y.low[y] as usize; // 绑定变量 y0
            let y1 = plan.y.high[y] as usize; // 绑定变量 y1
            let wy = plan.y.weight[y]; // 绑定变量 wy
            let row0 = y0 * src_w * 3; // 绑定变量 row0
            let row1 = y1 * src_w * 3; // 绑定变量 row1
            let dst = (plan.pad_y + y) * input_size + plan.pad_x; // 绑定变量 dst
            for x in 0..new_w { // 遍历循环
                let x0 = plan.x.low[x] as usize; // 绑定变量 x0
                let x1 = plan.x.high[x] as usize; // 绑定变量 x1
                let wx = plan.x.weight[x]; // 绑定变量 wx
                let p00 = row0 + x0 * 3; // 绑定变量 p00
                let p01 = row0 + x1 * 3; // 绑定变量 p01
                let p10 = row1 + x0 * 3; // 绑定变量 p10
                let p11 = row1 + x1 * 3; // 绑定变量 p11
                let index = dst + x; // 绑定变量 index

                let top_r = rgb[p00] as f32 + (rgb[p01] as f32 - rgb[p00] as f32) * wx; // 绑定变量 top_r
                let bottom_r = rgb[p10] as f32 + (rgb[p11] as f32 - rgb[p10] as f32) * wx; // 绑定变量 bottom_r
                input[index] = (top_r + (bottom_r - top_r) * wy) * INV_255; // 赋值 input[index]

                let top_g = rgb[p00 + 1] as f32 + (rgb[p01 + 1] as f32 - rgb[p00 + 1] as f32) * wx; // 绑定变量 top_g
                let bottom_g = // 绑定变量 bottom_g
                    rgb[p10 + 1] as f32 + (rgb[p11 + 1] as f32 - rgb[p10 + 1] as f32) * wx; // 执行语句
                input[plane + index] = (top_g + (bottom_g - top_g) * wy) * INV_255; // 赋值 input[plane + index]

                let top_b = rgb[p00 + 2] as f32 + (rgb[p01 + 2] as f32 - rgb[p00 + 2] as f32) * wx; // 绑定变量 top_b
                let bottom_b = // 绑定变量 bottom_b
                    rgb[p10 + 2] as f32 + (rgb[p11 + 2] as f32 - rgb[p10 + 2] as f32) * wx; // 执行语句
                input[2 * plane + index] = (top_b + (bottom_b - top_b) * wy) * INV_255; // 赋值 input[2 * plane + index]
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    Letterbox { // 构造或分支 Letterbox
        scale: plan.scale, // 字段/参数 scale
        pad_x: plan.pad_x as f32, // 字段/参数 pad_x
        pad_y: plan.pad_y as f32, // 字段/参数 pad_y
    } // 结束代码块
} // 结束代码块

fn postprocess( // 定义函数 postprocess
    data: &[f32], // 字段/参数 data
    orig_w: u32, // 字段/参数 orig_w
    orig_h: u32, // 字段/参数 orig_h
    letterbox: &Letterbox, // 字段/参数 letterbox
    confidence: f32, // 字段/参数 confidence
    nms_iou: f32, // 字段/参数 nms_iou
    min_area_ratio: f32, // 字段/参数 min_area_ratio
) -> Vec<Detection> { // 执行语句
    const NUM_PREDS: usize = 8400; // 定义常量 NUM_PREDS
    const PERSON_CLASS_OFFSET: usize = 4 * NUM_PREDS; // 定义常量 PERSON_CLASS_OFFSET
    let frame_area = orig_w as f32 * orig_h as f32; // 绑定变量 frame_area
    let mut detections = Vec::new(); // 声明可变变量 detections
    for i in 0..NUM_PREDS { // 遍历循环
        let score = data[PERSON_CLASS_OFFSET + i]; // 绑定变量 score
        if score < confidence { // 条件判断
            continue; // 跳过本轮继续循环
        } // 结束代码块
        let cx = data[i]; // 绑定变量 cx
        let cy = data[NUM_PREDS + i]; // 绑定变量 cy
        let w = data[2 * NUM_PREDS + i]; // 绑定变量 w
        let h = data[3 * NUM_PREDS + i]; // 绑定变量 h
        let x1 = ((cx - w * 0.5) - letterbox.pad_x) / letterbox.scale; // 绑定变量 x1
        let y1 = ((cy - h * 0.5) - letterbox.pad_y) / letterbox.scale; // 绑定变量 y1
        let x2 = ((cx + w * 0.5) - letterbox.pad_x) / letterbox.scale; // 绑定变量 x2
        let y2 = ((cy + h * 0.5) - letterbox.pad_y) / letterbox.scale; // 绑定变量 y2
        let bbox = BBox::new(x1, y1, x2, y2).clip(orig_w, orig_h); // 绑定变量 bbox
        if bbox.area() / frame_area < min_area_ratio { // 条件判断
            continue; // 跳过本轮继续循环
        } // 结束代码块
        detections.push(Detection { bbox, score }); // 执行语句
    } // 结束代码块
    nms(detections, nms_iou) // 调用 nms
} // 结束代码块

pub fn nms(mut detections: Vec<Detection>, threshold: f32) -> Vec<Detection> { // 定义公开函数 nms
    detections.sort_by(|a, b| { // 执行语句
        b.score // 执行语句
            .partial_cmp(&a.score) // 调用方法 partial_cmp
            .unwrap_or(std::cmp::Ordering::Equal) // 调用方法 unwrap_or
    }); // 结束代码块
    let mut kept: Vec<Detection> = Vec::new(); // 声明可变变量 kept
    for detection in detections { // 遍历循环
        if kept // 条件判断
            .iter() // 调用方法 iter
            .all(|existing| iou(&existing.bbox, &detection.bbox) <= threshold) // 调用方法 all
        { // 开始代码块
            kept.push(detection); // 执行语句
        } // 结束代码块
    } // 结束代码块
    kept // 执行语句
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    fn test_frame(width: u32, height: u32) -> Frame { // 定义函数 test_frame
        Frame { // 构造或分支 Frame
            width, // 传入或列举 width
            height, // 传入或列举 height
            rgb: std::sync::Arc::new(vec![30u8; width as usize * height as usize * 3]), // 字段/参数 rgb
            seq: 1, // 字段/参数 seq
            captured_at: std::time::Instant::now(), // 字段/参数 captured_at
        } // 结束代码块
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn nms_suppresses_overlap() { // 定义函数 nms_suppresses_overlap
        let detections = vec![ // 绑定变量 detections
            Detection { // 构造或分支 Detection
                bbox: BBox::new(0.0, 0.0, 10.0, 10.0), // 字段/参数 bbox
                score: 0.9, // 字段/参数 score
            }, // 结束代码块
            Detection { // 构造或分支 Detection
                bbox: BBox::new(1.0, 1.0, 11.0, 11.0), // 字段/参数 bbox
                score: 0.8, // 字段/参数 score
            }, // 结束代码块
            Detection { // 构造或分支 Detection
                bbox: BBox::new(30.0, 30.0, 40.0, 40.0), // 字段/参数 bbox
                score: 0.7, // 字段/参数 score
            }, // 结束代码块
        ]; // 执行语句
        let kept = nms(detections, 0.45); // 绑定变量 kept
        assert_eq!(kept.len(), 2); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn decodes_single_yolo_detection() { // 定义函数 decodes_single_yolo_detection
        let mut data = vec![0.0_f32; 84 * 8400]; // 声明可变变量 data
        let i = 0usize; // 绑定变量 i
        data[i] = 320.0; // 赋值 data[i]
        data[8400 + i] = 320.0; // 赋值 data[8400 + i]
        data[2 * 8400 + i] = 100.0; // 赋值 data[2 * 8400 + i]
        data[3 * 8400 + i] = 200.0; // 赋值 data[3 * 8400 + i]
        data[4 * 8400 + i] = 0.95; // 赋值 data[4 * 8400 + i]
        let detections = postprocess( // 绑定变量 detections
            &data, // 执行语句
            640, // 执行语句
            640, // 执行语句
            &Letterbox { // 执行语句
                scale: 1.0, // 字段/参数 scale
                pad_x: 0.0, // 字段/参数 pad_x
                pad_y: 0.0, // 字段/参数 pad_y
            }, // 结束代码块
            0.35, // 执行语句
            0.45, // 执行语句
            0.0, // 执行语句
        ); // 执行语句
        assert_eq!(detections.len(), 1); // 断言校验结果
        assert!((detections[0].bbox.x1 - 270.0).abs() < 1e-3); // 断言校验结果
        assert!((detections[0].bbox.y2 - 420.0).abs() < 1e-3); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn reads_person_score_without_scanning_all_classes() { // 定义函数 reads_person_score_without_scanning_all_classes
        let mut data = vec![0.0_f32; 84 * 8400]; // 声明可变变量 data
        let i = 2usize; // 绑定变量 i
        data[i] = 320.0; // 赋值 data[i]
        data[8400 + i] = 320.0; // 赋值 data[8400 + i]
        data[2 * 8400 + i] = 100.0; // 赋值 data[2 * 8400 + i]
        data[3 * 8400 + i] = 200.0; // 赋值 data[3 * 8400 + i]
        data[4 * 8400 + i] = 0.60; // 赋值 data[4 * 8400 + i]
        data[5 * 8400 + i] = 0.90; // 赋值 data[5 * 8400 + i]
        let detections = postprocess( // 绑定变量 detections
            &data, // 执行语句
            640, // 执行语句
            640, // 执行语句
            &Letterbox { // 执行语句
                scale: 1.0, // 字段/参数 scale
                pad_x: 0.0, // 字段/参数 pad_x
                pad_y: 0.0, // 字段/参数 pad_y
            }, // 结束代码块
            0.35, // 执行语句
            0.45, // 执行语句
            0.0, // 执行语句
        ); // 执行语句
        assert_eq!(detections.len(), 1); // 断言校验结果
        assert!((detections[0].score - 0.60).abs() < 1e-5); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn preprocess_letterboxes_without_copying_frame() { // 定义函数 preprocess_letterboxes_without_copying_frame
        let frame = test_frame(640, 480); // 绑定变量 frame
        let plan = PreprocessPlan::new(640, 480, 640); // 绑定变量 plan
        let mut input = Vec::new(); // 声明可变变量 input
        let letterbox = preprocess_into(&frame, 640, &mut input, &plan); // 绑定变量 letterbox
        assert_eq!(letterbox.scale, 1.0); // 断言校验结果
        assert_eq!(letterbox.pad_y, 80.0); // 断言校验结果
        assert_eq!(input.len(), 3 * 640 * 640); // 断言校验结果
        assert!((input[0] - PAD_VALUE).abs() < 1e-6); // 断言校验结果
        assert!((input[80 * 640] - 30.0 / 255.0).abs() < 1e-6); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn yolo_model_loads_and_runs() { // 定义函数 yolo_model_loads_and_runs
        let path = std::path::Path::new("models/yolov8n.onnx"); // 绑定变量 path
        if !path.exists() { // 条件判断
            return; // 返回结果
        } // 结束代码块
        let config = tvg_domain::config::DetectionConfig { // 绑定变量 config
            intra_threads: 2, // 字段/参数 intra_threads
            execution_provider: "cpu".to_string(), // 字段/参数 execution_provider
            ..tvg_domain::config::DetectionConfig::default() // 链式调用
        }; // 结束代码块
        let mut detector = YoloV8Detector::new(&config, path).unwrap(); // 声明可变变量 detector
        let frame = test_frame(640, 480); // 绑定变量 frame
        let detections = detector.detect(&frame).unwrap(); // 绑定变量 detections
        assert!(detections.is_empty()); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    #[ignore = "manual performance benchmark"] // 默认忽略此测试
    fn benchmark_yolo_providers() { // 定义函数 benchmark_yolo_providers
        let path = std::path::Path::new("models/yolov8n.onnx"); // 绑定变量 path
        if !path.exists() { // 条件判断
            return; // 返回结果
        } // 结束代码块
        let frame = std::env::var("TV_GUARD_BENCH_IMAGE") // 绑定变量 frame
            .ok() // 调用方法 ok
            .and_then(|path| image::open(path).ok()) // 映射转换值
            .map(|image| { // 映射转换值
                let rgb = image.to_rgb8(); // 绑定变量 rgb
                Frame { // 构造或分支 Frame
                    width: rgb.width(), // 字段/参数 width
                    height: rgb.height(), // 字段/参数 height
                    rgb: std::sync::Arc::new(rgb.into_raw()), // 字段/参数 rgb
                    seq: 0, // 字段/参数 seq
                    captured_at: std::time::Instant::now(), // 字段/参数 captured_at
                } // 结束代码块
            }) // 结束代码块
            .unwrap_or_else(|| test_frame(640, 480)); // 调用方法 unwrap_or_else
        println!("benchmark frame: {}x{}", frame.width, frame.height); // 输出控制台信息
        let config = tvg_domain::config::DetectionConfig { // 绑定变量 config
            intra_threads: 4, // 字段/参数 intra_threads
            execution_provider: "auto".to_string(), // 字段/参数 execution_provider
            ..tvg_domain::config::DetectionConfig::default() // 链式调用
        }; // 结束代码块
        let variants = [ // 绑定变量 variants
            ("CPU", Provider::Cpu), // 执行语句
            ( // 开始代码块
                "DirectML default", // 执行语句
                Provider::DirectMl(DmlDevice::AutoDefault), // 执行语句
            ), // 结束代码块
            ( // 开始代码块
                "DirectML high-performance", // 执行语句
                Provider::DirectMl(DmlDevice::AutoHighPerformance), // 执行语句
            ), // 结束代码块
            ( // 开始代码块
                "DirectML device 0", // 执行语句
                Provider::DirectMl(DmlDevice::DeviceId(0)), // 执行语句
            ), // 结束代码块
            ( // 开始代码块
                "DirectML device 1", // 执行语句
                Provider::DirectMl(DmlDevice::DeviceId(1)), // 执行语句
            ), // 结束代码块
            ( // 开始代码块
                "DirectML device 2", // 执行语句
                Provider::DirectMl(DmlDevice::DeviceId(2)), // 执行语句
            ), // 结束代码块
            ( // 开始代码块
                "DirectML device 3", // 执行语句
                Provider::DirectMl(DmlDevice::DeviceId(3)), // 执行语句
            ), // 结束代码块
        ]; // 执行语句
        for (label, provider) in variants { // 遍历循环
            let mut detector = match build_session(&config, path, provider) { // 声明可变变量 detector
                Ok(session) => YoloV8Detector { // 返回成功结果
                    session, // 传入或列举 session
                    config: config.clone(), // 字段/参数 config
                    input_size: config.input_size as usize, // 字段/参数 input_size
                    input: Vec::new(), // 字段/参数 input
                    plan: None, // 字段/参数 plan
                    provider_name: "bench", // 字段/参数 provider_name
                }, // 结束代码块
                Err(error) => { // 返回错误结果
                    println!("{label}: unavailable ({error:#})"); // 输出控制台信息
                    continue; // 跳过本轮继续循环
                } // 结束代码块
            }; // 结束代码块
            for _ in 0..3 { // 遍历循环
                detector.detect(&frame).unwrap(); // 执行语句
            } // 结束代码块
            let start = std::time::Instant::now(); // 绑定变量 start
            let iterations = 20; // 绑定变量 iterations
            for _ in 0..iterations { // 遍历循环
                detector.detect(&frame).unwrap(); // 执行语句
            } // 结束代码块
            let average = start.elapsed().as_secs_f64() * 1000.0 / iterations as f64; // 绑定变量 average
            let spaced_iterations = 5; // 绑定变量 spaced_iterations
            let mut spaced_total = 0.0; // 声明可变变量 spaced_total
            for _ in 0..spaced_iterations { // 遍历循环
                std::thread::sleep(std::time::Duration::from_millis(100)); // 字段/参数 std
                let iteration_start = std::time::Instant::now(); // 绑定变量 iteration_start
                detector.detect(&frame).unwrap(); // 执行语句
                spaced_total += iteration_start.elapsed().as_secs_f64() * 1000.0; // 执行语句
            } // 结束代码块
            let spaced_average = spaced_total / spaced_iterations as f64; // 绑定变量 spaced_average
            println!("{label}: dense {average:.2} ms/frame, spaced {spaced_average:.2} ms/frame"); // 输出控制台信息
        } // 结束代码块
    } // 结束代码块
} // 结束代码块
