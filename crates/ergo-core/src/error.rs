use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Error)]
pub enum ErgoError {
    #[error("Input tidak valid pada '{field}': {reason}")]
    InvalidInput { field: String, reason: String },

    #[error("Vektor panjang nol tidak dapat dihitung sudutnya pada '{context}'")]
    ZeroLengthVector { context: String },

    #[error("Indeks tabel di luar batas pada '{table}': {detail}")]
    TableOutOfBounds { table: String, detail: String },
}

impl ErgoError {
    pub fn invalid(field: impl Into<String>, reason: impl Into<String>) -> Self {
        Self::InvalidInput {
            field: field.into(),
            reason: reason.into(),
        }
    }

    pub fn zero_vec(context: impl Into<String>) -> Self {
        Self::ZeroLengthVector {
            context: context.into(),
        }
    }

    pub fn out_of_bounds(table: impl Into<String>, detail: impl Into<String>) -> Self {
        Self::TableOutOfBounds {
            table: table.into(),
            detail: detail.into(),
        }
    }
}
