//! 执行器与系统集成适配器：电视网络/ADB 控制、语音提醒、画面叠加渲染、Windows 服务与单实例锁。

pub mod audio; // 声明子模块 audio
pub mod overlay; // 声明子模块 overlay
pub mod service; // 声明子模块 service
pub mod single_instance; // 声明子模块 single_instance
pub mod tv; // 声明子模块 tv
