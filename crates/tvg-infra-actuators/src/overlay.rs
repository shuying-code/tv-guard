use anyhow::{Context, Result};
use image::{Rgb, RgbImage};
use tvg_domain::frame::Frame;
use tvg_domain::state::TrackView;

pub fn render_overlay(
    frame: &Frame,
    polygon: &[[f32; 2]],
    tracks: &[TrackView],
    active: bool,
    max_width: u32,
) -> Result<RgbImage> {
    let scale = (max_width as f32 / frame.width.max(1) as f32).min(1.0);
    let mut image = if scale < 0.999 {
        let width = ((frame.width as f32 * scale).round() as u32).max(1);
        let height = ((frame.height as f32 * scale).round() as u32).max(1);
        resize_frame(frame, width, height)
    } else {
        RgbImage::from_raw(frame.width, frame.height, frame.rgb.as_ref().clone())
            .context("帧数据尺寸不匹配")?
    };
    let zone_color = if active {
        Rgb([255, 70, 70])
    } else {
        Rgb([80, 220, 140])
    };
    draw_polygon(&mut image, polygon, zone_color);
    let sx = image.width() as f32 / frame.width.max(1) as f32;
    let sy = image.height() as f32 / frame.height.max(1) as f32;
    for track in tracks {
        let [x1, y1, x2, y2] = track.bbox;
        let color = if track.in_zone {
            Rgb([255, 80, 60])
        } else {
            Rgb([255, 210, 70])
        };
        draw_rect(&mut image, x1 * sx, y1 * sy, x2 * sx, y2 * sy, color);
    }
    Ok(image)
}

fn resize_frame(frame: &Frame, width: u32, height: u32) -> RgbImage {
    let source_width = frame.width.max(1) as usize;
    let source_height = frame.height.max(1) as usize;
    let scale_x = source_width as f32 / width as f32;
    let scale_y = source_height as f32 / height as f32;
    let mut output = RgbImage::new(width, height);
    let mut x0 = Vec::with_capacity(width as usize);
    let mut x1 = Vec::with_capacity(width as usize);
    let mut wx = Vec::with_capacity(width as usize);
    for x in 0..width {
        let source =
            ((x as f32 + 0.5) * scale_x - 0.5).clamp(0.0, source_width.saturating_sub(1) as f32);
        let low = source.floor() as usize;
        x0.push(low * 3);
        x1.push((low + 1).min(source_width - 1) * 3);
        wx.push(source - low as f32);
    }
    let rgb = frame.rgb.as_ref();
    for y in 0..height {
        let source =
            ((y as f32 + 0.5) * scale_y - 0.5).clamp(0.0, source_height.saturating_sub(1) as f32);
        let low = source.floor() as usize;
        let high = (low + 1).min(source_height - 1);
        let wy = source - low as f32;
        let row0 = low * source_width * 3;
        let row1 = high * source_width * 3;
        for x in 0..width as usize {
            let p00 = row0 + x0[x];
            let p01 = row0 + x1[x];
            let p10 = row1 + x0[x];
            let p11 = row1 + x1[x];
            let weight_x = wx[x];
            let top_r = rgb[p00] as f32 + (rgb[p01] as f32 - rgb[p00] as f32) * weight_x;
            let bottom_r = rgb[p10] as f32 + (rgb[p11] as f32 - rgb[p10] as f32) * weight_x;
            let red = (top_r + (bottom_r - top_r) * wy).round() as u8;
            let top_g =
                rgb[p00 + 1] as f32 + (rgb[p01 + 1] as f32 - rgb[p00 + 1] as f32) * weight_x;
            let bottom_g =
                rgb[p10 + 1] as f32 + (rgb[p11 + 1] as f32 - rgb[p10 + 1] as f32) * weight_x;
            let green = (top_g + (bottom_g - top_g) * wy).round() as u8;
            let top_b =
                rgb[p00 + 2] as f32 + (rgb[p01 + 2] as f32 - rgb[p00 + 2] as f32) * weight_x;
            let bottom_b =
                rgb[p10 + 2] as f32 + (rgb[p11 + 2] as f32 - rgb[p10 + 2] as f32) * weight_x;
            let blue = (top_b + (bottom_b - top_b) * wy).round() as u8;
            output.put_pixel(x as u32, y, Rgb([red, green, blue]));
        }
    }
    output
}

fn draw_polygon(image: &mut RgbImage, polygon: &[[f32; 2]], color: Rgb<u8>) {
    if polygon.len() < 2 {
        return;
    }
    for i in 0..polygon.len() {
        let a = polygon[i];
        let b = polygon[(i + 1) % polygon.len()];
        draw_line(
            image,
            a[0] * image.width() as f32,
            a[1] * image.height() as f32,
            b[0] * image.width() as f32,
            b[1] * image.height() as f32,
            color,
        );
    }
}

fn draw_rect(image: &mut RgbImage, x1: f32, y1: f32, x2: f32, y2: f32, color: Rgb<u8>) {
    draw_line(image, x1, y1, x2, y1, color);
    draw_line(image, x2, y1, x2, y2, color);
    draw_line(image, x2, y2, x1, y2, color);
    draw_line(image, x1, y2, x1, y1, color);
}

fn draw_line(image: &mut RgbImage, x1: f32, y1: f32, x2: f32, y2: f32, color: Rgb<u8>) {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let steps = dx.abs().max(dy.abs()).ceil().max(1.0) as i32;
    let width = image.width() as i32;
    let height = image.height() as i32;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let x = (x1 + dx * t).round() as i32;
        let y = (y1 + dy * t).round() as i32;
        for oy in -1..=1 {
            let py = y + oy;
            if !(0..height).contains(&py) {
                continue;
            }
            for ox in -1..=1 {
                let px = x + ox;
                if (0..width).contains(&px) {
                    image.put_pixel(px as u32, py as u32, color);
                }
            }
        }
    }
}

pub fn encode_jpeg(image: &RgbImage, quality: u8) -> Result<Vec<u8>> {
    let mut buffer = Vec::new();
    let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buffer, quality);
    encoder.encode_image(image)?;
    Ok(buffer)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn downscales_preview_before_encoding() {
        let frame = Frame {
            width: 1280,
            height: 720,
            rgb: Arc::new(vec![20u8; 1280 * 720 * 3]),
            seq: 1,
            captured_at: std::time::Instant::now(),
        };
        let image = render_overlay(&frame, &[], &[], false, 640).unwrap();
        assert_eq!(image.width(), 640);
        assert_eq!(image.height(), 360);
    }
}
