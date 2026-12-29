use thiserror::Error;

#[derive(Debug, Error)]
pub enum VisionError {
    #[error("Vektor segmen '{segment}' panjangnya nol (titik awal dan akhir berimpit)")]
    ZeroLengthVector { segment: &'static str },

    #[error("Koordinat titik tidak valid (NaN atau tak hingga) pada '{landmark}'")]
    NonFiniteCoordinate { landmark: &'static str },

    #[error("Masih ada landmark dengan confidence rendah yang belum dikonfirmasi: {names}")]
    UnconfirmedLowConfidence { names: String },

    #[error("Gagal memuat atau menyimpan gambar: {0}")]
    Image(#[from] image::ImageError),

    #[error("Kesalahan I/O gambar: {0}")]
    Io(#[from] std::io::Error),
}
