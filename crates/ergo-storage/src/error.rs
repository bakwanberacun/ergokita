use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("Kesalahan basis data SQLite: {0}")]
    Sqlite(#[from] rusqlite::Error),

    #[error("Data input tidak valid: {0}")]
    Validation(String),

    #[error("Data tidak ditemukan: {0}")]
    NotFound(String),
}
