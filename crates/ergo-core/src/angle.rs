use serde::{Deserialize, Serialize};

use crate::ErgoError;

/// Membulatkan nilai derajat ke 0,1 terdekat dan menormalkan -0.0 menjadi 0.0.
pub fn round_tenth(val: f64) -> f64 {
    let r = (val * 10.0).round() / 10.0;
    if r == 0.0 {
        0.0
    } else {
        r
    }
}

/// Newtype sudut dalam derajat. Positif = fleksi, negatif = ekstensi.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Deg(pub f64);

impl Deg {
    pub fn new(value: f64) -> Result<Self, ErgoError> {
        if !value.is_finite() {
            return Err(ErgoError::invalid("deg", "sudut harus bilangan terhingga"));
        }
        let normalized = if value == 0.0 { 0.0 } else { value };
        Ok(Self(normalized))
    }

    pub fn from_radians(rad: f64) -> Result<Self, ErgoError> {
        if !rad.is_finite() {
            return Err(ErgoError::invalid("rad", "radian harus bilangan terhingga"));
        }
        Self::new(rad.to_degrees())
    }

    pub fn value(self) -> f64 {
        self.0
    }

    pub fn rounded_tenth(self) -> f64 {
        round_tenth(self.0)
    }

    pub fn validate_finite(self, field: &str) -> Result<(), ErgoError> {
        if !self.0.is_finite() {
            return Err(ErgoError::invalid(field, "sudut harus bilangan terhingga"));
        }
        Ok(())
    }

    pub fn validate_range(self, field: &str, min: f64, max: f64) -> Result<(), ErgoError> {
        self.validate_finite(field)?;
        if !(min..=max).contains(&self.0) {
            return Err(ErgoError::invalid(
                field,
                format!("sudut {:.2}° di luar rentang [{min}°, {max}°]", self.0),
            ));
        }
        Ok(())
    }
}

/// Toleransi netral yang dapat dikonfigurasi (konvensi aplikasi).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct NeutralTolerance {
    pub trunk_deg: f64,
    pub wrist_deg: f64,
}

impl Default for NeutralTolerance {
    fn default() -> Self {
        Self {
            trunk_deg: 5.0,
            wrist_deg: 1.0,
        }
    }
}

impl NeutralTolerance {
    pub fn validate(&self) -> Result<(), ErgoError> {
        if !self.trunk_deg.is_finite() || !(0.0..=20.0).contains(&self.trunk_deg) {
            return Err(ErgoError::invalid(
                "tolerance.trunk_deg",
                "harus dalam rentang [0, 20]",
            ));
        }
        if !self.wrist_deg.is_finite() || !(0.0..=15.0).contains(&self.wrist_deg) {
            return Err(ErgoError::invalid(
                "tolerance.wrist_deg",
                "harus dalam rentang [0, 15]",
            ));
        }
        Ok(())
    }
}
