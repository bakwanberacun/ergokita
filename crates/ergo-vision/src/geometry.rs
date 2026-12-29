use ergo_core::Deg;
use serde::{Deserialize, Serialize};

use crate::error::VisionError;

const EPS: f64 = 1e-9;

/// Arah hadap subjek pada foto tampak samping.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Facing {
    /// Subjek menghadap ke kanan (+1).
    Right,
    /// Subjek menghadap ke kiri (-1).
    Left,
}

impl Facing {
    pub fn sign(self) -> f64 {
        match self {
            Self::Right => 1.0,
            Self::Left => -1.0,
        }
    }

    pub fn flip(self) -> Self {
        match self {
            Self::Right => Self::Left,
            Self::Left => Self::Right,
        }
    }

    pub fn label_id(self) -> &'static str {
        match self {
            Self::Right => "Menghadap Kanan (+1)",
            Self::Left => "Menghadap Kiri (-1)",
        }
    }
}

/// Titik 2D pada koordinat piksel gambar (sumbu y mengarah ke bawah).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point2D {
    pub x: f64,
    pub y: f64,
}

impl Point2D {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }

    pub fn mirror_x(self, image_width: f64) -> Self {
        Self {
            x: image_width - self.x,
            y: self.y,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Vec2 {
    x: f64,
    y: f64,
}

impl Vec2 {
    fn from_points(from: Point2D, to: Point2D) -> Self {
        Self {
            x: to.x - from.x,
            y: to.y - from.y,
        }
    }

    fn dot(self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y
    }

    fn len(self) -> f64 {
        self.x.hypot(self.y)
    }

    fn normalized(self, segment: &'static str) -> Result<Self, VisionError> {
        let len = self.len();
        if !len.is_finite() || len <= EPS {
            return Err(VisionError::ZeroLengthVector { segment });
        }
        Ok(Self {
            x: self.x / len,
            y: self.y / len,
        })
    }
}

/// Identitas 8 titik landmark standar tampak samping.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LandmarkId {
    Ear,
    Shoulder,
    Elbow,
    Wrist,
    Hand,
    Hip,
    Knee,
    Ankle,
}

impl LandmarkId {
    pub const ALL: [Self; 8] = [
        Self::Ear,
        Self::Shoulder,
        Self::Elbow,
        Self::Wrist,
        Self::Hand,
        Self::Hip,
        Self::Knee,
        Self::Ankle,
    ];

    pub fn db_key(self) -> &'static str {
        match self {
            Self::Ear => "ear",
            Self::Shoulder => "shoulder",
            Self::Elbow => "elbow",
            Self::Wrist => "wrist",
            Self::Hand => "hand",
            Self::Hip => "hip",
            Self::Knee => "knee",
            Self::Ankle => "ankle",
        }
    }

    pub fn label_id(self) -> &'static str {
        match self {
            Self::Ear => "Telinga",
            Self::Shoulder => "Bahu",
            Self::Elbow => "Siku",
            Self::Wrist => "Pergelangan",
            Self::Hand => "Telapak/Ujung Tangan",
            Self::Hip => "Pinggul",
            Self::Knee => "Lutut",
            Self::Ankle => "Pergelangan Kaki",
        }
    }
}

/// Satu titik landmark beserta confidence & status verifikasi pengguna.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LandmarkPoint {
    pub pos: Point2D,
    /// Skor keyakinan deteksi (0.0..=1.0). Penempatan manual bernilai 1.0.
    pub confidence: f64,
    pub edited_by_user: bool,
    pub confirmed: bool,
}

impl LandmarkPoint {
    pub fn manual(x: f64, y: f64) -> Self {
        Self {
            pos: Point2D::new(x, y),
            confidence: 1.0,
            edited_by_user: false,
            confirmed: true,
        }
    }

