use ergo_core::{ErgoError, Method};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum WbgtInput {
    Indoor { tnwb_c: f64, tg_c: f64 },
    Outdoor { tnwb_c: f64, tg_c: f64, ta_c: f64 },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WbgtOutput {
    pub formula: String,
    pub wbgt_c: f64,
}

pub struct Wbgt;

fn validate_temp(field: &str, val: f64) -> Result<(), ErgoError> {
    if !val.is_finite() || !(-50.0..=150.0).contains(&val) {
        return Err(ErgoError::invalid(
            field,
            "suhu harus terhingga dalam rentang [-50, 150] °C",
        ));
    }
    Ok(())
}

impl Method for Wbgt {
    type Input = WbgtInput;
    type Output = WbgtOutput;

    fn validate(input: &Self::Input) -> Result<(), ErgoError> {
        match *input {
            WbgtInput::Indoor { tnwb_c, tg_c } => {
                validate_temp("tnwb_c", tnwb_c)?;
                validate_temp("tg_c", tg_c)?;
            }
            WbgtInput::Outdoor { tnwb_c, tg_c, ta_c } => {
                validate_temp("tnwb_c", tnwb_c)?;
                validate_temp("tg_c", tg_c)?;
                validate_temp("ta_c", ta_c)?;
            }
        }
        Ok(())
    }

    fn evaluate(input: &Self::Input) -> Result<Self::Output, ErgoError> {
        Self::validate(input)?;
        match *input {
            WbgtInput::Indoor { tnwb_c, tg_c } => Ok(WbgtOutput {
                formula: "0.7 * Tnwb + 0.3 * Tg".to_string(),
                wbgt_c: 0.7 * tnwb_c + 0.3 * tg_c,
            }),
            WbgtInput::Outdoor { tnwb_c, tg_c, ta_c } => Ok(WbgtOutput {
                formula: "0.7 * Tnwb + 0.2 * Tg + 0.1 * Ta".to_string(),
                wbgt_c: 0.7 * tnwb_c + 0.2 * tg_c + 0.1 * ta_c,
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn golden_case_wbgt_indoor() {
        let out = Wbgt::evaluate(&WbgtInput::Indoor {
            tnwb_c: 25.0,
            tg_c: 35.0,
        })
        .expect("golden WBGT valid");
        assert!((out.wbgt_c - 28.0).abs() < 1e-9);
    }

    #[test]
    fn wbgt_outdoor_calculation() {
        let out = Wbgt::evaluate(&WbgtInput::Outdoor {
            tnwb_c: 25.0,
            tg_c: 35.0,
            ta_c: 30.0,
        })
        .expect("outdoor WBGT valid");
        assert!((out.wbgt_c - 27.5).abs() < 1e-9);
    }
}
