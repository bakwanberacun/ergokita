use ergo_core::{ErgoError, Method};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HandWristPosture {
    VeryGood,
    Good,
    Fair,
    Poor,
    VeryPoor,
}

impl HandWristPosture {
    pub fn multiplier(self) -> f64 {
        match self {
            Self::VeryGood | Self::Good => 1.0,
            Self::Fair => 1.5,
            Self::Poor => 2.0,
            Self::VeryPoor => 3.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpeedOfWork {
    VerySlow,
    Slow,
    Fair,
    Fast,
    VeryFast,
}

impl SpeedOfWork {
    pub fn multiplier(self) -> f64 {
        match self {
            Self::VerySlow | Self::Slow | Self::Fair => 1.0,
            Self::Fast => 1.5,
            Self::VeryFast => 2.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StrainRiskCategory {
    ProbablySafe,
    NeedsReview,
    ProbablyHazardous,
}

impl StrainRiskCategory {
    pub fn label_id(self) -> &'static str {
        match self {
            Self::ProbablySafe => "Kemungkinan aman (SI <= 3)",
            Self::NeedsReview => "Perlu dikaji (3 < SI < 7)",
            Self::ProbablyHazardous => "Kemungkinan berbahaya (SI >= 7)",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StrainIndexInput {
    pub intensity_mvc_pct: f64,
    pub duration_effort_pct: f64,
    pub efforts_per_min: f64,
    pub hand_wrist_posture: HandWristPosture,
    pub speed_of_work: SpeedOfWork,
    pub duration_per_day_hours: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StrainIndexOutput {
    pub ie: f64,
    pub de: f64,
    pub em: f64,
    pub hwp: f64,
    pub sw: f64,
    pub dd: f64,
    pub score: f64,
    pub risk_category: StrainRiskCategory,
    pub risk_label_id: String,
}

pub struct StrainIndex;

impl Method for StrainIndex {
    type Input = StrainIndexInput;
    type Output = StrainIndexOutput;

    fn validate(input: &Self::Input) -> Result<(), ErgoError> {
        if !input.intensity_mvc_pct.is_finite() || !(0.0..=100.0).contains(&input.intensity_mvc_pct)
        {
            return Err(ErgoError::invalid(
                "intensity_mvc_pct",
                "harus dalam rentang [0, 100]",
            ));
        }
        if !input.duration_effort_pct.is_finite()
            || !(0.0..=100.0).contains(&input.duration_effort_pct)
        {
            return Err(ErgoError::invalid(
                "duration_effort_pct",
                "harus dalam rentang [0, 100]",
            ));
        }
        if !input.efforts_per_min.is_finite() || input.efforts_per_min < 0.0 {
            return Err(ErgoError::invalid("efforts_per_min", "harus >= 0"));
        }
        if !input.duration_per_day_hours.is_finite()
            || !(0.0..=24.0).contains(&input.duration_per_day_hours)
        {
            return Err(ErgoError::invalid(
                "duration_per_day_hours",
                "harus dalam rentang [0, 24]",
            ));
        }
        Ok(())
    }

    fn evaluate(input: &Self::Input) -> Result<Self::Output, ErgoError> {
        Self::validate(input)?;

        let ie = if input.intensity_mvc_pct < 10.0 {
            1.0
        } else if input.intensity_mvc_pct < 30.0 {
            3.0
        } else if input.intensity_mvc_pct < 50.0 {
            6.0
        } else if input.intensity_mvc_pct < 80.0 {
            9.0
        } else {
            13.0
        };

        let de = if input.duration_effort_pct < 10.0 {
            0.5
        } else if input.duration_effort_pct < 30.0 {
            1.0
        } else if input.duration_effort_pct < 50.0 {
            1.5
        } else if input.duration_effort_pct < 80.0 {
            2.0
        } else {
            3.0
        };

        let em = if input.efforts_per_min < 4.0 {
            0.5
        } else if input.efforts_per_min < 9.0 {
            1.0
        } else if input.efforts_per_min < 15.0 {
            1.5
        } else if input.efforts_per_min < 20.0 {
            2.0
        } else {
            3.0
        };

        let hwp = input.hand_wrist_posture.multiplier();
        let sw = input.speed_of_work.multiplier();

        let dd = if input.duration_per_day_hours < 1.0 {
            0.25
        } else if input.duration_per_day_hours < 2.0 {
            0.5
        } else if input.duration_per_day_hours < 4.0 {
            0.75
        } else if input.duration_per_day_hours < 8.0 {
            1.0
        } else {
            1.5
        };

        let score = ie * de * em * hwp * sw * dd;
        let risk_category = if score <= 3.0 {
            StrainRiskCategory::ProbablySafe
        } else if score < 7.0 {
            StrainRiskCategory::NeedsReview
        } else {
            StrainRiskCategory::ProbablyHazardous
        };

        Ok(StrainIndexOutput {
            ie,
            de,
            em,
            hwp,
            sw,
            dd,
            score,
            risk_category,
            risk_label_id: risk_category.label_id().to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn golden_case_strain_index() {
        let out = StrainIndex::evaluate(&StrainIndexInput {
            intensity_mvc_pct: 35.0,
            duration_effort_pct: 35.0,
            efforts_per_min: 10.0,
            hand_wrist_posture: HandWristPosture::Fair,
            speed_of_work: SpeedOfWork::Fair,
            duration_per_day_hours: 6.0,
        })
        .expect("golden SI valid");

        assert!((out.ie - 6.0).abs() < 1e-9);
        assert!((out.de - 1.5).abs() < 1e-9);
        assert!((out.em - 1.5).abs() < 1e-9);
        assert!((out.hwp - 1.5).abs() < 1e-9);
        assert!((out.sw - 1.0).abs() < 1e-9);
        assert!((out.dd - 1.0).abs() < 1e-9);
        assert!((out.score - 20.25).abs() < 1e-9);
        assert_eq!(out.risk_category, StrainRiskCategory::ProbablyHazardous);
    }
}
