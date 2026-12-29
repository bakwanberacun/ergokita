pub mod angle;
pub mod error;
pub mod geometry;

pub use angle::{round_tenth, Deg, NeutralTolerance};
pub use error::ErgoError;
pub use geometry::{
    elbow_angle, knee_angle, mirror_x, neck_angle, trunk_angle, upper_arm_angle, wrist_angle,
    Facing, Point2D,
};

pub const SCREENING_DISCLAIMER_ID: &str = "Peringatan: Hasil ErgoKita merupakan alat skrining ergonomi, bukan pengganti penilaian ahli ergonomi bersertifikat atau dokter.";

pub trait Method {
    type Input: serde::Serialize + serde::de::DeserializeOwned;
    type Output: serde::Serialize;

    fn validate(input: &Self::Input) -> Result<(), ErgoError>;
    fn evaluate(input: &Self::Input) -> Result<Self::Output, ErgoError>;
}
