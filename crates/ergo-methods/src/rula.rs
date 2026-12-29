use ergo_core::{Deg, ErgoError, Method, NeutralTolerance};
use serde::{Deserialize, Serialize};

pub const RULA_A: [[[u8; 8]; 3]; 6] = [
    [
        [1, 2, 2, 2, 2, 3, 3, 3],
        [2, 2, 2, 2, 3, 3, 3, 3],
        [2, 3, 3, 3, 3, 3, 4, 4],
    ],
    [
        [2, 3, 3, 3, 3, 4, 4, 4],
        [3, 3, 3, 3, 3, 4, 4, 4],
        [3, 4, 4, 4, 4, 4, 5, 5],
    ],
    [
        [3, 3, 4, 4, 4, 4, 5, 5],
        [3, 4, 4, 4, 4, 4, 5, 5],
        [4, 4, 4, 4, 4, 5, 5, 5],
    ],
    [
        [4, 4, 4, 4, 4, 5, 5, 5],
        [4, 4, 4, 4, 4, 5, 5, 5],
        [4, 4, 4, 5, 5, 5, 6, 6],
    ],
    [
        [5, 5, 5, 5, 5, 6, 6, 7],
        [5, 6, 6, 6, 6, 7, 7, 7],
        [6, 6, 6, 7, 7, 7, 7, 8],
    ],
    [
        [7, 7, 7, 7, 7, 8, 8, 9],
        [8, 8, 8, 8, 8, 9, 9, 9],
        [9, 9, 9, 9, 9, 9, 9, 9],
    ],
];

pub const RULA_B: [[u8; 12]; 6] = [
    [1, 3, 2, 3, 3, 4, 5, 5, 6, 6, 7, 7],
    [2, 3, 2, 3, 4, 5, 5, 5, 6, 7, 7, 7],
    [3, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 7],
    [5, 5, 5, 6, 6, 7, 7, 7, 7, 7, 8, 8],
    [7, 7, 7, 7, 7, 8, 8, 8, 8, 8, 8, 8],
    [8, 8, 8, 8, 8, 8, 8, 9, 9, 9, 9, 9],
];