    pub fn detected(x: f64, y: f64, confidence: f64, min_confidence: f64) -> Self {
        let clamped = confidence.clamp(0.0, 1.0);
        Self {
            pos: Point2D::new(x, y),
            confidence: clamped,
            edited_by_user: false,
            confirmed: clamped >= min_confidence,
        }
    }

    pub fn needs_confirmation(self, min_confidence: f64) -> bool {
        self.confidence < min_confidence && !self.confirmed
    }
}

/// Set lengkap 8 landmark tampak samping untuk pengukuran sudut postur.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PostureLandmarks {
    pub ear: LandmarkPoint,
    pub shoulder: LandmarkPoint,
    pub elbow: LandmarkPoint,
    pub wrist: LandmarkPoint,
    pub hand: LandmarkPoint,
    pub hip: LandmarkPoint,
    pub knee: LandmarkPoint,
    pub ankle: LandmarkPoint,
}

impl PostureLandmarks {
    /// Buat template postur berdiri netral di tengah gambar sesuai arah hadap.
    pub fn default_for_image(width: f64, height: f64, facing: Facing) -> Self {
        let cx = width * 0.5;
        let f = facing.sign();
        let unit = width.min(height) * 0.08;

        Self {
            ear: LandmarkPoint::manual(cx, height * 0.20),
            shoulder: LandmarkPoint::manual(cx, height * 0.30),
            elbow: LandmarkPoint::manual(cx + f * unit * 0.25, height * 0.46),
            wrist: LandmarkPoint::manual(cx + f * unit * 1.45, height * 0.48),
            hand: LandmarkPoint::manual(cx + f * unit * 2.15, height * 0.48),
            hip: LandmarkPoint::manual(cx, height * 0.56),
            knee: LandmarkPoint::manual(cx + f * unit * 0.10, height * 0.75),
            ankle: LandmarkPoint::manual(cx, height * 0.92),
        }
    }

    pub fn get(&self, id: LandmarkId) -> LandmarkPoint {
        match id {
            LandmarkId::Ear => self.ear,
            LandmarkId::Shoulder => self.shoulder,
            LandmarkId::Elbow => self.elbow,
            LandmarkId::Wrist => self.wrist,
            LandmarkId::Hand => self.hand,
            LandmarkId::Hip => self.hip,
            LandmarkId::Knee => self.knee,
            LandmarkId::Ankle => self.ankle,
        }
    }

    pub fn get_mut(&mut self, id: LandmarkId) -> &mut LandmarkPoint {
        match id {
            LandmarkId::Ear => &mut self.ear,
            LandmarkId::Shoulder => &mut self.shoulder,
            LandmarkId::Elbow => &mut self.elbow,
            LandmarkId::Wrist => &mut self.wrist,
            LandmarkId::Hand => &mut self.hand,
            LandmarkId::Hip => &mut self.hip,
            LandmarkId::Knee => &mut self.knee,
            LandmarkId::Ankle => &mut self.ankle,
        }
    }

    pub fn all_entries(&self) -> [(LandmarkId, LandmarkPoint); 8] {
        [
            (LandmarkId::Ear, self.ear),
            (LandmarkId::Shoulder, self.shoulder),
            (LandmarkId::Elbow, self.elbow),
            (LandmarkId::Wrist, self.wrist),
            (LandmarkId::Hand, self.hand),
            (LandmarkId::Hip, self.hip),
            (LandmarkId::Knee, self.knee),
            (LandmarkId::Ankle, self.ankle),
        ]
    }

    /// Cerminkan seluruh titik secara horizontal pada gambar selebar `image_width`.
    pub fn mirror_horizontal(&self, image_width: f64) -> Self {
        let mut out = *self;
        for id in LandmarkId::ALL {
            let p = out.get_mut(id);
            p.pos = p.pos.mirror_x(image_width);
        }
        out
    }

    /// Daftar landmark ber-confidence rendah yang belum dikonfirmasi pengguna.
    pub fn unconfirmed_low_confidence(&self, min_confidence: f64) -> Vec<LandmarkId> {
        self.all_entries()
            .into_iter()
            .filter_map(|(id, lm)| lm.needs_confirmation(min_confidence).then_some(id))
            .collect()
    }
}

