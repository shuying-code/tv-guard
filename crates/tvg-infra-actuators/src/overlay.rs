use anyhow::{Context, Result}; // 引入模块 anyhow::
use image::{Rgb, RgbImage}; // 引入模块 image::
use tvg_domain::frame::Frame; // 引入模块 tvg_domain::frame::Frame
use tvg_domain::state::TrackView; // 引入模块 tvg_domain::state::TrackView

pub fn render_overlay( // 定义公开函数 render_overlay
    frame: &Frame, // 字段/参数 frame
    polygon: &[[f32; 2]], // 字段/参数 polygon
    tracks: &[TrackView], // 字段/参数 tracks
    active: bool, // 字段/参数 active
    max_width: u32, // 字段/参数 max_width
) -> Result<RgbImage> { // 执行语句
    let scale = (max_width as f32 / frame.width.max(1) as f32).min(1.0); // 绑定变量 scale
    let mut image = if scale < 0.999 { // 声明可变变量 image
        let width = ((frame.width as f32 * scale).round() as u32).max(1); // 绑定变量 width
        let height = ((frame.height as f32 * scale).round() as u32).max(1); // 绑定变量 height
        resize_frame(frame, width, height) // 调用 resize_frame
    } else { // 否则分支
        RgbImage::from_raw(frame.width, frame.height, frame.rgb.as_ref().clone()) // 执行语句
            .context("帧数据尺寸不匹配")? // 错误处理与转换
    }; // 结束代码块
    let zone_color = if active { // 绑定变量 zone_color
        Rgb([255, 70, 70]) // 调用 Rgb
    } else { // 否则分支
        Rgb([80, 220, 140]) // 调用 Rgb
    }; // 结束代码块
    draw_polygon(&mut image, polygon, zone_color); // 调用 draw_polygon
    let sx = image.width() as f32 / frame.width.max(1) as f32; // 绑定变量 sx
    let sy = image.height() as f32 / frame.height.max(1) as f32; // 绑定变量 sy
    for track in tracks { // 遍历循环
        let [x1, y1, x2, y2] = track.bbox; // 解构绑定变量
        let color = if track.in_zone { // 绑定变量 color
            Rgb([255, 80, 60]) // 调用 Rgb
        } else { // 否则分支
            Rgb([255, 210, 70]) // 调用 Rgb
        }; // 结束代码块
        draw_rect(&mut image, x1 * sx, y1 * sy, x2 * sx, y2 * sy, color); // 调用 draw_rect
    } // 结束代码块
    Ok(image) // 返回成功结果
} // 结束代码块

fn resize_frame(frame: &Frame, width: u32, height: u32) -> RgbImage { // 定义函数 resize_frame
    let source_width = frame.width.max(1) as usize; // 绑定变量 source_width
    let source_height = frame.height.max(1) as usize; // 绑定变量 source_height
    let scale_x = source_width as f32 / width as f32; // 绑定变量 scale_x
    let scale_y = source_height as f32 / height as f32; // 绑定变量 scale_y
    let mut output = RgbImage::new(width, height); // 声明可变变量 output
    let mut x0 = Vec::with_capacity(width as usize); // 声明可变变量 x0
    let mut x1 = Vec::with_capacity(width as usize); // 声明可变变量 x1
    let mut wx = Vec::with_capacity(width as usize); // 声明可变变量 wx
    for x in 0..width { // 遍历循环
        let source = // 绑定变量 source
            ((x as f32 + 0.5) * scale_x - 0.5).clamp(0.0, source_width.saturating_sub(1) as f32); // 执行语句
        let low = source.floor() as usize; // 绑定变量 low
        x0.push(low * 3); // 执行语句
        x1.push((low + 1).min(source_width - 1) * 3); // 执行语句
        wx.push(source - low as f32); // 执行语句
    } // 结束代码块
    let rgb = frame.rgb.as_ref(); // 绑定变量 rgb
    for y in 0..height { // 遍历循环
        let source = // 绑定变量 source
            ((y as f32 + 0.5) * scale_y - 0.5).clamp(0.0, source_height.saturating_sub(1) as f32); // 执行语句
        let low = source.floor() as usize; // 绑定变量 low
        let high = (low + 1).min(source_height - 1); // 绑定变量 high
        let wy = source - low as f32; // 绑定变量 wy
        let row0 = low * source_width * 3; // 绑定变量 row0
        let row1 = high * source_width * 3; // 绑定变量 row1
        for x in 0..width as usize { // 遍历循环
            let p00 = row0 + x0[x]; // 绑定变量 p00
            let p01 = row0 + x1[x]; // 绑定变量 p01
            let p10 = row1 + x0[x]; // 绑定变量 p10
            let p11 = row1 + x1[x]; // 绑定变量 p11
            let weight_x = wx[x]; // 绑定变量 weight_x
            let top_r = rgb[p00] as f32 + (rgb[p01] as f32 - rgb[p00] as f32) * weight_x; // 绑定变量 top_r
            let bottom_r = rgb[p10] as f32 + (rgb[p11] as f32 - rgb[p10] as f32) * weight_x; // 绑定变量 bottom_r
            let red = (top_r + (bottom_r - top_r) * wy).round() as u8; // 绑定变量 red
            let top_g = // 绑定变量 top_g
                rgb[p00 + 1] as f32 + (rgb[p01 + 1] as f32 - rgb[p00 + 1] as f32) * weight_x; // 执行语句
            let bottom_g = // 绑定变量 bottom_g
                rgb[p10 + 1] as f32 + (rgb[p11 + 1] as f32 - rgb[p10 + 1] as f32) * weight_x; // 执行语句
            let green = (top_g + (bottom_g - top_g) * wy).round() as u8; // 绑定变量 green
            let top_b = // 绑定变量 top_b
                rgb[p00 + 2] as f32 + (rgb[p01 + 2] as f32 - rgb[p00 + 2] as f32) * weight_x; // 执行语句
            let bottom_b = // 绑定变量 bottom_b
                rgb[p10 + 2] as f32 + (rgb[p11 + 2] as f32 - rgb[p10 + 2] as f32) * weight_x; // 执行语句
            let blue = (top_b + (bottom_b - top_b) * wy).round() as u8; // 绑定变量 blue
            output.put_pixel(x as u32, y, Rgb([red, green, blue])); // 执行语句
        } // 结束代码块
    } // 结束代码块
    output // 执行语句
} // 结束代码块

