//! 基础设施层：配置加载、摄像头采集、ONNX 检测、语音提醒、电视控制、叠加渲染、单实例与 Windows 服务。

pub mod audio;
pub mod camera;
pub mod config;
pub mod detector;
pub mod overlay;
pub mod service;
pub mod single_instance;
pub mod tv;
