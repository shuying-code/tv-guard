use chrono::Local;
use parking_lot::Mutex;
use serde::Serialize;
use std::collections::VecDeque;
use std::fs::{File, OpenOptions};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Clone, Serialize)]
pub struct EventEntry {
    pub id: u64,
    pub timestamp: String,
    pub level: String,
    pub kind: String,
    pub message: String,
}

struct Inner {
    entries: Mutex<VecDeque<EventEntry>>,
    file: Mutex<Option<BufWriter<File>>>,
    next_id: AtomicU64,
    path: PathBuf,
}

#[derive(Clone)]
pub struct EventLog {
    inner: Arc<Inner>,
}

impl EventLog {
    pub fn open(data_dir: &Path) -> Self {
        let _ = std::fs::create_dir_all(data_dir);
        let path = data_dir.join("events.jsonl");
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .ok()
            .map(BufWriter::new);
        Self {
            inner: Arc::new(Inner {
                entries: Mutex::new(VecDeque::with_capacity(256)),
                file: Mutex::new(file),
                next_id: AtomicU64::new(1),
                path,
            }),
        }
    }

    pub fn push(&self, level: &str, kind: &str, message: impl Into<String>) -> EventEntry {
        let entry = EventEntry {
            id: self.inner.next_id.fetch_add(1, Ordering::Relaxed),
            timestamp: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
            level: level.to_string(),
            kind: kind.to_string(),
            message: message.into(),
        };
        {
            let mut entries = self.inner.entries.lock();
            entries.push_back(entry.clone());
            while entries.len() > 300 {
                entries.pop_front();
            }
        }
        if let Ok(line) = serde_json::to_string(&entry) {
            if let Some(file) = self.inner.file.lock().as_mut() {
                let _ = writeln!(file, "{line}");
                let _ = file.flush();
            }
        }
        entry
    }

    pub fn recent(&self, limit: usize) -> Vec<EventEntry> {
        let entries = self.inner.entries.lock();
        entries
            .iter()
            .rev()
            .take(limit)
            .cloned()
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect()
    }

    pub fn path(&self) -> &Path {
        &self.inner.path
    }
}
