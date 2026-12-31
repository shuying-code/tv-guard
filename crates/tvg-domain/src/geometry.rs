use serde::{Deserialize, Serialize}; // 引入模块 serde::

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)] // 派生常用特征实现
pub struct BBox { // 定义结构体 BBox
    pub x1: f32, // 字段/参数 x1
    pub y1: f32, // 字段/参数 y1
    pub x2: f32, // 字段/参数 x2
    pub y2: f32, // 字段/参数 y2
} // 结束代码块

impl BBox { // 实现方法或特征
    pub fn new(x1: f32, y1: f32, x2: f32, y2: f32) -> Self { // 定义公开函数 new
        Self { x1, y1, x2, y2 } // 构造或分支 Self
    } // 结束代码块

    pub fn width(&self) -> f32 { // 定义公开函数 width
        (self.x2 - self.x1).max(0.0) // 执行语句
    } // 结束代码块

    pub fn height(&self) -> f32 { // 定义公开函数 height
        (self.y2 - self.y1).max(0.0) // 执行语句
    } // 结束代码块

    pub fn area(&self) -> f32 { // 定义公开函数 area
        self.width() * self.height() // 调用 width
    } // 结束代码块

    pub fn center(&self) -> (f32, f32) { // 定义公开函数 center
        ((self.x1 + self.x2) * 0.5, (self.y1 + self.y2) * 0.5) // 执行语句
    } // 结束代码块

    pub fn foot_point(&self) -> (f32, f32) { // 定义公开函数 foot_point
        ((self.x1 + self.x2) * 0.5, self.y2) // 执行语句
    } // 结束代码块

    pub fn from_normalized(points: &[f32; 4], width: u32, height: u32) -> Self { // 定义公开函数 from_normalized
        Self { // 构造或分支 Self
            x1: points[0] * width as f32, // 字段/参数 x1
            y1: points[1] * height as f32, // 字段/参数 y1
            x2: points[2] * width as f32, // 字段/参数 x2
            y2: points[3] * height as f32, // 字段/参数 y2
        } // 结束代码块
    } // 结束代码块

    pub fn normalized(&self, width: u32, height: u32) -> [f32; 4] { // 定义公开函数 normalized
        [ // 开始代码块
            self.x1 / width as f32, // 执行语句
            self.y1 / height as f32, // 执行语句
            self.x2 / width as f32, // 执行语句
            self.y2 / height as f32, // 执行语句
        ] // 结束代码块
    } // 结束代码块

