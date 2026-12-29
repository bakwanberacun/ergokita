use serde::{Deserialize, Serialize};

use crate::{Deg, ErgoError};

const EPS: f64 = 1e-12;

/// Koordinat piksel 2D dengan sumbu y mengarah ke bawah.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point2D {
    pub x: f64,
    pub y: f64,
}

impl Point2D {
    pub fn new(x: f64, y: f64) -> Result<Self, ErgoError> {
        if !x.is_finite() || !y.is_finite() {
            return Err(ErgoError::invalid("point", "koordinat harus terhingga"));
        }
        Ok(Self { x, y })
    }

    fn validate_finite(self, name: &str) -> Result<(), ErgoError> {
        if !self.x.is_finite() || !self.y.is_finite() {
            return Err(ErgoError::invalid(name, "koordinat harus terhingga"));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Facing {
    Right,
    Left,
}

impl Facing {
    pub fn sign(self) -> f64 {
        match self {
            Self::Right => 1.0,
            Self::Left => -1.0,
        }
    }

    pub fn flipped(self) -> Self {
        match self {
            Self::Right => Self::Left,
            Self::Left => Self::Right,
        }
    }
}

pub fn mirror_x(p: Point2D, image_width: f64) -> Point2D {
    Point2D {
        x: image_width - p.x,
        y: p.y,
    }
}

fn sub(a: Point2D, b: Point2D, ctx: &str) -> Result<(f64, f64), ErgoError> {
    a.validate_finite(ctx)?;
    b.validate_finite(ctx)?;
    let vx = a.x - b.x;
    let vy = a.y - b.y;
    if vx.hypot(vy) <= EPS {
        return Err(ErgoError::zero_vec(ctx));
    }
    Ok((vx, vy))
}

fn dot(a: (f64, f64), b: (f64, f64)) -> f64 {
    a.0 * b.0 + a.1 * b.1
}

fn norm(v: (f64, f64), ctx: &str) -> Result<(f64, f64), ErgoError> {
    let len = v.0.hypot(v.1);
    if len <= EPS {
        return Err(ErgoError::zero_vec(ctx));
    }
    Ok((v.0 / len, v.1 / len))
}

/// Sudut batang tubuh terhadap vertikal ke atas. Positif = fleksi ke depan.
pub fn trunk_angle(hip: Point2D, shoulder: Point2D, facing: Facing) -> Result<Deg, ErgoError> {
    let up = (0.0, -1.0);
    let fwd = (facing.sign(), 0.0);
    let t = sub(shoulder, hip, "batang_tubuh (bahu - pinggul)")?;
    let rad = dot(t, fwd).atan2(dot(t, up));
    Deg::from_radians(rad)
}

/// Sudut lengan atas relatif terhadap sumbu batang tubuh ke bawah (-t). Positif = fleksi ke depan.
pub fn upper_arm_angle(
    hip: Point2D,
    shoulder: Point2D,
    elbow: Point2D,
    facing: Facing,
) -> Result<Deg, ErgoError> {
    let t = sub(shoulder, hip, "batang_tubuh (bahu - pinggul)")?;
    let a = sub(elbow, shoulder, "lengan_atas (siku - bahu)")?;
    // Vektor tegak lurus t yang mengarah ke depan subjek (rotasi 90° ke arah hadap).
    let s = facing.sign();
    let fwd_t = (-s * t.1, s * t.0);
    let down_t = (-t.0, -t.1);
    let rad = dot(a, fwd_t).atan2(dot(a, down_t));
    Deg::from_radians(rad)
}

/// Sudut leher relatif terhadap batang tubuh, dikurangi offset kalibrasi netral.
pub fn neck_angle(
    hip: Point2D,
    shoulder: Point2D,
    ear: Point2D,
    facing: Facing,
    offset_netral: Deg,
) -> Result<Deg, ErgoError> {
    offset_netral.validate_finite("offset_netral")?;
    let trunk = trunk_angle(hip, shoulder, facing)?;
    let up = (0.0, -1.0);
    let fwd = (facing.sign(), 0.0);
    let h = sub(ear, shoulder, "leher (telinga - bahu)")?;
    let head_abs = Deg::from_radians(dot(h, fwd).atan2(dot(h, up)))?;
    Deg::new(head_abs.value() - trunk.value() - offset_netral.value())
}

/// Sudut fleksi siku (0° = lengan lurus).
pub fn elbow_angle(shoulder: Point2D, elbow: Point2D, wrist: Point2D) -> Result<Deg, ErgoError> {
    let a = norm(
        sub(elbow, shoulder, "siku (siku - bahu)")?,
        "siku (siku - bahu)",
    )?;
    let f = norm(
        sub(wrist, elbow, "siku (pergelangan - siku)")?,
        "siku (pergelangan - siku)",
    )?;
    let cos_val = dot(a, f).clamp(-1.0, 1.0);
    Deg::from_radians(cos_val.acos())
}

/// Sudut pergelangan tangan relatif terhadap lengan bawah (0° = segaris).
pub fn wrist_angle(
    elbow: Point2D,
    wrist: Point2D,
    hand_tip: Point2D,
    facing: Facing,
) -> Result<Deg, ErgoError> {
    let f = sub(wrist, elbow, "pergelangan (pergelangan - siku)")?;
    let m = sub(hand_tip, wrist, "pergelangan (ujung_tangan - pergelangan)")?;
    let s = facing.sign();
    let fwd_f = (-s * f.1, s * f.0);
    let rad = dot(m, fwd_f).atan2(dot(m, f));
    Deg::from_radians(rad)
}

/// Sudut fleksi lutut (0° = kaki lurus).
pub fn knee_angle(hip: Point2D, knee: Point2D, ankle: Point2D) -> Result<Deg, ErgoError> {
    let thigh = norm(
        sub(knee, hip, "lutut (lutut - pinggul)")?,
        "lutut (lutut - pinggul)",
    )?;
    let shank = norm(
        sub(ankle, knee, "lutut (pergelangan_kaki - lutut)")?,
        "lutut (pergelangan_kaki - lutut)",
    )?;
    let cos_val = dot(thigh, shank).clamp(-1.0, 1.0);
    Deg::from_radians(cos_val.acos())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_near(a: f64, b: f64, eps: f64) {
        assert!(
            (a - b).abs() < eps,
            "diharapkan {a} mendekati {b} (selisih {})",
            (a - b).abs()
        );
    }

    #[test]
    fn mirrored_photo_produces_identical_angles() {
        let width = 1000.0;
        let hip = Point2D { x: 400.0, y: 500.0 };
        let shoulder = Point2D { x: 440.0, y: 320.0 };
        let ear = Point2D { x: 470.0, y: 240.0 };
        let elbow = Point2D { x: 510.0, y: 420.0 };
        let wrist = Point2D { x: 610.0, y: 400.0 };
        let hand = Point2D { x: 660.0, y: 425.0 };
        let knee = Point2D { x: 430.0, y: 680.0 };
        let ankle = Point2D { x: 390.0, y: 860.0 };
        let offset = Deg(5.0);

        let r_trunk = trunk_angle(hip, shoulder, Facing::Right).expect("valid");
        let l_trunk = trunk_angle(
            mirror_x(hip, width),
            mirror_x(shoulder, width),
            Facing::Right.flipped(),
        )
        .expect("valid");
        assert_near(r_trunk.value(), l_trunk.value(), 1e-9);

        let r_ua = upper_arm_angle(hip, shoulder, elbow, Facing::Right).expect("valid");
        let l_ua = upper_arm_angle(
            mirror_x(hip, width),
            mirror_x(shoulder, width),
            mirror_x(elbow, width),
            Facing::Left,
        )
        .expect("valid");
        assert_near(r_ua.value(), l_ua.value(), 1e-9);

        let r_neck = neck_angle(hip, shoulder, ear, Facing::Right, offset).expect("valid");
        let l_neck = neck_angle(
            mirror_x(hip, width),
            mirror_x(shoulder, width),
            mirror_x(ear, width),
            Facing::Left,
            offset,
        )
        .expect("valid");
        assert_near(r_neck.value(), l_neck.value(), 1e-9);

        let r_elbow = elbow_angle(shoulder, elbow, wrist).expect("valid");
        let l_elbow = elbow_angle(
            mirror_x(shoulder, width),
            mirror_x(elbow, width),
            mirror_x(wrist, width),
        )
        .expect("valid");
        assert_near(r_elbow.value(), l_elbow.value(), 1e-9);

        let r_wrist = wrist_angle(elbow, wrist, hand, Facing::Right).expect("valid");
        let l_wrist = wrist_angle(
            mirror_x(elbow, width),
            mirror_x(wrist, width),
            mirror_x(hand, width),
            Facing::Left,
        )
        .expect("valid");
        assert_near(r_wrist.value(), l_wrist.value(), 1e-9);

        let r_knee = knee_angle(hip, knee, ankle).expect("valid");
        let l_knee = knee_angle(
            mirror_x(hip, width),
            mirror_x(knee, width),
            mirror_x(ankle, width),
        )
        .expect("valid");
        assert_near(r_knee.value(), l_knee.value(), 1e-9);
    }

    #[test]
    fn zero_length_vectors_are_rejected() {
        let p = Point2D { x: 100.0, y: 100.0 };
        let q = Point2D { x: 100.0, y: 200.0 };
        assert!(matches!(
            trunk_angle(p, p, Facing::Right),
            Err(ErgoError::ZeroLengthVector { .. })
        ));
        assert!(matches!(
            elbow_angle(p, q, q),
            Err(ErgoError::ZeroLengthVector { .. })
        ));
        assert!(matches!(
            knee_angle(p, p, q),
            Err(ErgoError::ZeroLengthVector { .. })
        ));
    }

    #[test]
    fn cardinal_angles_are_exact() {
        let hip = Point2D { x: 0.0, y: 100.0 };
        let shoulder = Point2D { x: 0.0, y: 0.0 };
        let elbow_down = Point2D { x: 0.0, y: 100.0 };
        let wrist_fwd = Point2D { x: 100.0, y: 100.0 };

        assert_near(
            trunk_angle(hip, shoulder, Facing::Right)
                .expect("valid")
                .value(),
            0.0,
            1e-9,
        );
        assert_near(
            upper_arm_angle(hip, shoulder, elbow_down, Facing::Right)
                .expect("valid")
                .value(),
            0.0,
            1e-9,
        );
        assert_near(
            elbow_angle(shoulder, elbow_down, wrist_fwd)
                .expect("valid")
                .value(),
            90.0,
            1e-9,
        );
    }
}
