//! 执行器与系统集成适配器：电视网络/ADB 控制、语音提醒、画面叠加渲染、Windows 服务与单实例锁。

pub mod audio;
pub mod overlay;
pub mod service;
pub mod single_instance;
pub mod tv;
