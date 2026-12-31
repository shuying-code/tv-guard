use crate::geometry::{BBox, iou}; // 引入模块 crate::geometry::
use std::time::{Duration, Instant}; // 引入模块 std::time::

#[derive(Debug, Clone)] // 派生常用特征实现
pub struct TrackedBox { // 定义结构体 TrackedBox
    pub track_id: u64, // 字段/参数 track_id
    pub bbox: BBox, // 字段/参数 bbox
    pub score: f32, // 字段/参数 score
    pub hits: u32, // 字段/参数 hits
    pub last_seen: Instant, // 字段/参数 last_seen
} // 结束代码块

struct Track { // 定义结构体 Track
    id: u64, // 字段/参数 id
    bbox: BBox, // 字段/参数 bbox
    score: f32, // 字段/参数 score
    hits: u32, // 字段/参数 hits
    last_seen: Instant, // 字段/参数 last_seen
} // 结束代码块

pub struct Tracker { // 定义结构体 Tracker
    tracks: Vec<Track>, // 字段/参数 tracks
    next_id: u64, // 字段/参数 next_id
    max_missed: Duration, // 字段/参数 max_missed
    iou_threshold: f32, // 字段/参数 iou_threshold
} // 结束代码块

impl Default for Tracker { // 实现方法或特征
    fn default() -> Self { // 定义函数 default
        Self::new(Duration::from_millis(1200), 0.3) // 执行语句
    } // 结束代码块
} // 结束代码块

impl Tracker { // 实现方法或特征
    pub fn new(max_missed: Duration, iou_threshold: f32) -> Self { // 定义公开函数 new
        Self { // 构造或分支 Self
            tracks: Vec::new(), // 字段/参数 tracks
            next_id: 1, // 字段/参数 next_id
            max_missed, // 传入或列举 max_missed
            iou_threshold, // 传入或列举 iou_threshold
        } // 结束代码块
    } // 结束代码块

    pub fn update(&mut self, detections: &[(BBox, f32)], now: Instant) -> Vec<TrackedBox> { // 定义公开函数 update
        let mut used = vec![false; detections.len()]; // 声明可变变量 used
        for track in &mut self.tracks { // 遍历循环
            let mut best: Option<(usize, f32)> = None; // 声明可变变量 best
            for (i, (bbox, _)) in detections.iter().enumerate() { // 遍历循环
                if used[i] { // 条件判断
                    continue; // 跳过本轮继续循环
                } // 结束代码块
                let score = iou(&track.bbox, bbox); // 绑定变量 score
                if score >= self.iou_threshold && best.map(|(_, s)| score > s).unwrap_or(true) { // 条件判断
                    best = Some((i, score)); // 赋值 best
                } // 结束代码块
            } // 结束代码块
            if let Some((i, _)) = best { // 模式匹配条件分支
                used[i] = true; // 赋值 used[i]
                track.bbox = detections[i].0; // 赋值 track.bbox
                track.score = detections[i].1; // 赋值 track.score
                track.hits += 1; // 执行语句
                track.last_seen = now; // 赋值 track.last_seen
            } // 结束代码块
        } // 结束代码块
        for (i, (bbox, score)) in detections.iter().enumerate() { // 遍历循环
            if !used[i] { // 条件判断
                self.tracks.push(Track { // 执行语句
                    id: self.next_id, // 字段/参数 id
                    bbox: *bbox, // 字段/参数 bbox
                    score: *score, // 字段/参数 score
                    hits: 1, // 字段/参数 hits
                    last_seen: now, // 字段/参数 last_seen
                }); // 结束代码块
                self.next_id += 1; // 执行语句
            } // 结束代码块
        } // 结束代码块
        self.tracks // 执行语句
            .retain(|track| now.duration_since(track.last_seen) <= self.max_missed); // 调用方法 retain
        self.tracks // 执行语句
            .iter() // 调用方法 iter
            .map(|track| TrackedBox { // 映射转换值
                track_id: track.id, // 字段/参数 track_id
                bbox: track.bbox, // 字段/参数 bbox
                score: track.score, // 字段/参数 score
                hits: track.hits, // 字段/参数 hits
                last_seen: track.last_seen, // 字段/参数 last_seen
            }) // 结束代码块
            .collect() // 收集为集合
    } // 结束代码块
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*
    use std::thread::sleep; // 引入模块 std::thread::sleep

    #[test] // 单元测试用例标记
    fn keeps_id_for_moving_box() { // 定义函数 keeps_id_for_moving_box
        let mut tracker = Tracker::default(); // 声明可变变量 tracker
        let t0 = Instant::now(); // 绑定变量 t0
        let first = tracker.update(&[(BBox::new(10.0, 10.0, 50.0, 100.0), 0.9)], t0); // 绑定变量 first
        sleep(Duration::from_millis(5)); // 调用 sleep
        let second = tracker.update( // 绑定变量 second
            &[(BBox::new(12.0, 10.0, 52.0, 100.0), 0.9)], // 执行语句
            t0 + Duration::from_millis(100), // 执行语句
        ); // 执行语句
        assert_eq!(first[0].track_id, second[0].track_id); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn drops_old_track() { // 定义函数 drops_old_track
        let mut tracker = Tracker::new(Duration::from_millis(50), 0.3); // 声明可变变量 tracker
        let t0 = Instant::now(); // 绑定变量 t0
        tracker.update(&[(BBox::new(10.0, 10.0, 50.0, 100.0), 0.9)], t0); // 执行语句
        let later = tracker.update(&[], t0 + Duration::from_millis(100)); // 绑定变量 later
        assert!(later.is_empty()); // 断言校验结果
    } // 结束代码块
} // 结束代码块
