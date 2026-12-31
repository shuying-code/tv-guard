use std::sync::Arc; // 引入模块 std::sync::Arc
use std::time::Instant; // 引入模块 std::time::Instant

#[derive(Debug, Clone)] // 派生常用特征实现
pub struct Frame { // 定义结构体 Frame
    pub width: u32, // 字段/参数 width
    pub height: u32, // 字段/参数 height
    pub rgb: Arc<Vec<u8>>, // 字段/参数 rgb
    pub seq: u64, // 字段/参数 seq
    pub captured_at: Instant, // 字段/参数 captured_at
} // 结束代码块
