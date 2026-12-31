use chrono::Local; // 引入模块 chrono::Local
use parking_lot::Mutex; // 引入模块 parking_lot::Mutex
use serde::Serialize; // 引入模块 serde::Serialize
use std::collections::VecDeque; // 引入模块 std::collections::VecDeque
use std::fs::{File, OpenOptions}; // 引入模块 std::fs::
use std::io::{BufWriter, Write}; // 引入模块 std::io::
use std::path::{Path, PathBuf}; // 引入模块 std::path::
use std::sync::Arc; // 引入模块 std::sync::Arc
use std::sync::atomic::{AtomicU64, Ordering}; // 引入模块 std::sync::atomic::

#[derive(Debug, Clone, Serialize)] // 派生常用特征实现
pub struct EventEntry { // 定义结构体 EventEntry
    pub id: u64, // 字段/参数 id
    pub timestamp: String, // 字段/参数 timestamp
    pub level: String, // 字段/参数 level
    pub kind: String, // 字段/参数 kind
    pub message: String, // 字段/参数 message
} // 结束代码块

struct Inner { // 定义结构体 Inner
    entries: Mutex<VecDeque<EventEntry>>, // 字段/参数 entries
    file: Mutex<Option<BufWriter<File>>>, // 字段/参数 file
    next_id: AtomicU64, // 字段/参数 next_id
    path: PathBuf, // 字段/参数 path
} // 结束代码块

#[derive(Clone)] // 派生常用特征实现
pub struct EventLog { // 定义结构体 EventLog
    inner: Arc<Inner>, // 字段/参数 inner
} // 结束代码块

impl EventLog { // 实现方法或特征
    pub fn open(data_dir: &Path) -> Self { // 定义公开函数 open
        let _ = std::fs::create_dir_all(data_dir); // 绑定变量 _
        let path = data_dir.join("events.jsonl"); // 绑定变量 path
        let file = OpenOptions::new() // 绑定变量 file
            .create(true) // 调用方法 create
            .append(true) // 调用方法 append
            .open(&path) // 调用方法 open
            .ok() // 调用方法 ok
            .map(BufWriter::new); // 映射转换值
        Self { // 构造或分支 Self
            inner: Arc::new(Inner { // 字段/参数 inner
                entries: Mutex::new(VecDeque::with_capacity(256)), // 字段/参数 entries
                file: Mutex::new(file), // 字段/参数 file
                next_id: AtomicU64::new(1), // 字段/参数 next_id
                path, // 传入或列举 path
            }), // 执行语句
        } // 结束代码块
    } // 结束代码块

    pub fn push(&self, level: &str, kind: &str, message: impl Into<String>) -> EventEntry { // 定义公开函数 push
        let entry = EventEntry { // 绑定变量 entry
            id: self.inner.next_id.fetch_add(1, Ordering::Relaxed), // 字段/参数 id
            timestamp: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(), // 字段/参数 timestamp
            level: level.to_string(), // 字段/参数 level
            kind: kind.to_string(), // 字段/参数 kind
            message: message.into(), // 字段/参数 message
        }; // 结束代码块
        { // 开始代码块
            let mut entries = self.inner.entries.lock(); // 声明可变变量 entries
            entries.push_back(entry.clone()); // 执行语句
            while entries.len() > 300 { // 条件循环
                entries.pop_front(); // 执行语句
            } // 结束代码块
        } // 结束代码块
        if let Ok(line) = serde_json::to_string(&entry) { // 模式匹配条件分支
            if let Some(file) = self.inner.file.lock().as_mut() { // 模式匹配条件分支
                let _ = writeln!(file, "{line}"); // 绑定变量 _
                let _ = file.flush(); // 绑定变量 _
            } // 结束代码块
        } // 结束代码块
        entry // 执行语句
    } // 结束代码块

    pub fn recent(&self, limit: usize) -> Vec<EventEntry> { // 定义公开函数 recent
        let entries = self.inner.entries.lock(); // 绑定变量 entries
        entries // 执行语句
            .iter() // 调用方法 iter
            .rev() // 调用方法 rev
            .take(limit) // 调用方法 take
            .cloned() // 调用方法 cloned
            .collect::<Vec<_>>() // 收集为集合
            .into_iter() // 调用方法 into_iter
            .rev() // 调用方法 rev
            .collect() // 收集为集合
    } // 结束代码块

    pub fn path(&self) -> &Path { // 定义公开函数 path
        &self.inner.path // 执行语句
    } // 结束代码块
} // 结束代码块