    pub fn clip(&self, width: u32, height: u32) -> Self { // 定义公开函数 clip
        Self { // 构造或分支 Self
            x1: self.x1.clamp(0.0, width as f32), // 字段/参数 x1
            y1: self.y1.clamp(0.0, height as f32), // 字段/参数 y1
            x2: self.x2.clamp(0.0, width as f32), // 字段/参数 x2
            y2: self.y2.clamp(0.0, height as f32), // 字段/参数 y2
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

pub fn iou(a: &BBox, b: &BBox) -> f32 { // 定义公开函数 iou
    let x1 = a.x1.max(b.x1); // 绑定变量 x1
    let y1 = a.y1.max(b.y1); // 绑定变量 y1
    let x2 = a.x2.min(b.x2); // 绑定变量 x2
    let y2 = a.y2.min(b.y2); // 绑定变量 y2
    let inter = (x2 - x1).max(0.0) * (y2 - y1).max(0.0); // 绑定变量 inter
    let union = a.area() + b.area() - inter; // 绑定变量 union
    if union <= f32::EPSILON { // 条件判断
        0.0 // 执行语句
    } else { // 否则分支
        inter / union // 执行语句
    } // 结束代码块
} // 结束代码块

pub fn intersection_area(a: &BBox, b: &BBox) -> f32 { // 定义公开函数 intersection_area
    let x1 = a.x1.max(b.x1); // 绑定变量 x1
    let y1 = a.y1.max(b.y1); // 绑定变量 y1
    let x2 = a.x2.min(b.x2); // 绑定变量 x2
    let y2 = a.y2.min(b.y2); // 绑定变量 y2
    (x2 - x1).max(0.0) * (y2 - y1).max(0.0) // 执行语句
} // 结束代码块

/// 归一化点是否在多边形内（射线法）。
pub fn point_in_polygon(x: f32, y: f32, polygon: &[[f32; 2]]) -> bool { // 定义公开函数 point_in_polygon
    if polygon.len() < 3 { // 条件判断
        return false; // 返回结果
    } // 结束代码块
    let mut inside = false; // 声明可变变量 inside
    let mut j = polygon.len() - 1; // 声明可变变量 j
    for i in 0..polygon.len() { // 遍历循环
        let (xi, yi) = (polygon[i][0], polygon[i][1]); // 解构绑定变量
        let (xj, yj) = (polygon[j][0], polygon[j][1]); // 解构绑定变量
        let intersects = // 绑定变量 intersects
            ((yi > y) != (yj > y)) && (x < (xj - xi) * (y - yi) / (yj - yi + f32::EPSILON) + xi); // 执行语句
        if intersects { // 条件判断
            inside = !inside; // 赋值 inside
        } // 结束代码块
        j = i; // 赋值 j
    } // 结束代码块
    inside // 执行语句
} // 结束代码块

/// 人体框与近区的重叠比例（相对于人体框面积）。
pub fn zone_overlap_ratio( // 定义公开函数 zone_overlap_ratio
    bbox: &BBox, // 字段/参数 bbox
    polygon_norm: &[[f32; 2]], // 字段/参数 polygon_norm
    frame_w: u32, // 字段/参数 frame_w
    frame_h: u32, // 字段/参数 frame_h
) -> f32 { // 执行语句
    if bbox.area() <= 0.0 || polygon_norm.len() < 3 { // 条件判断
        return 0.0; // 返回结果
    } // 结束代码块
    // 用简单的网格采样估算框与多边形的交叠，避免引入额外几何依赖。
    const STEPS: usize = 24; // 定义常量 STEPS
    let mut hits = 0usize; // 声明可变变量 hits
    for iy in 0..STEPS { // 遍历循环
        for ix in 0..STEPS { // 遍历循环
            let px = bbox.x1 + (ix as f32 + 0.5) / STEPS as f32 * bbox.width(); // 绑定变量 px
            let py = bbox.y1 + (iy as f32 + 0.5) / STEPS as f32 * bbox.height(); // 绑定变量 py
            if point_in_polygon(px / frame_w as f32, py / frame_h as f32, polygon_norm) { // 条件判断
                hits += 1; // 执行语句
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    hits as f32 / (STEPS * STEPS) as f32 // 执行语句
} // 结束代码块

/// 地面单应性矩阵：把归一化画面脚点映射到电视坐标系（米）。
#[derive(Debug, Clone)] // 派生常用特征实现
pub struct GroundHomography { // 定义结构体 GroundHomography
    matrix: [f32; 9], // 字段/参数 matrix
} // 结束代码块

impl GroundHomography { // 实现方法或特征
    /// four 对对应点：图像归一化坐标 -> 地面米坐标。
    pub fn from_points(image: &[[f32; 2]; 4], ground: &[[f32; 2]; 4]) -> Option<Self> { // 定义公开函数 from_points
        let mut a = [[0.0_f64; 9]; 8]; // 声明可变变量 a
        let mut b = [0.0_f64; 8]; // 声明可变变量 b
        for i in 0..4 { // 遍历循环
            let (x, y) = (image[i][0] as f64, image[i][1] as f64); // 解构绑定变量
            let (u, v) = (ground[i][0] as f64, ground[i][1] as f64); // 解构绑定变量
            a[i * 2] = [x, y, 1.0, 0.0, 0.0, 0.0, -u * x, -u * y, -u]; // 赋值 a[i * 2]
            a[i * 2 + 1] = [0.0, 0.0, 0.0, x, y, 1.0, -v * x, -v * y, -v]; // 赋值 a[i * 2 + 1]
            b[i * 2] = 0.0; // 赋值 b[i * 2]
            b[i * 2 + 1] = 0.0; // 赋值 b[i * 2 + 1]
        } // 结束代码块
        // 解 8 元线性方程；把 h33 固定为 1，采用高斯消元。
        let mut m = [[0.0_f64; 9]; 8]; // 声明可变变量 m
        for i in 0..8 { // 遍历循环
            for j in 0..8 { // 遍历循环
                m[i][j] = a[i][j]; // 赋值 m[i][j]
            } // 结束代码块
            m[i][8] = b[i] - a[i][8]; // 赋值 m[i][8]
        } // 结束代码块
        for col in 0..8 { // 遍历循环
            let mut pivot = col; // 声明可变变量 pivot
            for r in col + 1..8 { // 遍历循环
                if m[r][col].abs() > m[pivot][col].abs() { // 条件判断
                    pivot = r; // 赋值 pivot
                } // 结束代码块
            } // 结束代码块
            if m[pivot][col].abs() < 1e-9 { // 条件判断
                return None; // 返回结果
            } // 结束代码块
            m.swap(col, pivot); // 执行语句
            let divisor = m[col][col]; // 绑定变量 divisor
            for j in col..9 { // 遍历循环
                m[col][j] /= divisor; // 执行语句
            } // 结束代码块
            for r in 0..8 { // 遍历循环
                if r != col { // 条件判断
                    let factor = m[r][col]; // 绑定变量 factor
                    if factor.abs() < f64::EPSILON { // 条件判断
                        continue; // 跳过本轮继续循环
                    } // 结束代码块
                    for j in col..9 { // 遍历循环
                        m[r][j] -= factor * m[col][j]; // 执行语句
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        let mut h = [0.0_f32; 9]; // 声明可变变量 h
        for i in 0..8 { // 遍历循环
            h[i] = m[i][8] as f32; // 赋值 h[i]
        } // 结束代码块
        h[8] = 1.0; // 赋值 h[8]
        Some(Self { matrix: h }) // 构造有值选项
    } // 结束代码块

    pub fn map(&self, x: f32, y: f32) -> (f32, f32) { // 定义公开函数 map
        let h = &self.matrix; // 绑定变量 h
        let denom = h[6] * x + h[7] * y + h[8]; // 绑定变量 denom
        if denom.abs() < 1e-6 { // 条件判断
            return (0.0, 0.0); // 返回结果
        } // 结束代码块
        ( // 开始代码块
            (h[0] * x + h[1] * y + h[2]) / denom, // 执行语句
            (h[3] * x + h[4] * y + h[5]) / denom, // 执行语句
        ) // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 由脚点距离、相机参数估算身高（米）。假设相机光轴水平，误差在文档中说明。
pub fn estimate_height_cm( // 定义公开函数 estimate_height_cm
    bbox_height_px: f32, // 字段/参数 bbox_height_px
    distance_m: f32, // 字段/参数 distance_m
    frame_height_px: f32, // 字段/参数 frame_height_px
    vertical_fov_deg: f32, // 字段/参数 vertical_fov_deg
) -> f32 { // 执行语句
    if frame_height_px <= 0.0 || vertical_fov_deg <= 1.0 { // 条件判断
        return 0.0; // 返回结果
    } // 结束代码块
    let focal_px = (frame_height_px * 0.5) / (vertical_fov_deg.to_radians() * 0.5).tan(); // 绑定变量 focal_px
    if focal_px <= 0.0 { // 条件判断
        return 0.0; // 返回结果
    } // 结束代码块
    bbox_height_px * distance_m / focal_px * 100.0 // 执行语句
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn polygon_contains() { // 定义函数 polygon_contains
        let poly = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]; // 绑定变量 poly
        assert!(point_in_polygon(0.5, 0.5, &poly)); // 断言校验结果
        assert!(!point_in_polygon(1.5, 0.5, &poly)); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn iou_works() { // 定义函数 iou_works
        let a = BBox::new(0.0, 0.0, 10.0, 10.0); // 绑定变量 a
        let b = BBox::new(5.0, 0.0, 15.0, 10.0); // 绑定变量 b
        assert!((iou(&a, &b) - 1.0 / 3.0).abs() < 1e-5); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn homography_roundtrip() { // 定义函数 homography_roundtrip
        let image = [[0.1, 0.6], [0.9, 0.6], [0.9, 0.95], [0.1, 0.95]]; // 绑定变量 image
        let ground = [[0.0, 0.0], [2.0, 0.0], [2.0, 1.5], [0.0, 1.5]]; // 绑定变量 ground
        let h = GroundHomography::from_points(&image, &ground).unwrap(); // 绑定变量 h
        let (x, y) = h.map(0.5, 0.8); // 解构绑定变量
        assert!((x - 1.0).abs() < 0.1); // 断言校验结果
        assert!(y > 0.2 && y < 1.3); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn height_estimate_is_reasonable() { // 定义函数 height_estimate_is_reasonable
        // 60° vfov, 480px 高的画面：焦距约 415px。120cm 的人在 2m 处约 249px。
        let h = estimate_height_cm(249.0, 2.0, 480.0, 60.0); // 绑定变量 h
        assert!((h - 120.0).abs() < 5.0); // 断言校验结果
    } // 结束代码块
} // 结束代码块