/// Hasil pengukuran sudut 2D dalam derajat (`Deg`).
/// Positif = fleksi (ke depan), negatif = ekstensi (ke belakang).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MeasuredAngles {
    pub trunk_deg: Deg,
    pub neck_deg: Deg,
    pub upper_arm_deg: Deg,
    pub elbow_deg: Deg,
    pub wrist_deg: Deg,
    pub knee_deg: Deg,
}

fn ensure_finite(id: LandmarkId, pos: Point2D) -> Result<(), VisionError> {
    if !pos.is_finite() {
        return Err(VisionError::NonFiniteCoordinate {
            landmark: id.label_id(),
        });
    }
    Ok(())
}

/// Hitung offset kalibrasi netral leher (derajat) sehingga postur saat ini terbaca 0°.
pub fn compute_neck_neutral_offset(
    landmarks: &PostureLandmarks,
    facing: Facing,
) -> Result<f64, VisionError> {
    ensure_finite(LandmarkId::Hip, landmarks.hip.pos)?;
    ensure_finite(LandmarkId::Shoulder, landmarks.shoulder.pos)?;
    ensure_finite(LandmarkId::Ear, landmarks.ear.pos)?;

    let up = Vec2 { x: 0.0, y: -1.0 };
    let fwd = Vec2 {
        x: facing.sign(),
        y: 0.0,
    };

    let t = Vec2::from_points(landmarks.hip.pos, landmarks.shoulder.pos);
    let _ = t.normalized("batang tubuh (pinggul -> bahu)")?;
    let trunk_deg = t.dot(fwd).atan2(t.dot(up)).to_degrees();

    let h = Vec2::from_points(landmarks.shoulder.pos, landmarks.ear.pos);
    let _ = h.normalized("leher (bahu -> telinga)")?;
    let head_abs_deg = h.dot(fwd).atan2(h.dot(up)).to_degrees();

    Ok(head_abs_deg - trunk_deg)
}