pub const RULA_C: [[u8; 7]; 8] = [
    [1, 2, 3, 3, 4, 5, 5],
    [2, 2, 3, 4, 4, 5, 5],
    [3, 3, 3, 4, 4, 5, 6],
    [3, 3, 3, 4, 5, 6, 6],
    [4, 4, 4, 5, 6, 7, 7],
    [4, 4, 5, 6, 6, 7, 7],
    [5, 5, 6, 6, 7, 7, 7],
    [5, 5, 6, 7, 7, 7, 7],
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RulaWristTwist {
    MidRange,
    EndRange,
}

impl RulaWristTwist {
    pub fn score(self) -> u8 {
        match self {
            Self::MidRange => 1,
            Self::EndRange => 2,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RulaLegs {
    SupportedBalanced,
    Unsupported,
}

impl RulaLegs {
    pub fn score(self) -> u8 {
        match self {
            Self::SupportedBalanced => 1,
            Self::Unsupported => 2,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RulaLoad {
    IntermittentUnder2Kg,
    Intermittent2To10Kg,
    StaticOrRepeated2To10KgOrIntermittentOver10Kg,
    StaticOrRepeatedOver10KgOrShock,
}

impl RulaLoad {
    pub fn score(self) -> u8 {
        match self {
            Self::IntermittentUnder2Kg => 0,
            Self::Intermittent2To10Kg => 1,
            Self::StaticOrRepeated2To10KgOrIntermittentOver10Kg => 2,
            Self::StaticOrRepeatedOver10KgOrShock => 3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RulaActionLevel {
    Acceptable,
    InvestigateFurther,
    InvestigateAndChangeSoon,
    ChangeNow,
}

impl RulaActionLevel {
    pub fn from_score(score: u8) -> Result<Self, ErgoError> {
        match score {
            1..=2 => Ok(Self::Acceptable),
            3..=4 => Ok(Self::InvestigateFurther),
            5..=6 => Ok(Self::InvestigateAndChangeSoon),
            7 => Ok(Self::ChangeNow),
            _ => Err(ErgoError::out_of_bounds(
                "RULA action",
                format!("skor akhir {score} di luar 1..=7"),
            )),
        }
    }

    pub fn label_id(self) -> &'static str {
        match self {
            Self::Acceptable => "Dapat diterima",
            Self::InvestigateFurther => "Selidiki lebih lanjut",
            Self::InvestigateAndChangeSoon => "Selidiki dan ubah segera",
            Self::ChangeNow => "Ubah sekarang",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RulaMuscleUse {
    pub static_duration_min: f64,
    pub static_threshold_min: f64,
    pub repetitions_per_min: f64,
}

impl Default for RulaMuscleUse {
    fn default() -> Self {
        Self {
            static_duration_min: 0.0,
            static_threshold_min: 1.0,
            repetitions_per_min: 0.0,
        }
    }
}

impl RulaMuscleUse {
    pub fn validate(&self, prefix: &str) -> Result<(), ErgoError> {
        if !self.static_duration_min.is_finite() || self.static_duration_min < 0.0 {
            return Err(ErgoError::invalid(
                format!("{prefix}.static_duration_min"),
                "harus >= 0",
            ));
        }
        if !self.static_threshold_min.is_finite() || self.static_threshold_min <= 0.0 {
            return Err(ErgoError::invalid(
                format!("{prefix}.static_threshold_min"),
                "harus > 0 (umumnya 1 atau 10 menit)",
            ));
        }
        if !self.repetitions_per_min.is_finite() || self.repetitions_per_min < 0.0 {
            return Err(ErgoError::invalid(
                format!("{prefix}.repetitions_per_min"),
                "harus >= 0",
            ));
        }
        Ok(())
    }

    pub fn score(&self) -> u8 {
        if self.static_duration_min > self.static_threshold_min || self.repetitions_per_min >= 4.0 {
            1
        } else {
            0
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RulaInput {
    pub upper_arm_deg: Deg,
    pub shoulder_raised: bool,
    pub upper_arm_abducted: bool,
    pub arm_supported: bool,

    pub lower_arm_deg: Deg,
    pub lower_arm_across_midline_or_out: bool,

    pub wrist_deg: Deg,
    pub wrist_radial_ulnar_deviation: bool,
    pub wrist_twist: RulaWristTwist,

    pub neck_deg: Deg,
    pub neck_twisted: bool,
    pub neck_side_bent: bool,

    pub trunk_deg: Deg,
    pub trunk_well_supported_sitting: bool,
    pub trunk_twisted: bool,
    pub trunk_side_bent: bool,

    pub legs: RulaLegs,

    pub muscle_arm_wrist: RulaMuscleUse,
    pub load_arm_wrist: RulaLoad,
    pub muscle_neck_trunk_leg: RulaMuscleUse,
    pub load_neck_trunk_leg: RulaLoad,

    #[serde(default)]
    pub tolerance: NeutralTolerance,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdjustmentDetail {
    pub label: String,
    pub delta: i8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SegmentBreakdown {
    pub raw_angle_deg: Option<f64>,
    pub rounded_angle_deg: Option<f64>,
    pub base_score: u8,
    pub adjustments: Vec<AdjustmentDetail>,
    pub final_score: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RulaScoreInput {
    pub upper_arm: u8,
    pub lower_arm: u8,
    pub wrist: u8,
    pub wrist_twist: u8,
    pub neck: u8,
    pub trunk: u8,
    pub legs: u8,
    pub muscle_a: u8,
    pub load_a: u8,
    pub muscle_b: u8,
    pub load_b: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RulaTableSummary {
    pub table_a: u8,
    pub table_b: u8,
    pub muscle_a: u8,
    pub load_a: u8,
    pub muscle_b: u8,
    pub load_b: u8,
    pub score_c: u8,
    pub score_d: u8,
    pub final_score: u8,
    pub action_level: RulaActionLevel,
    pub action_label_id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RulaOutput {
    pub upper_arm: SegmentBreakdown,
    pub lower_arm: SegmentBreakdown,
    pub wrist: SegmentBreakdown,
    pub wrist_twist: SegmentBreakdown,
    pub neck: SegmentBreakdown,
    pub trunk: SegmentBreakdown,
    pub legs: SegmentBreakdown,
    pub summary: RulaTableSummary,
}

pub struct Rula;

pub fn lookup_rula_a(
    upper_arm: u8,
    lower_arm: u8,
    wrist: u8,
    wrist_twist: u8,
) -> Result<u8, ErgoError> {
    if !(1..=6).contains(&upper_arm)
        || !(1..=3).contains(&lower_arm)
        || !(1..=4).contains(&wrist)
        || !(1..=2).contains(&wrist_twist)
    {
        return Err(ErgoError::out_of_bounds(
            "RULA_A",
            format!("ua={upper_arm}, la={lower_arm}, w={wrist}, wt={wrist_twist}"),
        ));
    }
    let col = usize::from(wrist - 1) * 2 + usize::from(wrist_twist - 1);
    RULA_A
        .get(usize::from(upper_arm - 1))
        .and_then(|r| r.get(usize::from(lower_arm - 1)))
        .and_then(|c| c.get(col))
        .copied()
        .ok_or_else(|| ErgoError::out_of_bounds("RULA_A", "indeks di luar tabel"))
}

pub fn lookup_rula_b(neck: u8, trunk: u8, legs: u8) -> Result<u8, ErgoError> {
    if !(1..=6).contains(&neck) || !(1..=6).contains(&trunk) || !(1..=2).contains(&legs) {
        return Err(ErgoError::out_of_bounds(
            "RULA_B",
            format!("neck={neck}, trunk={trunk}, legs={legs}"),
        ));
    }
    let col = usize::from(trunk - 1) * 2 + usize::from(legs - 1);
    RULA_B
        .get(usize::from(neck - 1))
        .and_then(|r| r.get(col))
        .copied()
        .ok_or_else(|| ErgoError::out_of_bounds("RULA_B", "indeks di luar tabel"))
}

pub fn lookup_rula_c(score_c: u8, score_d: u8) -> Result<u8, ErgoError> {
    if !(1..=8).contains(&score_c) || !(1..=7).contains(&score_d) {
        return Err(ErgoError::out_of_bounds(
            "RULA_C",
            format!("C={score_c}, D={score_d}"),
        ));
    }
    RULA_C
        .get(usize::from(score_c - 1))
        .and_then(|r| r.get(usize::from(score_d - 1)))
        .copied()
        .ok_or_else(|| ErgoError::out_of_bounds("RULA_C", "indeks di luar tabel"))
}

pub fn evaluate_scores(input: &RulaScoreInput) -> Result<RulaTableSummary, ErgoError> {
    if input.muscle_a > 1 || input.muscle_b > 1 {
        return Err(ErgoError::invalid(
            "muscle",
            "skor otot RULA harus 0 atau 1",
        ));
    }
    if input.load_a > 3 || input.load_b > 3 {
        return Err(ErgoError::invalid("load", "skor beban RULA harus 0..=3"));
    }
    let table_a = lookup_rula_a(
        input.upper_arm,
        input.lower_arm,
        input.wrist,
        input.wrist_twist,
    )?;
    let table_b = lookup_rula_b(input.neck, input.trunk, input.legs)?;
    let score_c = table_a
        .saturating_add(input.muscle_a)
        .saturating_add(input.load_a)
        .clamp(1, 8);
    let score_d = table_b
        .saturating_add(input.muscle_b)
        .saturating_add(input.load_b)
        .clamp(1, 7);
    let final_score = lookup_rula_c(score_c, score_d)?;
    let action_level = RulaActionLevel::from_score(final_score)?;
    Ok(RulaTableSummary {
        table_a,
        table_b,
        muscle_a: input.muscle_a,
        load_a: input.load_a,
        muscle_b: input.muscle_b,
        load_b: input.load_b,
        score_c,
        score_d,
        final_score,
        action_level,
        action_label_id: action_level.label_id().to_string(),
    })
}

fn classify_upper_arm(rounded: f64) -> u8 {
    if (-20.0..=20.0).contains(&rounded) {
        1
    } else if rounded < -20.0 || rounded <= 45.0 {
        2
    } else if rounded <= 90.0 {
        3
    } else {
        4
    }
}

fn classify_lower_arm(rounded: f64) -> u8 {
    if (60.0..=100.0).contains(&rounded) {
        1
    } else {
        2
    }
}

fn classify_wrist(rounded: f64, neutral_tol: f64) -> u8 {
    let abs = rounded.abs();
    if abs <= neutral_tol {
        1
    } else if abs <= 15.0 {
        2
    } else {
        3
    }
}

fn classify_neck(rounded: f64) -> u8 {
    if rounded < 0.0 {
        4
    } else if rounded <= 10.0 {
        1
    } else if rounded <= 20.0 {
        2
    } else {
        3
    }
}

fn classify_trunk(rounded: f64, supported_sitting: bool, neutral_tol: f64) -> u8 {
    if supported_sitting || rounded.abs() <= neutral_tol {
        1
    } else if rounded.abs() <= 20.0 {
        2
    } else if rounded.abs() <= 60.0 {
        3
    } else {
        4
    }
}

impl Method for Rula {
    type Input = RulaInput;
    type Output = RulaOutput;

    fn validate(input: &Self::Input) -> Result<(), ErgoError> {
        input
            .upper_arm_deg
            .validate_range("upper_arm_deg", -180.0, 180.0)?;
        input
            .lower_arm_deg
            .validate_range("lower_arm_deg", 0.0, 180.0)?;
        input.wrist_deg.validate_range("wrist_deg", -180.0, 180.0)?;
        input.neck_deg.validate_range("neck_deg", -180.0, 180.0)?;
        input.trunk_deg.validate_range("trunk_deg", -180.0, 180.0)?;
        input.muscle_arm_wrist.validate("muscle_arm_wrist")?;
        input
            .muscle_neck_trunk_leg
            .validate("muscle_neck_trunk_leg")?;
        input.tolerance.validate()?;
        Ok(())
    }

    fn evaluate(input: &Self::Input) -> Result<Self::Output, ErgoError> {
        Self::validate(input)?;

        // Lengan atas
        let ua_r = input.upper_arm_deg.rounded_tenth();
        let ua_base = classify_upper_arm(ua_r);
        let mut ua_adj = Vec::new();
        if input.shoulder_raised {
            ua_adj.push(AdjustmentDetail {
                label: "Bahu terangkat".to_string(),
                delta: 1,
            });
        }
        if input.upper_arm_abducted {
            ua_adj.push(AdjustmentDetail {
                label: "Lengan abduksi".to_string(),
                delta: 1,
            });
        }
        if input.arm_supported {
            ua_adj.push(AdjustmentDetail {
                label: "Lengan ditopang".to_string(),
                delta: -1,
            });
        }
        let ua_delta: i16 = ua_adj.iter().map(|a| i16::from(a.delta)).sum();
        let ua_final = (i16::from(ua_base) + ua_delta).clamp(1, 6) as u8;

        // Lengan bawah
        let la_r = input.lower_arm_deg.rounded_tenth();
        let la_base = classify_lower_arm(la_r);
        let mut la_adj = Vec::new();
        if input.lower_arm_across_midline_or_out {
            la_adj.push(AdjustmentDetail {
                label: "Menyilang garis tengah atau keluar samping".to_string(),
                delta: 1,
            });
        }
        let la_final = (la_base + la_adj.len() as u8).clamp(1, 3);

        // Pergelangan
        let w_r = input.wrist_deg.rounded_tenth();
        let w_base = classify_wrist(w_r, input.tolerance.wrist_deg);
        let mut w_adj = Vec::new();
        if input.wrist_radial_ulnar_deviation {
            w_adj.push(AdjustmentDetail {
                label: "Deviasi radial/ulnar".to_string(),
                delta: 1,
            });
        }
        let w_final = (w_base + w_adj.len() as u8).clamp(1, 4);

        // Putaran pergelangan
        let wt_final = input.wrist_twist.score();

        // Leher
        let neck_r = input.neck_deg.rounded_tenth();
        let neck_base = classify_neck(neck_r);
        let mut neck_adj = Vec::new();
        if input.neck_twisted {
            neck_adj.push(AdjustmentDetail {
                label: "Leher memutar (twist)".to_string(),
                delta: 1,
            });
        }
        if input.neck_side_bent {
            neck_adj.push(AdjustmentDetail {
                label: "Leher miring (side bend)".to_string(),
                delta: 1,
            });
        }
        let neck_final = (neck_base + neck_adj.len() as u8).clamp(1, 6);

        // Batang tubuh
        let trunk_r = input.trunk_deg.rounded_tenth();
        let trunk_base = classify_trunk(
            trunk_r,
            input.trunk_well_supported_sitting,
            input.tolerance.trunk_deg,
        );
        let mut trunk_adj = Vec::new();
        if input.trunk_twisted {
            trunk_adj.push(AdjustmentDetail {
                label: "Batang tubuh memutar (twist)".to_string(),
                delta: 1,
            });
        }
        if input.trunk_side_bent {
            trunk_adj.push(AdjustmentDetail {
                label: "Batang tubuh miring (side bend)".to_string(),
                delta: 1,
            });
        }
        let trunk_final = (trunk_base + trunk_adj.len() as u8).clamp(1, 6);

        // Kaki
        let legs_final = input.legs.score();

        let summary = evaluate_scores(&RulaScoreInput {
            upper_arm: ua_final,
            lower_arm: la_final,
            wrist: w_final,
            wrist_twist: wt_final,
            neck: neck_final,
            trunk: trunk_final,
            legs: legs_final,
            muscle_a: input.muscle_arm_wrist.score(),
            load_a: input.load_arm_wrist.score(),
            muscle_b: input.muscle_neck_trunk_leg.score(),
            load_b: input.load_neck_trunk_leg.score(),
        })?;

        Ok(RulaOutput {
            upper_arm: SegmentBreakdown {
                raw_angle_deg: Some(input.upper_arm_deg.value()),
                rounded_angle_deg: Some(ua_r),
                base_score: ua_base,
                adjustments: ua_adj,
                final_score: ua_final,
            },
            lower_arm: SegmentBreakdown {
                raw_angle_deg: Some(input.lower_arm_deg.value()),
                rounded_angle_deg: Some(la_r),
                base_score: la_base,
                adjustments: la_adj,
                final_score: la_final,
            },
            wrist: SegmentBreakdown {
                raw_angle_deg: Some(input.wrist_deg.value()),
                rounded_angle_deg: Some(w_r),
                base_score: w_base,
                adjustments: w_adj,
                final_score: w_final,
            },
            wrist_twist: SegmentBreakdown {
                raw_angle_deg: None,
                rounded_angle_deg: None,
                base_score: wt_final,
                adjustments: Vec::new(),
                final_score: wt_final,
            },
            neck: SegmentBreakdown {
                raw_angle_deg: Some(input.neck_deg.value()),
                rounded_angle_deg: Some(neck_r),
                base_score: neck_base,
                adjustments: neck_adj,
                final_score: neck_final,
            },
            trunk: SegmentBreakdown {
                raw_angle_deg: Some(input.trunk_deg.value()),
                rounded_angle_deg: Some(trunk_r),
                base_score: trunk_base,
                adjustments: trunk_adj,
                final_score: trunk_final,
            },
            legs: SegmentBreakdown {
                raw_angle_deg: None,
                rounded_angle_deg: None,
                base_score: legs_final,
                adjustments: Vec::new(),
                final_score: legs_final,
            },
            summary,
        })
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn golden_case_rula() {
        let res = evaluate_scores(&RulaScoreInput {
            upper_arm: 3,
            lower_arm: 2,
            wrist: 3,
            wrist_twist: 1,
            neck: 3,
            trunk: 3,
            legs: 1,
            muscle_a: 1,
            load_a: 0,
            muscle_b: 1,
            load_b: 0,
        })
        .expect("golden RULA valid");

        assert_eq!(res.table_a, 4);
        assert_eq!(res.table_b, 4);
        assert_eq!(res.score_c, 5);
        assert_eq!(res.score_d, 5);
        assert_eq!(res.final_score, 6);
        assert_eq!(res.action_level, RulaActionLevel::InvestigateAndChangeSoon);
    }

    #[test]
    fn all_angle_boundaries_plus_minus_tenth() {
        // Lengan atas: -20, 20, 45, 90
        assert_eq!(classify_upper_arm(-20.1), 2);
        assert_eq!(classify_upper_arm(-20.0), 1);
        assert_eq!(classify_upper_arm(20.0), 1);
        assert_eq!(classify_upper_arm(20.1), 2);
        assert_eq!(classify_upper_arm(45.0), 2);
        assert_eq!(classify_upper_arm(45.1), 3);
        assert_eq!(classify_upper_arm(90.0), 3);
        assert_eq!(classify_upper_arm(90.1), 4);

        // Siku: 60 dan 100 masuk netral
        assert_eq!(classify_lower_arm(59.9), 2);
        assert_eq!(classify_lower_arm(60.0), 1);
        assert_eq!(classify_lower_arm(100.0), 1);
        assert_eq!(classify_lower_arm(100.1), 2);

        // Pergelangan: tol 1.0, batas 15.0
        assert_eq!(classify_wrist(1.0, 1.0), 1);
        assert_eq!(classify_wrist(1.1, 1.0), 2);
        assert_eq!(classify_wrist(-1.0, 1.0), 1);
        assert_eq!(classify_wrist(-1.1, 1.0), 2);
        assert_eq!(classify_wrist(15.0, 1.0), 2);
        assert_eq!(classify_wrist(15.1, 1.0), 3);
        assert_eq!(classify_wrist(-15.0, 1.0), 2);
        assert_eq!(classify_wrist(-15.1, 1.0), 3);

        // Leher: ekstensi <0, 0-10, >10-20, >20
        assert_eq!(classify_neck(-0.1), 4);
        assert_eq!(classify_neck(0.0), 1);
        assert_eq!(classify_neck(10.0), 1);
        assert_eq!(classify_neck(10.1), 2);
        assert_eq!(classify_neck(20.0), 2);
        assert_eq!(classify_neck(20.1), 3);

        // Batang tubuh: tol 5.0, 20.0, 60.0
        assert_eq!(classify_trunk(5.0, false, 5.0), 1);
        assert_eq!(classify_trunk(5.1, false, 5.0), 2);
        assert_eq!(classify_trunk(20.0, false, 5.0), 2);
        assert_eq!(classify_trunk(20.1, false, 5.0), 3);
        assert_eq!(classify_trunk(60.0, false, 5.0), 3);
        assert_eq!(classify_trunk(60.1, false, 5.0), 4);
    }

    #[test]
    fn exhaustive_table_index_bounds() {
        for ua in 1..=6u8 {
            for la in 1..=3u8 {
                for w in 1..=4u8 {
                    for wt in 1..=2u8 {
                        let a = lookup_rula_a(ua, la, w, wt).expect("in bounds");
                        assert!((1..=9).contains(&a));
                    }
                }
            }
        }
        for neck in 1..=6u8 {
            for trunk in 1..=6u8 {
                for legs in 1..=2u8 {
                    let b = lookup_rula_b(neck, trunk, legs).expect("in bounds");
                    assert!((1..=9).contains(&b));
                }
            }
        }
        for c in 1..=8u8 {
            for d in 1..=7u8 {
                let s = lookup_rula_c(c, d).expect("in bounds");
                assert!((1..=7).contains(&s));
            }
        }
    }

    proptest! {
        #[test]
        fn prop_increasing_load_never_decreases_rula_score(
            ua in 1u8..=6,
            la in 1u8..=3,
            w in 1u8..=4,
            wt in 1u8..=2,
            neck in 1u8..=6,
            trunk in 1u8..=6,
            legs in 1u8..=2,
            muscle in 0u8..=1,
            load1 in 0u8..=3,
            load2 in 0u8..=3,
        ) {
            let (lo, hi) = if load1 <= load2 { (load1, load2) } else { (load2, load1) };
            let r1 = evaluate_scores(&RulaScoreInput {
                upper_arm: ua, lower_arm: la, wrist: w, wrist_twist: wt,
                neck, trunk, legs,
                muscle_a: muscle, load_a: lo,
                muscle_b: muscle, load_b: lo,
            }).expect("valid");
            let r2 = evaluate_scores(&RulaScoreInput {
                upper_arm: ua, lower_arm: la, wrist: w, wrist_twist: wt,
                neck, trunk, legs,
                muscle_a: muscle, load_a: hi,
                muscle_b: muscle, load_b: hi,
            }).expect("valid");
            prop_assert!(r2.final_score >= r1.final_score);
        }
    }
}
