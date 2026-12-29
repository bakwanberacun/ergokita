use ergo_core::{ErgoError, Method};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NoiseSegment {
    pub level_dba: f64,
    pub duration_hours: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NoiseInput {
    pub segments: Vec<NoiseSegment>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NoiseSegmentBreakdown {
    pub level_dba: f64,
    pub duration_hours: f64,
    pub allowed_hours: f64,
    pub partial_dose_pct: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NoiseOutput {
    pub segments: Vec<NoiseSegmentBreakdown>,
    pub total_dose_pct: f64,
    pub twa_dba: Option<f64>,
}

pub struct OshaNoise;

impl Method for OshaNoise {
    type Input = NoiseInput;
    type Output = NoiseOutput;

    fn validate(input: &Self::Input) -> Result<(), ErgoError> {
        if input.segments.is_empty() {
            return Err(ErgoError::invalid(
                "segments",
                "minimal harus ada 1 segmen paparan kebisingan",
            ));
        }
        for (i, seg) in input.segments.iter().enumerate() {
            if !seg.level_dba.is_finite() || !(0.0..=200.0).contains(&seg.level_dba) {
                return Err(ErgoError::invalid(
                    format!("segments[{i}].level_dba"),
                    "harus dalam rentang [0, 200] dBA",
                ));
            }
            if !seg.duration_hours.is_finite() || seg.duration_hours < 0.0 {
                return Err(ErgoError::invalid(
                    format!("segments[{i}].duration_hours"),
                    "harus >= 0 jam",
                ));
            }
        }
        Ok(())
    }

    fn evaluate(input: &Self::Input) -> Result<Self::Output, ErgoError> {
        Self::validate(input)?;

        let mut breakdowns = Vec::with_capacity(input.segments.len());
        let mut total_ratio = 0.0;

        for seg in &input.segments {
            let allowed_hours = 8.0 / 2.0_f64.powf((seg.level_dba - 90.0) / 5.0);
            let ratio = seg.duration_hours / allowed_hours;
            total_ratio += ratio;
            breakdowns.push(NoiseSegmentBreakdown {
                level_dba: seg.level_dba,
                duration_hours: seg.duration_hours,
                allowed_hours,
                partial_dose_pct: 100.0 * ratio,
            });
        }

        let total_dose_pct = 100.0 * total_ratio;
        let twa_dba = if total_dose_pct > 0.0 {
            Some(16.61 * (total_dose_pct / 100.0).log10() + 90.0)
        } else {
            None
        };

        Ok(NoiseOutput {
            segments: breakdowns,
            total_dose_pct,
            twa_dba,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn golden_case_osha_noise() {
        let out = OshaNoise::evaluate(&NoiseInput {
            segments: vec![
                NoiseSegment {
                    level_dba: 95.0,
                    duration_hours: 4.0,
                },
                NoiseSegment {
                    level_dba: 90.0,
                    duration_hours: 4.0,
                },
            ],
        })
        .expect("golden Noise valid");

        assert!((out.total_dose_pct - 150.0).abs() < 1e-9);
        let twa = out.twa_dba.expect("TWA finite");
        assert!((twa - 92.9).abs() < 0.05);
    }
}
