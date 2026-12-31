use anyhow::Result; // 引入模块 anyhow::Result
use async_trait::async_trait; // 引入模块 async_trait::async_trait
use serde::Serialize; // 引入模块 serde::Serialize

#[derive(Debug, Clone, Serialize)] // 派生常用特征实现
pub struct AdapterHealth { // 定义结构体 AdapterHealth
    pub name: String, // 字段/参数 name
    pub healthy: bool, // 字段/参数 healthy
    pub last_action: String, // 字段/参数 last_action
    pub last_error: String, // 字段/参数 last_error
    pub updated_at: String, // 字段/参数 updated_at
} // 结束代码块

#[async_trait] // 启用异步特征支持
pub trait TvController: Send + Sync { // 定义特征 TvController
    fn is_empty(&self) -> bool; // 定义函数 is_empty
    fn health_snapshot(&self) -> Vec<AdapterHealth>; // 定义函数 health_snapshot
    async fn pause_all(&self) -> Vec<Result<()>>; // 定义异步函数 pause_all
    async fn block_all(&self) -> Vec<Result<()>>; // 定义异步函数 block_all
    async fn resume_all(&self) -> Vec<Result<()>>; // 定义异步函数 resume_all
    async fn refresh_health(&self); // 定义异步函数 refresh_health
} // 结束代码块

pub trait VoiceNotifier: Send + Sync { // 定义特征 VoiceNotifier
    fn enabled(&self) -> bool; // 定义函数 enabled
    fn speak_random(&self); // 定义函数 speak_random
    fn speak(&self, text: &str); // 定义函数 speak
} // 结束代码块
