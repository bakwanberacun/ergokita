use image::{Rgba, RgbaImage};
use serde::{Deserialize, Serialize};

use crate::geometry::{Facing, Point2D, PostureLandmarks};

/// Konfigurasi area blur wajah (lingkaran) dalam koordinat piksel gambar.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FaceBlurConfig {
    pub enabled: bool,
    pub center: Point2D,
    pub radius_px: f64,
    /// Radius kernel blur per pass (piksel). Semakin besar semakin buram.
    pub blur_kernel: u32,
}

impl FaceBlurConfig {
    /// Estimasi posisi awal lingkaran blur di sekitar wajah berdasarkan landmark telinga.
    pub fn default_from_landmarks(
        landmarks: &PostureLandmarks,
        facing: Facing,
        image_width: f64,
        image_height: f64,
    ) -> Self {
        let radius = (image_width.min(image_height) * 0.085).clamp(18.0, 140.0);
        let cx = (landmarks.ear.pos.x + facing.sign() * radius * 0.35).clamp(0.0, image_width);
        let cy = landmarks.ear.pos.y.clamp(0.0, image_height);
        Self {
            enabled: false,
            center: Point2D::new(cx, cy),
            radius_px: radius,
            blur_kernel: 12,
        }
    }
}

/// Terapkan 3-pass separable box blur hanya di dalam area lingkaran wajah.
pub fn apply_face_blur(img: &mut RgbaImage, config: &FaceBlurConfig) {
    if !config.enabled || config.radius_px <= 1.0 || img.width() == 0 || img.height() == 0 {
        return;
    }

    let w = img.width() as i64;
    let h = img.height() as i64;
    let r = config.radius_px;
    let k = config.blur_kernel.clamp(2, 24) as i64;

    let x0 = ((config.center.x - r).floor() as i64).clamp(0, w - 1);
    let y0 = ((config.center.y - r).floor() as i64).clamp(0, h - 1);
    let x1 = ((config.center.x + r).ceil() as i64).clamp(0, w - 1);
    let y1 = ((config.center.y + r).ceil() as i64).clamp(0, h - 1);
    if x1 <= x0 || y1 <= y0 {
        return;
    }

    let rw = (x1 - x0 + 1) as usize;
    let rh = (y1 - y0 + 1) as usize;

    let mut src = vec![0u8; rw * rh * 4];
    for ry in 0..rh {
        for rx in 0..rw {
            let p = img.get_pixel((x0 as usize + rx) as u32, (y0 as usize + ry) as u32);
            let idx = (ry * rw + rx) * 4;
            src[idx..idx + 4].copy_from_slice(&p.0);
        }
    }

    let mut tmp = vec![0u8; rw * rh * 4];
    for _pass in 0..3 {
        // Horizontal pass
        for ry in 0..rh {
            for rx in 0..rw {
                let mut sum = [0u32; 4];
                let mut count = 0u32;
                let lx0 = (rx as i64 - k).max(0) as usize;
                let lx1 = (rx as i64 + k).min((rw - 1) as i64) as usize;
                for sx in lx0..=lx1 {
                    let idx = (ry * rw + sx) * 4;
                    for c in 0..4 {
                        sum[c] += u32::from(src[idx + c]);
                    }
                    count += 1;
                }
                let out_idx = (ry * rw + rx) * 4;
                for c in 0..4 {
                    tmp[out_idx + c] = (sum[c] / count) as u8;
                }
            }
        }
        // Vertical pass
        for ry in 0..rh {
            for rx in 0..rw {
                let mut sum = [0u32; 4];
                let mut count = 0u32;
                let ly0 = (ry as i64 - k).max(0) as usize;
                let ly1 = (ry as i64 + k).min((rh - 1) as i64) as usize;
                for sy in ly0..=ly1 {
                    let idx = (sy * rw + rx) * 4;
                    for c in 0..4 {
                        sum[c] += u32::from(tmp[idx + c]);
                    }
                    count += 1;
                }
                let out_idx = (ry * rw + rx) * 4;
                for c in 0..4 {
                    src[out_idx + c] = (sum[c] / count) as u8;
                }
            }
        }
    }

    let r_sq = r * r;
    for ry in 0..rh {
        let py = (y0 as usize + ry) as f64;
        let dy = py - config.center.y;
        for rx in 0..rw {
            let px = (x0 as usize + rx) as f64;
            let dx = px - config.center.x;
            if dx * dx + dy * dy <= r_sq {
                let idx = (ry * rw + rx) * 4;
                img.put_pixel(
                    (x0 as usize + rx) as u32,
                    (y0 as usize + ry) as u32,
                    Rgba([src[idx], src[idx + 1], src[idx + 2], src[idx + 3]]),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blur_modifies_inside_circle_and_preserves_outside() {
        let mut img = RgbaImage::new(80, 80);
        for y in 0..80 {
            for x in 0..80 {
                let v = if (x + y) % 2 == 0 { 255 } else { 0 };
                img.put_pixel(x, y, Rgba([v, v, v, 255]));
            }
        }
        let corner_before = *img.get_pixel(2, 2);

        let cfg = FaceBlurConfig {
            enabled: true,
            center: Point2D::new(40.0, 40.0),
            radius_px: 15.0,
            blur_kernel: 6,
        };
        apply_face_blur(&mut img, &cfg);

        // Sudut jauh di luar lingkaran tetap utuh
        assert_eq!(*img.get_pixel(2, 2), corner_before);

        // Titik pusat lingkaran berubah menjadi abu-abu (~127)
        let center_px = img.get_pixel(40, 40).0[0];
        assert!((90..=165).contains(&center_px), "center_px={center_px}");
    }
}
