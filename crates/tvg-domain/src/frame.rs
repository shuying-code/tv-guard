use std::sync::Arc;
use std::time::Instant;

#[derive(Debug, Clone)]
pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub rgb: Arc<Vec<u8>>,
    pub seq: u64,
    pub captured_at: Instant,
}