fn draw_polygon(image: &mut RgbImage, polygon: &[[f32; 2]], color: Rgb<u8>) { // 定义函数 draw_polygon
    if polygon.len() < 2 { // 条件判断
        return; // 返回结果
    } // 结束代码块
    for i in 0..polygon.len() { // 遍历循环
        let a = polygon[i]; // 绑定变量 a
        let b = polygon[(i + 1) % polygon.len()]; // 绑定变量 b
        draw_line( // 调用 draw_line
            image, // 传入或列举 image
            a[0] * image.width() as f32, // 执行语句
            a[1] * image.height() as f32, // 执行语句
            b[0] * image.width() as f32, // 执行语句
            b[1] * image.height() as f32, // 执行语句
            color, // 传入或列举 color
        ); // 执行语句
    } // 结束代码块
} // 结束代码块

fn draw_rect(image: &mut RgbImage, x1: f32, y1: f32, x2: f32, y2: f32, color: Rgb<u8>) { // 定义函数 draw_rect
    draw_line(image, x1, y1, x2, y1, color); // 调用 draw_line
    draw_line(image, x2, y1, x2, y2, color); // 调用 draw_line
    draw_line(image, x2, y2, x1, y2, color); // 调用 draw_line
    draw_line(image, x1, y2, x1, y1, color); // 调用 draw_line
} // 结束代码块

fn draw_line(image: &mut RgbImage, x1: f32, y1: f32, x2: f32, y2: f32, color: Rgb<u8>) { // 定义函数 draw_line
    let dx = x2 - x1; // 绑定变量 dx
    let dy = y2 - y1; // 绑定变量 dy
    let steps = dx.abs().max(dy.abs()).ceil().max(1.0) as i32; // 绑定变量 steps
    let width = image.width() as i32; // 绑定变量 width
    let height = image.height() as i32; // 绑定变量 height
    for i in 0..=steps { // 遍历循环
        let t = i as f32 / steps as f32; // 绑定变量 t
        let x = (x1 + dx * t).round() as i32; // 绑定变量 x
        let y = (y1 + dy * t).round() as i32; // 绑定变量 y
        for oy in -1..=1 { // 遍历循环
            let py = y + oy; // 绑定变量 py
            if !(0..height).contains(&py) { // 条件判断
                continue; // 跳过本轮继续循环
            } // 结束代码块
            for ox in -1..=1 { // 遍历循环
                let px = x + ox; // 绑定变量 px
                if (0..width).contains(&px) { // 条件判断
                    image.put_pixel(px as u32, py as u32, color); // 执行语句
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

pub fn encode_jpeg(image: &RgbImage, quality: u8) -> Result<Vec<u8>> { // 定义公开函数 encode_jpeg
    let mut buffer = Vec::new(); // 声明可变变量 buffer
    let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buffer, quality); // 声明可变变量 encoder
    encoder.encode_image(image)?; // 错误向上传播
    Ok(buffer) // 返回成功结果
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*
    use std::sync::Arc; // 引入模块 std::sync::Arc

    #[test] // 单元测试用例标记
    fn downscales_preview_before_encoding() { // 定义函数 downscales_preview_before_encoding
        let frame = Frame { // 绑定变量 frame
            width: 1280, // 字段/参数 width
            height: 720, // 字段/参数 height
            rgb: Arc::new(vec![20u8; 1280 * 720 * 3]), // 字段/参数 rgb
            seq: 1, // 字段/参数 seq
            captured_at: std::time::Instant::now(), // 字段/参数 captured_at
        }; // 结束代码块
        let image = render_overlay(&frame, &[], &[], false, 640).unwrap(); // 绑定变量 image
        assert_eq!(image.width(), 640); // 断言校验结果
        assert_eq!(image.height(), 360); // 断言校验结果
    } // 结束代码块
} // 结束代码块
