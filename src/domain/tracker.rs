use crate::domain::geometry::{BBox, iou};
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct TrackedBox {
    pub track_id: u64,
    pub bbox: BBox,
    pub score: f32,
    pub hits: u32,
    pub last_seen: Instant,
}

struct Track {
    id: u64,
    bbox: BBox,
    score: f32,
    hits: u32,
    last_seen: Instant,
}

pub struct Tracker {
    tracks: Vec<Track>,
    next_id: u64,
    max_missed: Duration,
    iou_threshold: f32,
}

impl Default for Tracker {
    fn default() -> Self {
        Self::new(Duration::from_millis(1200), 0.3)
    }
}

impl Tracker {
    pub fn new(max_missed: Duration, iou_threshold: f32) -> Self {
        Self {
            tracks: Vec::new(),
            next_id: 1,
            max_missed,
            iou_threshold,
        }
    }

    pub fn update(&mut self, detections: &[(BBox, f32)], now: Instant) -> Vec<TrackedBox> {
        let mut used = vec![false; detections.len()];
        for track in &mut self.tracks {
            let mut best: Option<(usize, f32)> = None;
            for (i, (bbox, _)) in detections.iter().enumerate() {
                if used[i] {
                    continue;
                }
                let score = iou(&track.bbox, bbox);
                if score >= self.iou_threshold && best.map(|(_, s)| score > s).unwrap_or(true) {
                    best = Some((i, score));
                }
            }
            if let Some((i, _)) = best {
                used[i] = true;
                track.bbox = detections[i].0;
                track.score = detections[i].1;
                track.hits += 1;
                track.last_seen = now;
            }
        }
        for (i, (bbox, score)) in detections.iter().enumerate() {
            if !used[i] {
                self.tracks.push(Track {
                    id: self.next_id,
                    bbox: *bbox,
                    score: *score,
                    hits: 1,
                    last_seen: now,
                });
                self.next_id += 1;
            }
        }
        self.tracks
            .retain(|track| now.duration_since(track.last_seen) <= self.max_missed);
        self.tracks
            .iter()
            .map(|track| TrackedBox {
                track_id: track.id,
                bbox: track.bbox,
                score: track.score,
                hits: track.hits,
                last_seen: track.last_seen,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread::sleep;

    #[test]
    fn keeps_id_for_moving_box() {
        let mut tracker = Tracker::default();
        let t0 = Instant::now();
        let first = tracker.update(&[(BBox::new(10.0, 10.0, 50.0, 100.0), 0.9)], t0);
        sleep(Duration::from_millis(5));
        let second = tracker.update(
            &[(BBox::new(12.0, 10.0, 52.0, 100.0), 0.9)],
            t0 + Duration::from_millis(100),
        );
        assert_eq!(first[0].track_id, second[0].track_id);
    }

    #[test]
    fn drops_old_track() {
        let mut tracker = Tracker::new(Duration::from_millis(50), 0.3);
        let t0 = Instant::now();
        tracker.update(&[(BBox::new(10.0, 10.0, 50.0, 100.0), 0.9)], t0);
        let later = tracker.update(&[], t0 + Duration::from_millis(100));
        assert!(later.is_empty());
    }
}
