use anyhow::Result;
use async_trait::async_trait;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct AdapterHealth {
    pub name: String,
    pub healthy: bool,
    pub last_action: String,
    pub last_error: String,
    pub updated_at: String,
}

#[async_trait]
pub trait TvController: Send + Sync {
    fn is_empty(&self) -> bool;
    fn health_snapshot(&self) -> Vec<AdapterHealth>;
    async fn pause_all(&self) -> Vec<Result<()>>;
    async fn block_all(&self) -> Vec<Result<()>>;
    async fn resume_all(&self) -> Vec<Result<()>>;
    async fn refresh_health(&self);
}

pub trait VoiceNotifier: Send + Sync {
    fn enabled(&self) -> bool;
    fn speak_random(&self);
    fn speak(&self, text: &str);
}
