//! 领域层：定义配置 schema、帧数据、几何计算、事件日志、运行时状态、守护策略、目标轨迹与硬件抽象 Trait。

pub mod config; // 声明子模块 config
pub mod event; // 声明子模块 event
pub mod frame; // 声明子模块 frame
pub mod geometry; // 声明子模块 geometry
pub mod policy; // 声明子模块 policy
pub mod state; // 声明子模块 state
pub mod tracker; // 声明子模块 tracker
pub mod traits; // 声明子模块 traits
