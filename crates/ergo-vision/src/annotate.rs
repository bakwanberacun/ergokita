use std::path::Path;

use image::{Rgba, RgbaImage};

use crate::blur::{apply_face_blur, FaceBlurConfig};
use crate::error::VisionError;
use crate::geometry::{Facing, Point2D, PostureLandmarks};

fn put_pixel_safe(img: &mut RgbaImage, x: i32, y: i32, color: Rgba<u8>) {
    if x >= 0 && y >= 0 {
        let ux = x as u32;
        let uy = y as u32;
        if ux < img.width() && uy < img.height() {
            img.put_pixel(ux, uy, color);
        }
    }
}

fn draw_filled_circle(img: &mut RgbaImage, center: Point2D, radius: i32, color: Rgba<u8>) {
    let cx = center.x.round() as i32;
    let cy = center.y.round() as i32;
    let r2 = radius * radius;
    for dy in -radius..=radius {
        for dx in -radius..=radius {
            if dx * dx + dy * dy <= r2 {
                put_pixel_safe(img, cx + dx, cy + dy, color);
            }
        }
    }
}

fn draw_thick_line(img: &mut RgbaImage, p0: Point2D, p1: Point2D, radius: i32, color: Rgba<u8>) {
    let dx = p1.x - p0.x;
    let dy = p1.y - p0.y;
    let steps = dx.abs().max(dy.abs()).ceil().max(1.0) as usize;
    for i in 0..=steps {
        let t = i as f64 / steps as f64;
        let pt = Point2D::new(p0.x + dx * t, p0.y + dy * t);
        draw_filled_circle(img, pt, radius, color);
    }
}

fn draw_trunk_arc(
    img: &mut RgbaImage,
    hip: Point2D,
    shoulder: Point2D,
    facing: Facing,
    radius: f64,
    color: Rgba<u8>,
) {
    let tx = shoulder.x - hip.x;
    let ty = shoulder.y - hip.y;
    if tx.hypot(ty) < 1e-6 {
        return;
    }
    let f = facing.sign();
    let angle = (tx * f).atan2(-ty);
    let steps = 20usize;
    let mut prev = Point2D::new(hip.x, hip.y - radius);
    for i in 1..=steps {
        let a = angle * (i as f64 / steps as f64);
        let cur = Point2D::new(hip.x + f * a.sin() * radius, hip.y - a.cos() * radius);
        draw_thick_line(img, prev, cur, 1, color);
        prev = cur;
    }
}

/// Hasilkan salinan gambar beranotasi (termasuk blur wajah jika aktif).
pub fn render_annotated_image(
    base: &RgbaImage,
    landmarks: &PostureLandmarks,
    facing: Facing,
    face_blur: &FaceBlurConfig,
    min_confidence: f64,
) -> RgbaImage {
    let mut out = base.clone();
    apply_face_blur(&mut out, face_blur);

    let scale_ref = f64::from(out.width().min(out.height()));
    let line_r = ((scale_ref * 0.0045).round() as i32).clamp(2, 6);
    let dot_r = (line_r + 3).clamp(4, 10);

    // Garis referensi vertikal melalui pinggul
    let col_ref = Rgba([160, 174, 192, 255]);
    let ref_len = scale_ref * 0.30;
    draw_thick_line(
        &mut out,
        Point2D::new(landmarks.hip.pos.x, landmarks.hip.pos.y - ref_len),
        Point2D::new(landmarks.hip.pos.x, landmarks.hip.pos.y + ref_len * 0.5),
        1,
        col_ref,
    );

    // Busur sudut batang tubuh
    draw_trunk_arc(
        &mut out,
        landmarks.hip.pos,
        landmarks.shoulder.pos,
        facing,
        (scale_ref * 0.07).clamp(18.0, 70.0),
        Rgba([250, 204, 21, 255]),
    );

    // Rangka segmen
    let col_leg = Rgba([148, 163, 184, 255]);
    let col_trunk = Rgba([56, 189, 248, 255]);
    let col_neck = Rgba([167, 139, 250, 255]);
    let col_arm = Rgba([52, 211, 153, 255]);
    let col_wrist = Rgba([251, 146, 60, 255]);

    draw_thick_line(
        &mut out,
        landmarks.hip.pos,
        landmarks.knee.pos,
        line_r,
        col_leg,
    );
    draw_thick_line(
        &mut out,
        landmarks.knee.pos,
        landmarks.ankle.pos,
        line_r,
        col_leg,
    );
    draw_thick_line(
        &mut out,
        landmarks.hip.pos,
        landmarks.shoulder.pos,
        line_r + 1,
        col_trunk,
    );
    draw_thick_line(
        &mut out,
        landmarks.shoulder.pos,
        landmarks.ear.pos,
        line_r,
        col_neck,
    );
    draw_thick_line(
        &mut out,
        landmarks.shoulder.pos,
        landmarks.elbow.pos,
        line_r,
        col_arm,
    );
    draw_thick_line(
        &mut out,
        landmarks.elbow.pos,
        landmarks.wrist.pos,
        line_r,
        col_arm,
    );
    draw_thick_line(
        &mut out,
        landmarks.wrist.pos,
        landmarks.hand.pos,
        line_r,
        col_wrist,
    );

    // Titik landmark
    for (_id, lm) in landmarks.all_entries() {
        let outer = if lm.needs_confirmation(min_confidence) {
            Rgba([245, 158, 11, 255])
        } else {
            Rgba([15, 23, 42, 255])
        };
        draw_filled_circle(&mut out, lm.pos, dot_r + 2, outer);
        draw_filled_circle(&mut out, lm.pos, dot_r, Rgba([255, 255, 255, 255]));
    }

    out
}

pub fn export_annotated_image(
    base: &RgbaImage,
    landmarks: &PostureLandmarks,
    facing: Facing,
    face_blur: &FaceBlurConfig,
    min_confidence: f64,
    path: impl AsRef<Path>,
) -> Result<(), VisionError> {
    let rendered = render_annotated_image(base, landmarks, facing, face_blur, min_confidence);
    rendered.save(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_annotated_png_creates_valid_file() {
        let base = RgbaImage::from_pixel(320, 240, Rgba([30, 40, 50, 255]));
        let lm = PostureLandmarks::default_for_image(320.0, 240.0, Facing::Right);
        let blur = FaceBlurConfig::default_from_landmarks(&lm, Facing::Right, 320.0, 240.0);
        let path = std::env::temp_dir().join("ergokita_test_annotated.png");

        export_annotated_image(&base, &lm, Facing::Right, &blur, 0.7, &path)
            .expect("ekspor PNG harus berhasil");
        let meta = std::fs::metadata(&path).expect("file harus ada");
        assert!(meta.len() > 200);
        let _ = std::fs::remove_file(path);
    }
}
