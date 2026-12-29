use ergo_core::{Deg, ErgoError, Method, NeutralTolerance};
use serde::{Deserialize, Serialize};

use crate::rula::{AdjustmentDetail, SegmentBreakdown};

pub const REBA_A: [[u8; 12]; 5] = [
    [1, 2, 3, 4, 1, 2, 3, 4, 3, 3, 5, 6],
    [2, 3, 4, 5, 3, 4, 5, 6, 4, 5, 6, 7],
    [2, 4, 5, 6, 4, 5, 6, 7, 5, 6, 7, 8],
    [3, 5, 6, 7, 5, 6, 7, 8, 6, 7, 8, 9],
    [4, 6, 7, 8, 6, 7, 8, 9, 7, 8, 9, 9],
];

pub const REBA_B: [[u8; 6]; 6] = [
    [1, 2, 2, 1, 2, 3],
    [1, 2, 3, 2, 3, 4],
    [3, 4, 5, 4, 5, 5],
    [4, 5, 5, 5, 6, 7],
    [6, 7, 8, 7, 8, 8],
    [7, 8, 8, 8, 9, 9],
];

pub const REBA_C: [[u8; 12]; 12] = [
    [1, 1, 1, 2, 3, 3, 4, 5, 6, 7, 7, 7],
    [1, 2, 2, 3, 4, 4, 5, 6, 6, 7, 7, 8],
    [2, 3, 3, 3, 4, 5, 6, 7, 7, 8, 8, 8],
    [3, 4, 4, 4, 5, 6, 7, 8, 8, 9, 9, 9],
    [4, 4, 4, 5, 6, 7, 8, 8, 9, 9, 9, 9],
    [6, 6, 6, 7, 8, 8, 9, 9, 10, 10, 10, 10],
    [7, 7, 7, 8, 9, 9, 9, 10, 10, 11, 11, 11],
    [8, 8, 8, 9, 10, 10, 10, 10, 10, 11, 11, 11],
    [9, 9, 9, 10, 10, 10, 11, 11, 11, 12, 12, 12],
    [10, 10, 10, 11, 11, 11, 11, 12, 12, 12, 12, 12],
    [11, 11, 11, 11, 12, 12, 12, 12, 12, 12, 12, 12],
    [12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12],
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RebaLegsBase {
    BilateralWalkingOrSitting,
    UnilateralOrUnstable,
}

impl RebaLegsBase {
    pub fn score(self) -> u8 {
        match self {
            Self::BilateralWalkingOrSitting => 1,
            Self::UnilateralOrUnstable => 2,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RebaLoad {
    Under5Kg,
    From5To10Kg,
    Over10Kg,
}

impl RebaLoad {
    pub fn score(self) -> u8 {
        match self {
            Self::Under5Kg => 0,
            Self::From5To10Kg => 1,
            Self::Over10Kg => 2,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RebaCoupling {
    Good,
    Fair,
    Poor,
    Unacceptable,
}

impl RebaCoupling {
    pub fn score(self) -> u8 {
        match self {
            Self::Good => 0,
            Self::Fair => 1,
            Self::Poor => 2,
            Self::Unacceptable => 3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RebaRiskLevel {
    Negligible,
    Low,
    Medium,
    High,
    VeryHigh,
}

impl RebaRiskLevel {
    pub fn from_score(score: u8) -> Result<Self, ErgoError> {
        match score {
            1 => Ok(Self::Negligible),
            2..=3 => Ok(Self::Low),
            4..=7 => Ok(Self::Medium),
            8..=10 => Ok(Self::High),
            11..=15 => Ok(Self::VeryHigh),
            _ => Err(ErgoError::out_of_bounds(
                "REBA risk",
                format!("skor akhir {score} di luar 1..=15"),
            )),
        }
    }

    pub fn label_id(self) -> &'static str {
        match self {
            Self::Negligible => "Dapat diabaikan",
            Self::Low => "Rendah",
            Self::Medium => "Sedang",
            Self::High => "Tinggi",
            Self::VeryHigh => "Sangat tinggi",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RebaActivity {
    pub static_over_1min: bool,
    pub repeated_small_range_over_4_per_min: bool,
    pub rapid_large_posture_change_or_unstable_base: bool,
}

impl RebaActivity {
    pub fn score(self) -> u8 {
        u8::from(self.static_over_1min)
            + u8::from(self.repeated_small_range_over_4_per_min)
            + u8::from(self.rapid_large_posture_change_or_unstable_base)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RebaInput {
    pub neck_deg: Deg,
    pub neck_twisted: bool,
    pub neck_side_bent: bool,

    pub trunk_deg: Deg,
    pub trunk_twisted: bool,
    pub trunk_side_bent: bool,

    pub legs_base: RebaLegsBase,
    pub is_sitting: bool,
    pub knee_flexion_deg: Deg,

    pub load: RebaLoad,
    pub shock_or_rapid_force: bool,

    pub upper_arm_deg: Deg,
    pub upper_arm_abducted_or_rotated: bool,
    pub shoulder_raised: bool,
    pub arm_supported: bool,

    pub lower_arm_deg: Deg,

    pub wrist_deg: Deg,
    pub wrist_deviated_or_twisted: bool,

    pub coupling: RebaCoupling,
    pub activity: RebaActivity,

    #[serde(default)]
    pub tolerance: NeutralTolerance,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RebaScoreInput {
    pub trunk: u8,
    pub neck: u8,
    pub legs: u8,
    pub load_total: u8,
    pub upper_arm: u8,
    pub lower_arm: u8,
    pub wrist: u8,
    pub coupling: u8,
    pub activity: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RebaTableSummary {
    pub table_a: u8,
    pub load_total: u8,
    pub score_a: u8,
    pub table_b: u8,
    pub coupling: u8,
    pub score_b: u8,
    pub table_c: u8,
    pub activity: u8,
    pub final_score: u8,
    pub risk_level: RebaRiskLevel,
    pub risk_label_id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RebaOutput {
    pub neck: SegmentBreakdown,
    pub trunk: SegmentBreakdown,
    pub legs: SegmentBreakdown,
    pub upper_arm: SegmentBreakdown,
    pub lower_arm: SegmentBreakdown,
    pub wrist: SegmentBreakdown,
    pub summary: RebaTableSummary,
}

pub struct Reba;

pub fn lookup_reba_a(trunk: u8, neck: u8, legs: u8) -> Result<u8, ErgoError> {
    if !(1..=5).contains(&trunk) || !(1..=3).contains(&neck) || !(1..=4).contains(&legs) {
        return Err(ErgoError::out_of_bounds(
            "REBA_A",
            format!("trunk={trunk}, neck={neck}, legs={legs}"),
        ));
    }
    let col = usize::from(neck - 1) * 4 + usize::from(legs - 1);
    REBA_A
        .get(usize::from(trunk - 1))
        .and_then(|r| r.get(col))
        .copied()
        .ok_or_else(|| ErgoError::out_of_bounds("REBA_A", "indeks di luar tabel"))
}

pub fn lookup_reba_b(upper_arm: u8, lower_arm: u8, wrist: u8) -> Result<u8, ErgoError> {
    if !(1..=6).contains(&upper_arm) || !(1..=2).contains(&lower_arm) || !(1..=3).contains(&wrist) {
        return Err(ErgoError::out_of_bounds(
            "REBA_B",
            format!("ua={upper_arm}, la={lower_arm}, w={wrist}"),
        ));
    }
    let col = usize::from(lower_arm - 1) * 3 + usize::from(wrist - 1);
    REBA_B
        .get(usize::from(upper_arm - 1))
        .and_then(|r| r.get(col))
        .copied()
        .ok_or_else(|| ErgoError::out_of_bounds("REBA_B", "indeks di luar tabel"))
}

pub fn lookup_reba_c(score_a: u8, score_b: u8) -> Result<u8, ErgoError> {
    if !(1..=12).contains(&score_a) || !(1..=12).contains(&score_b) {
        return Err(ErgoError::out_of_bounds(
            "REBA_C",
            format!("A={score_a}, B={score_b}"),
        ));
    }
    REBA_C
        .get(usize::from(score_a - 1))
        .and_then(|r| r.get(usize::from(score_b - 1)))
        .copied()
        .ok_or_else(|| ErgoError::out_of_bounds("REBA_C", "indeks di luar tabel"))
}

pub fn evaluate_scores(input: &RebaScoreInput) -> Result<RebaTableSummary, ErgoError> {
    if input.load_total > 3 {
        return Err(ErgoError::invalid(
            "load_total",
            "skor beban REBA harus 0..=3",
        ));
    }
    if input.coupling > 3 {
        return Err(ErgoError::invalid(
            "coupling",
            "skor coupling REBA harus 0..=3",
        ));
    }
    if input.activity > 3 {
        return Err(ErgoError::invalid(
            "activity",
            "skor aktivitas REBA harus 0..=3",
        ));
    }
    let table_a = lookup_reba_a(input.trunk, input.neck, input.legs)?;
    let score_a = table_a.saturating_add(input.load_total).clamp(1, 12);
    let table_b = lookup_reba_b(input.upper_arm, input.lower_arm, input.wrist)?;
    let score_b = table_b.saturating_add(input.coupling).clamp(1, 12);
    let table_c = lookup_reba_c(score_a, score_b)?;
    let final_score = table_c.saturating_add(input.activity).clamp(1, 15);
    let risk_level = RebaRiskLevel::from_score(final_score)?;

    Ok(RebaTableSummary {
        table_a,
        load_total: input.load_total,
        score_a,
        table_b,
        coupling: input.coupling,
        score_b,
        table_c,
        activity: input.activity,
        final_score,
        risk_level,
        risk_label_id: risk_level.label_id().to_string(),
    })
}

fn classify_neck(rounded: f64) -> u8 {
    if (0.0..=20.0).contains(&rounded) {
        1
    } else {
        2
    }
}

fn classify_trunk(rounded: f64, neutral_tol: f64) -> u8 {
    if rounded.abs() <= neutral_tol {
        1
    } else if rounded.abs() <= 20.0 {
        2
    } else if rounded < -20.0 || rounded <= 60.0 {
        3
    } else {
        4
    }
}

fn classify_knee_adjustment(rounded: f64, is_sitting: bool) -> u8 {
    if is_sitting || rounded <= 30.0 {
        0
    } else if rounded <= 60.0 {
        1
    } else {
        2
    }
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

fn classify_wrist(rounded: f64) -> u8 {
    if rounded.abs() <= 15.0 {
        1
    } else {
        2
    }
}

impl Method for Reba {
    type Input = RebaInput;
    type Output = RebaOutput;

    fn validate(input: &Self::Input) -> Result<(), ErgoError> {
        input.neck_deg.validate_range("neck_deg", -180.0, 180.0)?;
        input.trunk_deg.validate_range("trunk_deg", -180.0, 180.0)?;
        input
            .knee_flexion_deg
            .validate_range("knee_flexion_deg", 0.0, 180.0)?;
        input
            .upper_arm_deg
            .validate_range("upper_arm_deg", -180.0, 180.0)?;
        input
            .lower_arm_deg
            .validate_range("lower_arm_deg", 0.0, 180.0)?;
        input.wrist_deg.validate_range("wrist_deg", -180.0, 180.0)?;
        input.tolerance.validate()?;
        Ok(())
    }

    fn evaluate(input: &Self::Input) -> Result<Self::Output, ErgoError> {
        Self::validate(input)?;

        // Leher (maks 3, twist/side bend +1 sekali saja)
        let neck_r = input.neck_deg.rounded_tenth();
        let neck_base = classify_neck(neck_r);
        let mut neck_adj = Vec::new();
        if input.neck_twisted || input.neck_side_bent {
            neck_adj.push(AdjustmentDetail {
                label: "Leher twist atau side bend".to_string(),
                delta: 1,
            });
        }
        let neck_final = (neck_base + u8::from(!neck_adj.is_empty())).clamp(1, 3);

        // Batang tubuh (maks 5, twist/side bend +1 sekali saja)
        let trunk_r = input.trunk_deg.rounded_tenth();
        let trunk_base = classify_trunk(trunk_r, input.tolerance.trunk_deg);
        let mut trunk_adj = Vec::new();
        if input.trunk_twisted || input.trunk_side_bent {
            trunk_adj.push(AdjustmentDetail {
                label: "Batang tubuh twist atau side bend".to_string(),
                delta: 1,
            });
        }
        let trunk_final = (trunk_base + u8::from(!trunk_adj.is_empty())).clamp(1, 5);

        // Kaki (maks 4)
        let knee_r = input.knee_flexion_deg.rounded_tenth();
        let legs_base = input.legs_base.score();
        let knee_delta = classify_knee_adjustment(knee_r, input.is_sitting);
        let mut legs_adj = Vec::new();
        if knee_delta > 0 {
            legs_adj.push(AdjustmentDetail {
                label: if knee_delta == 1 {
                    "Fleksi lutut 30-60°".to_string()
                } else {
                    "Fleksi lutut >60°".to_string()
                },
                delta: knee_delta as i8,
            });
        }
        let legs_final = (legs_base + knee_delta).clamp(1, 4);

        // Lengan atas (maks 6)
        let ua_r = input.upper_arm_deg.rounded_tenth();
        let ua_base = classify_upper_arm(ua_r);
        let mut ua_adj = Vec::new();
        if input.upper_arm_abducted_or_rotated {
            ua_adj.push(AdjustmentDetail {
                label: "Lengan atas abduksi atau rotasi".to_string(),
                delta: 1,
            });
        }
        if input.shoulder_raised {
            ua_adj.push(AdjustmentDetail {
                label: "Bahu terangkat".to_string(),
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
        let la_final = classify_lower_arm(la_r);

        // Pergelangan (maks 3)
        let w_r = input.wrist_deg.rounded_tenth();
        let w_base = classify_wrist(w_r);
        let mut w_adj = Vec::new();
        if input.wrist_deviated_or_twisted {
            w_adj.push(AdjustmentDetail {
                label: "Pergelangan deviasi atau twist".to_string(),
                delta: 1,
            });
        }
        let w_final = (w_base + u8::from(!w_adj.is_empty())).clamp(1, 3);

        let load_total = input.load.score() + u8::from(input.shock_or_rapid_force);

        let summary = evaluate_scores(&RebaScoreInput {
            trunk: trunk_final,
            neck: neck_final,
            legs: legs_final,
            load_total,
            upper_arm: ua_final,
            lower_arm: la_final,
            wrist: w_final,
            coupling: input.coupling.score(),
            activity: input.activity.score(),
        })?;

        Ok(RebaOutput {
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
                raw_angle_deg: Some(input.knee_flexion_deg.value()),
                rounded_angle_deg: Some(knee_r),
                base_score: legs_base,
                adjustments: legs_adj,
                final_score: legs_final,
            },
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
                base_score: la_final,
                adjustments: Vec::new(),
                final_score: la_final,
            },
            wrist: SegmentBreakdown {
                raw_angle_deg: Some(input.wrist_deg.value()),
                rounded_angle_deg: Some(w_r),
                base_score: w_base,
                adjustments: w_adj,
                final_score: w_final,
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
    fn golden_case_reba() {
        let res = evaluate_scores(&RebaScoreInput {
            trunk: 5,
            neck: 2,
            legs: 2,
            load_total: 2,
            upper_arm: 3,
            lower_arm: 2,
            wrist: 2,
            coupling: 1,
            activity: 1,
        })
        .expect("golden REBA valid");

        assert_eq!(res.table_a, 7);
        assert_eq!(res.score_a, 9);
        assert_eq!(res.table_b, 5);
        assert_eq!(res.score_b, 6);
        assert_eq!(res.table_c, 10);
        assert_eq!(res.final_score, 11);
        assert_eq!(res.risk_level, RebaRiskLevel::VeryHigh);
    }

    #[test]
    fn all_angle_boundaries_plus_minus_tenth() {
        assert_eq!(classify_neck(-0.1), 2);
        assert_eq!(classify_neck(0.0), 1);
        assert_eq!(classify_neck(20.0), 1);
        assert_eq!(classify_neck(20.1), 2);

        assert_eq!(classify_trunk(-20.1, 5.0), 3);
        assert_eq!(classify_trunk(-20.0, 5.0), 2);
        assert_eq!(classify_trunk(-5.0, 5.0), 1);
        assert_eq!(classify_trunk(5.0, 5.0), 1);
        assert_eq!(classify_trunk(5.1, 5.0), 2);
        assert_eq!(classify_trunk(20.0, 5.0), 2);
        assert_eq!(classify_trunk(20.1, 5.0), 3);
        assert_eq!(classify_trunk(60.0, 5.0), 3);
        assert_eq!(classify_trunk(60.1, 5.0), 4);

        assert_eq!(classify_knee_adjustment(30.0, false), 0);
        assert_eq!(classify_knee_adjustment(30.1, false), 1);
        assert_eq!(classify_knee_adjustment(60.0, false), 1);
        assert_eq!(classify_knee_adjustment(60.1, false), 2);
        assert_eq!(classify_knee_adjustment(90.0, true), 0);

        assert_eq!(classify_lower_arm(59.9), 2);
        assert_eq!(classify_lower_arm(60.0), 1);
        assert_eq!(classify_lower_arm(100.0), 1);
        assert_eq!(classify_lower_arm(100.1), 2);

        assert_eq!(classify_wrist(15.0), 1);
        assert_eq!(classify_wrist(15.1), 2);
        assert_eq!(classify_wrist(-15.0), 1);
        assert_eq!(classify_wrist(-15.1), 2);
    }

    #[test]
    fn exhaustive_table_index_bounds() {
        for trunk in 1..=5u8 {
            for neck in 1..=3u8 {
                for legs in 1..=4u8 {
                    let a = lookup_reba_a(trunk, neck, legs).expect("in bounds");
                    assert!((1..=9).contains(&a));
                }
            }
        }
        for ua in 1..=6u8 {
            for la in 1..=2u8 {
                for w in 1..=3u8 {
                    let b = lookup_reba_b(ua, la, w).expect("in bounds");
                    assert!((1..=9).contains(&b));
                }
            }
        }
        for a in 1..=12u8 {
            for b in 1..=12u8 {
                let c = lookup_reba_c(a, b).expect("in bounds");
                assert!((1..=12).contains(&c));
            }
        }
    }

    proptest! {
        #[test]
        fn prop_increasing_load_never_decreases_reba_score(
            trunk in 1u8..=5,
            neck in 1u8..=3,
            legs in 1u8..=4,
            ua in 1u8..=6,
            la in 1u8..=2,
            w in 1u8..=3,
            coupling in 0u8..=3,
            activity in 0u8..=3,
            load1 in 0u8..=3,
            load2 in 0u8..=3,
        ) {
            let (lo, hi) = if load1 <= load2 { (load1, load2) } else { (load2, load1) };
            let r1 = evaluate_scores(&RebaScoreInput {
                trunk, neck, legs, load_total: lo,
                upper_arm: ua, lower_arm: la, wrist: w,
                coupling, activity,
            }).expect("valid");
            let r2 = evaluate_scores(&RebaScoreInput {
                trunk, neck, legs, load_total: hi,
                upper_arm: ua, lower_arm: la, wrist: w,
                coupling, activity,
            }).expect("valid");
            prop_assert!(r2.final_score >= r1.final_score);
        }
    }
}
