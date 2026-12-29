pub mod annotate;
pub mod blur;
pub mod editor;
pub mod error;
pub mod geometry;

pub use annotate::{export_annotated_image, render_annotated_image};
pub use blur::{apply_face_blur, FaceBlurConfig};
pub use editor::{EditorSnapshot, PhotoSession, DEFAULT_MIN_CONFIDENCE};
pub use error::VisionError;
pub use geometry::{
    compute_neck_neutral_offset, compute_posture_angles, Facing, LandmarkId, LandmarkPoint,
    MeasuredAngles, Point2D, PostureLandmarks,
};
