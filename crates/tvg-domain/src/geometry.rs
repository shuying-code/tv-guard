use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct BBox {
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
}

impl BBox {
    pub fn new(x1: f32, y1: f32, x2: f32, y2: f32) -> Self {
        Self { x1, y1, x2, y2 }
    }

    pub fn width(&self) -> f32 {
        (self.x2 - self.x1).max(0.0)
    }

    pub fn height(&self) -> f32 {
        (self.y2 - self.y1).max(0.0)
    }

    pub fn area(&self) -> f32 {
        self.width() * self.height()
    }

    pub fn center(&self) -> (f32, f32) {
        ((self.x1 + self.x2) * 0.5, (self.y1 + self.y2) * 0.5)
    }

    pub fn foot_point(&self) -> (f32, f32) {
        ((self.x1 + self.x2) * 0.5, self.y2)
    }

    pub fn from_normalized(points: &[f32; 4], width: u32, height: u32) -> Self {
        Self {
            x1: points[0] * width as f32,
            y1: points[1] * height as f32,
            x2: points[2] * width as f32,
            y2: points[3] * height as f32,
        }
    }

    pub fn normalized(&self, width: u32, height: u32) -> [f32; 4] {
        [
            self.x1 / width as f32,
            self.y1 / height as f32,
            self.x2 / width as f32,
            self.y2 / height as f32,
        ]
    }

    pub fn clip(&self, width: u32, height: u32) -> Self {
        Self {
            x1: self.x1.clamp(0.0, width as f32),
            y1: self.y1.clamp(0.0, height as f32),
            x2: self.x2.clamp(0.0, width as f32),
            y2: self.y2.clamp(0.0, height as f32),
        }
    }
}

pub fn iou(a: &BBox, b: &BBox) -> f32 {
    let x1 = a.x1.max(b.x1);
    let y1 = a.y1.max(b.y1);
    let x2 = a.x2.min(b.x2);
    let y2 = a.y2.min(b.y2);
    let inter = (x2 - x1).max(0.0) * (y2 - y1).max(0.0);
    let union = a.area() + b.area() - inter;
    if union <= f32::EPSILON {
        0.0
    } else {
        inter / union
    }
}

pub fn intersection_area(a: &BBox, b: &BBox) -> f32 {
    let x1 = a.x1.max(b.x1);
    let y1 = a.y1.max(b.y1);
    let x2 = a.x2.min(b.x2);
    let y2 = a.y2.min(b.y2);
    (x2 - x1).max(0.0) * (y2 - y1).max(0.0)
}