/// Hitung sudut 2D semua segmen tubuh dari 8 landmark tampak samping.
pub fn compute_posture_angles(
    landmarks: &PostureLandmarks,
    facing: Facing,
    neck_neutral_offset_deg: f64,
    min_confidence: f64,
) -> Result<MeasuredAngles, VisionError> {
    let unconfirmed = landmarks.unconfirmed_low_confidence(min_confidence);
    if !unconfirmed.is_empty() {
        let names = unconfirmed
            .into_iter()
            .map(LandmarkId::label_id)
            .collect::<Vec<_>>()
            .join(", ");
        return Err(VisionError::UnconfirmedLowConfidence { names });
    }

    for (id, lm) in landmarks.all_entries() {
        ensure_finite(id, lm.pos)?;
    }

    let f = facing.sign();
    let up = Vec2 { x: 0.0, y: -1.0 };
    let fwd = Vec2 { x: f, y: 0.0 };

    // 1. Batang tubuh: t = bahu - pinggul; trunk = atan2(dot(t, fwd), dot(t, up))
    let t = Vec2::from_points(landmarks.hip.pos, landmarks.shoulder.pos);
    let _ = t.normalized("batang tubuh (pinggul -> bahu)")?;
    let trunk_deg = t.dot(fwd).atan2(t.dot(up)).to_degrees();

    // 2. Lengan atas: fwd_t tegak lurus t mengarah ke depan; a = siku - bahu
    let fwd_t = Vec2 {
        x: -f * t.y,
        y: f * t.x,
    };
    let neg_t = Vec2 { x: -t.x, y: -t.y };
    let a = Vec2::from_points(landmarks.shoulder.pos, landmarks.elbow.pos);
    let a_unit = a.normalized("lengan atas (bahu -> siku)")?;
    let upper_arm_deg = a.dot(fwd_t).atan2(a.dot(neg_t)).to_degrees();

    // 3. Leher: h = telinga - bahu; leher = atan2(dot(h, fwd), dot(h, up)) - trunk - offset_netral
    let h = Vec2::from_points(landmarks.shoulder.pos, landmarks.ear.pos);
    let _ = h.normalized("leher (bahu -> telinga)")?;
    let head_abs_deg = h.dot(fwd).atan2(h.dot(up)).to_degrees();
    let neck_deg = head_abs_deg - trunk_deg - neck_neutral_offset_deg;

    // 4. Siku (lengan bawah): acos(dot(norm(a), norm(pergelangan - siku)))
    let forearm = Vec2::from_points(landmarks.elbow.pos, landmarks.wrist.pos);
    let forearm_unit = forearm.normalized("lengan bawah (siku -> pergelangan)")?;
    let elbow_cos = a_unit.dot(forearm_unit).clamp(-1.0, 1.0);
    let elbow_deg = elbow_cos.acos().to_degrees();

    // 5. Pergelangan: antara lengan bawah dan telapak tangan (bertanda, invarian cermin)
    let hand_vec = Vec2::from_points(landmarks.wrist.pos, landmarks.hand.pos);
    let _ = hand_vec.normalized("telapak tangan (pergelangan -> tangan)")?;
    let fwd_forearm = Vec2 {
        x: -f * forearm.y,
        y: f * forearm.x,
    };
    let wrist_deg = hand_vec
        .dot(fwd_forearm)
        .atan2(hand_vec.dot(forearm))
        .to_degrees();

    // 6. Lutut: acos(dot(norm(lutut - pinggul), norm(kaki - lutut)))
    let thigh = Vec2::from_points(landmarks.hip.pos, landmarks.knee.pos);
    let shank = Vec2::from_points(landmarks.knee.pos, landmarks.ankle.pos);
    let thigh_unit = thigh.normalized("paha (pinggul -> lutut)")?;
    let shank_unit = shank.normalized("betis (lutut -> pergelangan kaki)")?;
    let knee_cos = thigh_unit.dot(shank_unit).clamp(-1.0, 1.0);
    let knee_deg = knee_cos.acos().to_degrees();

    Ok(MeasuredAngles {
        trunk_deg: Deg(trunk_deg),
        neck_deg: Deg(neck_deg),
        upper_arm_deg: Deg(upper_arm_deg),
        elbow_deg: Deg(elbow_deg),
        wrist_deg: Deg(wrist_deg),
        knee_deg: Deg(knee_deg),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_bent_posture() -> PostureLandmarks {
        // Subjek menghadap kanan pada gambar 800x600
        PostureLandmarks {
            hip: LandmarkPoint::manual(350.0, 360.0),
            shoulder: LandmarkPoint::manual(410.0, 220.0), // fleksi tubuh ke depan
            ear: LandmarkPoint::manual(445.0, 150.0),      // fleksi leher
            elbow: LandmarkPoint::manual(460.0, 310.0),    // lengan atas ke depan
            wrist: LandmarkPoint::manual(540.0, 330.0),    // siku menekuk
            hand: LandmarkPoint::manual(585.0, 315.0),     // pergelangan sedikit ekstensi
            knee: LandmarkPoint::manual(385.0, 470.0),     // lutut menekuk
            ankle: LandmarkPoint::manual(355.0, 565.0),
        }
    }

    #[test]
    fn mirrored_photo_with_flipped_facing_gives_identical_angles() {
        let width = 800.0;
        let lm_right = sample_bent_posture();
        let lm_left = lm_right.mirror_horizontal(width);

        let a_right =
            compute_posture_angles(&lm_right, Facing::Right, 5.0, 0.7).expect("sudut kanan valid");
        let a_left =
            compute_posture_angles(&lm_left, Facing::Left, 5.0, 0.7).expect("sudut kiri valid");

        let tol = 1e-9;
        assert!((a_right.trunk_deg.0 - a_left.trunk_deg.0).abs() < tol);
        assert!((a_right.neck_deg.0 - a_left.neck_deg.0).abs() < tol);
        assert!((a_right.upper_arm_deg.0 - a_left.upper_arm_deg.0).abs() < tol);
        assert!((a_right.elbow_deg.0 - a_left.elbow_deg.0).abs() < tol);
        assert!((a_right.wrist_deg.0 - a_left.wrist_deg.0).abs() < tol);
        assert!((a_right.knee_deg.0 - a_left.knee_deg.0).abs() < tol);
    }

    #[test]
    fn upright_neutral_posture_yields_zero_angles() {
        let lm = PostureLandmarks {
            ear: LandmarkPoint::manual(200.0, 100.0),
            shoulder: LandmarkPoint::manual(200.0, 180.0),
            elbow: LandmarkPoint::manual(200.0, 280.0),
            wrist: LandmarkPoint::manual(200.0, 380.0),
            hand: LandmarkPoint::manual(200.0, 430.0),
            hip: LandmarkPoint::manual(200.0, 330.0),
            knee: LandmarkPoint::manual(200.0, 450.0),
            ankle: LandmarkPoint::manual(200.0, 570.0),
        };
        let ang = compute_posture_angles(&lm, Facing::Right, 0.0, 0.7).expect("netral valid");
        assert!(ang.trunk_deg.0.abs() < 1e-9);
        assert!(ang.neck_deg.0.abs() < 1e-9);
        assert!(ang.upper_arm_deg.0.abs() < 1e-9);
        assert!(ang.elbow_deg.0.abs() < 1e-9);
        assert!(ang.wrist_deg.0.abs() < 1e-9);
        assert!(ang.knee_deg.0.abs() < 1e-9);
    }

    #[test]
    fn flexion_is_positive_and_extension_is_negative() {
        // Menghadap kanan: bahu di kanan pinggul => fleksi (+)
        let mut lm = sample_bent_posture();
        let ang_flex = compute_posture_angles(&lm, Facing::Right, 0.0, 0.7).expect("valid");
        assert!(ang_flex.trunk_deg.0 > 0.0);

        // Bahu di belakang pinggul => ekstensi (-)
        lm.shoulder = LandmarkPoint::manual(310.0, 220.0);
        let ang_ext = compute_posture_angles(&lm, Facing::Right, 0.0, 0.7).expect("valid");
        assert!(ang_ext.trunk_deg.0 < 0.0);
    }

    #[test]
    fn zero_length_vector_is_rejected() {
        let mut lm = sample_bent_posture();
        lm.shoulder.pos = lm.hip.pos;
        let err = compute_posture_angles(&lm, Facing::Right, 0.0, 0.7)
            .expect_err("harus menolak vektor nol");
        assert!(matches!(err, VisionError::ZeroLengthVector { .. }));
    }

    #[test]
    fn low_confidence_landmark_requires_confirmation() {
        let mut lm = sample_bent_posture();
        lm.wrist = LandmarkPoint::detected(540.0, 330.0, 0.45, 0.7);
        let err = compute_posture_angles(&lm, Facing::Right, 0.0, 0.7)
            .expect_err("wajib konfirmasi dulu");
        assert!(matches!(err, VisionError::UnconfirmedLowConfidence { .. }));

        lm.wrist.confirmed = true;
        assert!(compute_posture_angles(&lm, Facing::Right, 0.0, 0.7).is_ok());
    }

    #[test]
    fn neck_neutral_calibration_zeros_current_neck_angle() {
        let lm = sample_bent_posture();
        let offset = compute_neck_neutral_offset(&lm, Facing::Right).expect("offset valid");
        let ang = compute_posture_angles(&lm, Facing::Right, offset, 0.7).expect("sudut valid");
        assert!(ang.neck_deg.0.abs() < 1e-9);
    }
}
