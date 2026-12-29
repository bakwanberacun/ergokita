use serde::{Deserialize, Serialize};

use crate::blur::FaceBlurConfig;
use crate::error::VisionError;
use crate::geometry::{
    compute_neck_neutral_offset, compute_posture_angles, Facing, LandmarkId, MeasuredAngles,
    Point2D, PostureLandmarks,
};

const MAX_HISTORY: usize = 100;
pub const DEFAULT_MIN_CONFIDENCE: f64 = 0.70;

/// Snapshot status editor untuk fitur Undo/Redo.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct EditorSnapshot {
    pub landmarks: PostureLandmarks,
    pub facing: Facing,
    pub neck_neutral_offset_deg: f64,
    pub face_blur: FaceBlurConfig,
}

/// State murni (tanpa UI) untuk sesi pengukuran sudut dari foto.
#[derive(Debug, Clone)]
pub struct PhotoSession {
    pub image_width: f64,
    pub image_height: f64,
    pub min_confidence: f64,
    pub current: EditorSnapshot,
    undo_stack: Vec<EditorSnapshot>,
    redo_stack: Vec<EditorSnapshot>,
}

impl PhotoSession {
    pub fn new(width: u32, height: u32) -> Self {
        let w = f64::from(width.max(1));
        let h = f64::from(height.max(1));
        let facing = Facing::Right;
        let landmarks = PostureLandmarks::default_for_image(w, h, facing);
        let face_blur = FaceBlurConfig::default_from_landmarks(&landmarks, facing, w, h);
        Self {
            image_width: w,
            image_height: h,
            min_confidence: DEFAULT_MIN_CONFIDENCE,
            current: EditorSnapshot {
                landmarks,
                facing,
                neck_neutral_offset_deg: 0.0,
                face_blur,
            },
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    pub fn snapshot(&self) -> EditorSnapshot {
        self.current
    }

    /// Catat snapshot sebelum perubahan selesai dilakukan (misalnya selesai menyeret titik).
    pub fn push_undo_snapshot(&mut self, before: EditorSnapshot) {
        if self.current == before {
            return;
        }
        if self.undo_stack.len() >= MAX_HISTORY {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(before);
        self.redo_stack.clear();
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub fn undo(&mut self) -> bool {
        if let Some(prev) = self.undo_stack.pop() {
            self.redo_stack.push(self.current);
            self.current = prev;
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self) -> bool {
        if let Some(next) = self.redo_stack.pop() {
            self.undo_stack.push(self.current);
            self.current = next;
            true
        } else {
            false
        }
    }

    /// Ubah arah hadap subjek dan otomatis balik titik yang belum pernah digeser manual.
    pub fn set_facing(&mut self, facing: Facing) {
        if self.current.facing == facing {
            return;
        }
        let before = self.current;
        self.current.facing = facing;

        let any_edited = self
            .current
            .landmarks
            .all_entries()
            .iter()
            .any(|(_, lm)| lm.edited_by_user);

        if !any_edited {
            // Belum ada titik yang digeser manual: langsung balik seluruh template sesuai arah hadap baru.
            self.current.landmarks =
                PostureLandmarks::default_for_image(self.image_width, self.image_height, facing);
            self.current.face_blur.center = FaceBlurConfig::default_from_landmarks(
                &self.current.landmarks,
                facing,
                self.image_width,
                self.image_height,
            )
            .center;
        } else {
            // Jika sebagian titik sudah ditempatkan manual, pertahankan titik tersebut
            // dan balik hanya titik yang masih bawaan terhadap sumbu bahu/pinggul.
            let arm_axis_x = self.current.landmarks.shoulder.pos.x;
            for id in [
                LandmarkId::Ear,
                LandmarkId::Elbow,
                LandmarkId::Wrist,
                LandmarkId::Hand,
            ] {
                let lm = self.current.landmarks.get_mut(id);
                if !lm.edited_by_user {
                    lm.pos.x = (2.0 * arm_axis_x - lm.pos.x).clamp(0.0, self.image_width);
                }
            }
            let leg_axis_x = self.current.landmarks.hip.pos.x;
            for id in [LandmarkId::Knee, LandmarkId::Ankle] {
                let lm = self.current.landmarks.get_mut(id);
                if !lm.edited_by_user {
                    lm.pos.x = (2.0 * leg_axis_x - lm.pos.x).clamp(0.0, self.image_width);
                }
            }
        }

        self.push_undo_snapshot(before);
    }

    /// Balik seluruh rangka kiri-kanan terhadap sumbu pinggul (termasuk titik yang sudah digeser).
    pub fn mirror_landmarks_in_place(&mut self) {
        let before = self.current;
        let axis_x = self.current.landmarks.hip.pos.x;
        for id in LandmarkId::ALL {
            let lm = self.current.landmarks.get_mut(id);
            lm.pos.x = (2.0 * axis_x - lm.pos.x).clamp(0.0, self.image_width);
        }
        self.current.face_blur.center.x =
            (2.0 * axis_x - self.current.face_blur.center.x).clamp(0.0, self.image_width);
        self.push_undo_snapshot(before);
    }

    pub fn set_landmark_pos_live(&mut self, id: LandmarkId, pos: Point2D) {
        let clamped = Point2D::new(
            pos.x.clamp(0.0, self.image_width),
            pos.y.clamp(0.0, self.image_height),
        );
        let lm = self.current.landmarks.get_mut(id);
        lm.pos = clamped;
        lm.edited_by_user = true;
        lm.confirmed = true;
        lm.confidence = 1.0;
    }

    pub fn confirm_landmark(&mut self, id: LandmarkId) {
        let before = self.current;
        self.current.landmarks.get_mut(id).confirmed = true;
        self.push_undo_snapshot(before);
    }

    pub fn confirm_all_landmarks(&mut self) {
        let before = self.current;
        for id in LandmarkId::ALL {
            self.current.landmarks.get_mut(id).confirmed = true;
        }
        self.push_undo_snapshot(before);
    }

    pub fn reset_landmarks(&mut self) {
        let before = self.current;
        self.current.landmarks = PostureLandmarks::default_for_image(
            self.image_width,
            self.image_height,
            self.current.facing,
        );
        self.current.neck_neutral_offset_deg = 0.0;
        self.push_undo_snapshot(before);
    }

    pub fn calibrate_neutral_neck(&mut self) -> Result<f64, VisionError> {
        let offset = compute_neck_neutral_offset(&self.current.landmarks, self.current.facing)?;
        let before = self.current;
        self.current.neck_neutral_offset_deg = offset;
        self.push_undo_snapshot(before);
        Ok(offset)
    }

    pub fn unconfirmed_low_confidence(&self) -> Vec<LandmarkId> {
        self.current
            .landmarks
            .unconfirmed_low_confidence(self.min_confidence)
    }

    pub fn measure(&self) -> Result<MeasuredAngles, VisionError> {
        compute_posture_angles(
            &self.current.landmarks,
            self.current.facing,
            self.current.neck_neutral_offset_deg,
            self.min_confidence,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn undo_and_redo_restore_landmark_positions() {
        let mut session = PhotoSession::new(800, 600);
        let orig = session.current.landmarks.shoulder.pos;

        let before = session.snapshot();
        session.set_landmark_pos_live(LandmarkId::Shoulder, Point2D::new(450.0, 200.0));
        session.push_undo_snapshot(before);

        assert!(session.can_undo());
        assert!(!session.can_redo());
        assert_eq!(
            session.current.landmarks.shoulder.pos,
            Point2D::new(450.0, 200.0)
        );

        assert!(session.undo());
        assert_eq!(session.current.landmarks.shoulder.pos, orig);
        assert!(session.can_redo());

        assert!(session.redo());
        assert_eq!(
            session.current.landmarks.shoulder.pos,
            Point2D::new(450.0, 200.0)
        );
    }

    #[test]
    fn switching_facing_to_left_flips_unedited_arm_forward() {
        let mut session = PhotoSession::new(800, 600);
        session.set_facing(Facing::Left);

        let lm = session.current.landmarks;
        assert!(lm.elbow.pos.x < lm.shoulder.pos.x);
        assert!(lm.wrist.pos.x < lm.elbow.pos.x);
        assert!(lm.hand.pos.x < lm.wrist.pos.x);

        let ang = session.measure().expect("sudut harus valid");
        assert!(ang.upper_arm_deg.0 > 0.0);
    }

    #[test]
    fn switching_facing_preserves_manually_edited_landmarks() {
        let mut session = PhotoSession::new(800, 600);
        let custom_wrist = Point2D::new(260.0, 310.0);
        session.set_landmark_pos_live(LandmarkId::Wrist, custom_wrist);

        session.set_facing(Facing::Left);
        assert_eq!(session.current.landmarks.wrist.pos, custom_wrist);
    }
}