/// 归一化点是否在多边形内（射线法）。
pub fn point_in_polygon(x: f32, y: f32, polygon: &[[f32; 2]]) -> bool {
    if polygon.len() < 3 {
        return false;
    }
    let mut inside = false;
    let mut j = polygon.len() - 1;
    for i in 0..polygon.len() {
        let (xi, yi) = (polygon[i][0], polygon[i][1]);
        let (xj, yj) = (polygon[j][0], polygon[j][1]);
        let intersects =
            ((yi > y) != (yj > y)) && (x < (xj - xi) * (y - yi) / (yj - yi + f32::EPSILON) + xi);
        if intersects {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// 人体框与近区的重叠比例（相对于人体框面积）。
pub fn zone_overlap_ratio(
    bbox: &BBox,
    polygon_norm: &[[f32; 2]],
    frame_w: u32,
    frame_h: u32,
) -> f32 {
    if bbox.area() <= 0.0 || polygon_norm.len() < 3 {
        return 0.0;
    }
    // 用简单的网格采样估算框与多边形的交叠，避免引入额外几何依赖。
    const STEPS: usize = 24;
    let mut hits = 0usize;
    for iy in 0..STEPS {
        for ix in 0..STEPS {
            let px = bbox.x1 + (ix as f32 + 0.5) / STEPS as f32 * bbox.width();
            let py = bbox.y1 + (iy as f32 + 0.5) / STEPS as f32 * bbox.height();
            if point_in_polygon(px / frame_w as f32, py / frame_h as f32, polygon_norm) {
                hits += 1;
            }
        }
    }
    hits as f32 / (STEPS * STEPS) as f32
}

/// 地面单应性矩阵：把归一化画面脚点映射到电视坐标系（米）。
#[derive(Debug, Clone)]
pub struct GroundHomography {
    matrix: [f32; 9],
}

impl GroundHomography {
    /// four 对对应点：图像归一化坐标 -> 地面米坐标。
    pub fn from_points(image: &[[f32; 2]; 4], ground: &[[f32; 2]; 4]) -> Option<Self> {
        let mut a = [[0.0_f64; 9]; 8];
        let mut b = [0.0_f64; 8];
        for i in 0..4 {
            let (x, y) = (image[i][0] as f64, image[i][1] as f64);
            let (u, v) = (ground[i][0] as f64, ground[i][1] as f64);
            a[i * 2] = [x, y, 1.0, 0.0, 0.0, 0.0, -u * x, -u * y, -u];
            a[i * 2 + 1] = [0.0, 0.0, 0.0, x, y, 1.0, -v * x, -v * y, -v];
            b[i * 2] = 0.0;
            b[i * 2 + 1] = 0.0;
        }
        // 解 8 元线性方程；把 h33 固定为 1，采用高斯消元。
        let mut m = [[0.0_f64; 9]; 8];
        for i in 0..8 {
            for j in 0..8 {
                m[i][j] = a[i][j];
            }
            m[i][8] = b[i] - a[i][8];
        }
        for col in 0..8 {
            let mut pivot = col;
            for r in col + 1..8 {
                if m[r][col].abs() > m[pivot][col].abs() {
                    pivot = r;
                }
            }
            if m[pivot][col].abs() < 1e-9 {
                return None;
            }
            m.swap(col, pivot);
            let divisor = m[col][col];
            for j in col..9 {
                m[col][j] /= divisor;
            }
            for r in 0..8 {
                if r != col {
                    let factor = m[r][col];
                    if factor.abs() < f64::EPSILON {
                        continue;
                    }
                    for j in col..9 {
                        m[r][j] -= factor * m[col][j];
                    }
                }
            }
        }
        let mut h = [0.0_f32; 9];
        for i in 0..8 {
            h[i] = m[i][8] as f32;
        }
        h[8] = 1.0;
        Some(Self { matrix: h })
    }

    pub fn map(&self, x: f32, y: f32) -> (f32, f32) {
        let h = &self.matrix;
        let denom = h[6] * x + h[7] * y + h[8];
        if denom.abs() < 1e-6 {
            return (0.0, 0.0);
        }
        (
            (h[0] * x + h[1] * y + h[2]) / denom,
            (h[3] * x + h[4] * y + h[5]) / denom,
        )
    }
}

/// 由脚点距离、相机参数估算身高（米）。假设相机光轴水平，误差在文档中说明。
pub fn estimate_height_cm(
    bbox_height_px: f32,
    distance_m: f32,
    frame_height_px: f32,
    vertical_fov_deg: f32,
) -> f32 {
    if frame_height_px <= 0.0 || vertical_fov_deg <= 1.0 {
        return 0.0;
    }
    let focal_px = (frame_height_px * 0.5) / (vertical_fov_deg.to_radians() * 0.5).tan();
    if focal_px <= 0.0 {
        return 0.0;
    }
    bbox_height_px * distance_m / focal_px * 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn polygon_contains() {
        let poly = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        assert!(point_in_polygon(0.5, 0.5, &poly));
        assert!(!point_in_polygon(1.5, 0.5, &poly));
    }

    #[test]
    fn iou_works() {
        let a = BBox::new(0.0, 0.0, 10.0, 10.0);
        let b = BBox::new(5.0, 0.0, 15.0, 10.0);
        assert!((iou(&a, &b) - 1.0 / 3.0).abs() < 1e-5);
    }

    #[test]
    fn homography_roundtrip() {
        let image = [[0.1, 0.6], [0.9, 0.6], [0.9, 0.95], [0.1, 0.95]];
        let ground = [[0.0, 0.0], [2.0, 0.0], [2.0, 1.5], [0.0, 1.5]];
        let h = GroundHomography::from_points(&image, &ground).unwrap();
        let (x, y) = h.map(0.5, 0.8);
        assert!((x - 1.0).abs() < 0.1);
        assert!(y > 0.2 && y < 1.3);
    }

    #[test]
    fn height_estimate_is_reasonable() {
        // 60° vfov, 480px 高的画面：焦距约 415px。120cm 的人在 2m 处约 249px。
        let h = estimate_height_cm(249.0, 2.0, 480.0, 60.0);
        assert!((h - 120.0).abs() < 5.0);
    }
}
