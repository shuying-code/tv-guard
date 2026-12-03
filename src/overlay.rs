use crate::camera::Frame;
use crate::state::TrackView;
use anyhow::Result;
use image::{Rgb, RgbImage};

pub fn render_overlay(
    frame: &Frame,
    polygon: &[[f32; 2]],
    tracks: &[TrackView],
    active: bool,
) -> Result<RgbImage> {
    let mut image = frame.to_rgb_image()?;
    let zone_color = if active {
        Rgb([255, 70, 70])
    } else {
        Rgb([80, 220, 140])
    };
    draw_polygon(&mut image, polygon, zone_color);
    for track in tracks {
        let [x1, y1, x2, y2] = track.bbox;
        let color = if track.in_zone {
            Rgb([255, 80, 60])
        } else {
            Rgb([255, 210, 70])
        };
        draw_rect(&mut image, x1, y1, x2, y2, color);
    }
    Ok(image)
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
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let x = (x1 + dx * t).round() as i32;
        let y = (y1 + dy * t).round() as i32;
        for oy in -1..=1 {
            for ox in -1..=1 {
                let px = x + ox;
                let py = y + oy;
                if px >= 0 && py >= 0 && px < image.width() as i32 && py < image.height() as i32 {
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
