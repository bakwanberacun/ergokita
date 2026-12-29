use ergo_core::{Deg, ErgoError, Method};
use serde::{Deserialize, Serialize};

/// Dimensi: [punggung 1..=4][lengan 1..=3][kaki 1..=7][beban 1..=3]
pub const OWAS_TABLE: [[[[u8; 3]; 7]; 3]; 4] = [
    // Punggung 1 (lurus)
    [
        // Lengan 1
        [
            [1, 1, 1],
            [1, 1, 1],
            [1, 1, 1],
            [2, 2, 2],
            [2, 2, 2],
            [1, 1, 1],
            [1, 1, 1],
        ],
        // Lengan 2
        [
            [1, 1, 1],
            [1, 1, 1],
            [1, 1, 1],
            [2, 2, 2],
            [2, 2, 2],
            [1, 1, 1],
            [1, 1, 1],
        ],
        // Lengan 3
        [
            [1, 1, 1],
            [1, 1, 1],
            [1, 1, 1],
            // VERIFY: Dua sumber berbeda pada punggung 1 / lengan 3 / kaki 4 / beban 1; cocokkan dengan publikasi asli (Ergoniza, rs9000).
            [2, 2, 3],
            [2, 2, 3],
            [1, 1, 1],
            [1, 1, 2],
        ],
    ],
    // Punggung 2 (membungkuk)
    [
        // Lengan 1
        [
            [2, 2, 3],
            [2, 2, 3],
            [2, 2, 3],
            [3, 3, 3],
            [3, 3, 3],
            [2, 2, 2],
            [2, 3, 3],
        ],
        // Lengan 2
        [
            [2, 2, 3],
            [2, 2, 3],
            [2, 3, 3],
            [3, 4, 4],
            [3, 4, 4],
            [3, 3, 4],
            [2, 3, 4],
        ],
        // Lengan 3
        [
            [3, 3, 4],
            [2, 2, 3],
            [3, 3, 3],
            [3, 4, 4],
            [4, 4, 4],
            [4, 4, 4],
            [2, 3, 4],
        ],
    ],
    // Punggung 3 (memutar/miring)
    [
        // Lengan 1
        [
            [1, 1, 1],
            [1, 1, 1],
            [1, 1, 2],
            [3, 3, 3],
            [4, 4, 4],
            [1, 1, 1],
            [1, 1, 1],
        ],
        // Lengan 2
        [
            [2, 2, 3],
            [1, 1, 1],
            [1, 1, 2],
            [4, 4, 4],
            [4, 4, 4],
            [3, 3, 3],
            [1, 1, 1],
        ],
        // Lengan 3
        [
            [2, 2, 3],
            [1, 1, 1],
            [2, 3, 3],
            [4, 4, 4],
            [4, 4, 4],
            [4, 4, 4],
            [1, 1, 1],
        ],
    ],
    // Punggung 4 (membungkuk dan memutar)
    [
        // Lengan 1
        [
            [2, 3, 3],
            [2, 2, 3],
            // VERIFY: Dua sumber berbeda pada punggung 4 / lengan 1 / kaki 3 / beban 2-3; cocokkan dengan publikasi asli (Ergoniza, rs9000).
            [2, 2, 3],
            [4, 4, 4],
            [4, 4, 4],
            [4, 4, 4],
            [2, 3, 4],
        ],
        // Lengan 2
        [
            [3, 3, 4],
            [2, 3, 4],
            [3, 3, 4],
            [4, 4, 4],
            [4, 4, 4],
            [4, 4, 4],
            [2, 3, 4],
        ],
        // Lengan 3
        [
            [4, 4, 4],
            [2, 3, 4],
            [3, 3, 4],
            [4, 4, 4],
            [4, 4, 4],
            [4, 4, 4],
            [2, 3, 4],
        ],
    ],
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OwasActionCategory {
    Cat1NoAction,
    Cat2NearFuture,
    Cat3AsSoonAsPossible,
    Cat4Immediately,
}

impl OwasActionCategory {
    pub fn from_code(code: u8) -> Result<Self, ErgoError> {
        match code {
            1 => Ok(Self::Cat1NoAction),
            2 => Ok(Self::Cat2NearFuture),
            3 => Ok(Self::Cat3AsSoonAsPossible),
            4 => Ok(Self::Cat4Immediately),
            _ => Err(ErgoError::out_of_bounds(
                "OWAS category",
                format!("kategori {code} di luar 1..=4"),
            )),
        }
    }

    pub fn code(self) -> u8 {
        match self {
            Self::Cat1NoAction => 1,
            Self::Cat2NearFuture => 2,
            Self::Cat3AsSoonAsPossible => 3,
            Self::Cat4Immediately => 4,
        }
    }

    pub fn label_id(self) -> &'static str {
        match self {
            Self::Cat1NoAction => "Tanpa tindakan",
            Self::Cat2NearFuture => "Perbaiki dalam waktu dekat",
            Self::Cat3AsSoonAsPossible => "Perbaiki secepatnya",
            Self::Cat4Immediately => "Perbaiki sekarang",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwasInput {
    pub back: u8,
    pub arms: u8,
    pub legs: u8,
    pub load: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwasOutput {
    pub code: String,
    pub back: u8,
    pub arms: u8,
    pub legs: u8,
    pub load: u8,
    pub action_category: u8,
    pub action_enum: OwasActionCategory,
    pub action_label_id: String,
}

/// Ambang konvensi aplikasi untuk menurunkan kode OWAS dari sudut (dapat diatur).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct OwasAngleThresholds {
    pub back_bent_deg: f64,
    pub back_twist_or_side_deg: f64,
    pub knee_bent_deg: f64,
}

impl Default for OwasAngleThresholds {
    fn default() -> Self {
        Self {
            back_bent_deg: 20.0,
            back_twist_or_side_deg: 20.0,
            knee_bent_deg: 30.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OwasStance {
    Sitting,
    StandingBothLegs,
    StandingOneLeg,
    Kneeling,
    Walking,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct OwasFromAnglesInput {
    pub trunk_flexion_deg: Deg,
    pub trunk_twist_or_side_deg: Deg,
    pub arms_at_or_above_shoulder_count: u8,
    pub stance: OwasStance,
    pub knee_flexion_deg: Deg,
    pub load_kg: f64,
    #[serde(default)]
    pub thresholds: OwasAngleThresholds,
}

pub fn derive_owas_codes(input: &OwasFromAnglesInput) -> Result<OwasInput, ErgoError> {
    input
        .trunk_flexion_deg
        .validate_range("trunk_flexion_deg", -180.0, 180.0)?;
    input
        .trunk_twist_or_side_deg
        .validate_range("trunk_twist_or_side_deg", -180.0, 180.0)?;
    input
        .knee_flexion_deg
        .validate_range("knee_flexion_deg", 0.0, 180.0)?;
    if input.arms_at_or_above_shoulder_count > 2 {
        return Err(ErgoError::invalid(
            "arms_at_or_above_shoulder_count",
            "harus 0, 1, atau 2",
        ));
    }
    if !input.load_kg.is_finite() || input.load_kg < 0.0 {
        return Err(ErgoError::invalid("load_kg", "harus >= 0"));
    }

    let bent = input.trunk_flexion_deg.rounded_tenth().abs() >= input.thresholds.back_bent_deg;
    let twisted = input.trunk_twist_or_side_deg.rounded_tenth().abs()
        >= input.thresholds.back_twist_or_side_deg;
    let back = match (bent, twisted) {
        (false, false) => 1,
        (true, false) => 2,
        (false, true) => 3,
        (true, true) => 4,
    };

    let arms = input.arms_at_or_above_shoulder_count + 1;

    let knee_bent = input.knee_flexion_deg.rounded_tenth() >= input.thresholds.knee_bent_deg;
    let legs = match input.stance {
        OwasStance::Sitting => 1,
        OwasStance::StandingBothLegs => {
            if knee_bent {
                4
            } else {
                2
            }
        }
        OwasStance::StandingOneLeg => {
            if knee_bent {
                5
            } else {
                3
            }
        }
        OwasStance::Kneeling => 6,
        OwasStance::Walking => 7,
    };

    let load = if input.load_kg <= 10.0 {
        1
    } else if input.load_kg <= 20.0 {
        2
    } else {
        3
    };

    Ok(OwasInput {
        back,
        arms,
        legs,
        load,
    })
}

pub struct Owas;

impl Method for Owas {
    type Input = OwasInput;
    type Output = OwasOutput;

    fn validate(input: &Self::Input) -> Result<(), ErgoError> {
        if !(1..=4).contains(&input.back) {
            return Err(ErgoError::invalid("back", "kode punggung OWAS harus 1..=4"));
        }
        if !(1..=3).contains(&input.arms) {
            return Err(ErgoError::invalid("arms", "kode lengan OWAS harus 1..=3"));
        }
        if !(1..=7).contains(&input.legs) {
            return Err(ErgoError::invalid("legs", "kode kaki OWAS harus 1..=7"));
        }
        if !(1..=3).contains(&input.load) {
            return Err(ErgoError::invalid("load", "kode beban OWAS harus 1..=3"));
        }
        Ok(())
    }

    fn evaluate(input: &Self::Input) -> Result<Self::Output, ErgoError> {
        Self::validate(input)?;
        let cat = OWAS_TABLE
            .get(usize::from(input.back - 1))
            .and_then(|a| a.get(usize::from(input.arms - 1)))
            .and_then(|l| l.get(usize::from(input.legs - 1)))
            .and_then(|w| w.get(usize::from(input.load - 1)))
            .copied()
            .ok_or_else(|| ErgoError::out_of_bounds("OWAS_TABLE", "indeks di luar batas"))?;

        let action_enum = OwasActionCategory::from_code(cat)?;
        Ok(OwasOutput {
            code: format!("{}{}{}{}", input.back, input.arms, input.legs, input.load),
            back: input.back,
            arms: input.arms,
            legs: input.legs,
            load: input.load,
            action_category: cat,
            action_enum,
            action_label_id: action_enum.label_id().to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn exhaustive_owas_table_bounds() {
        for back in 1..=4u8 {
            for arms in 1..=3u8 {
                for legs in 1..=7u8 {
                    for load in 1..=3u8 {
                        let out = Owas::evaluate(&OwasInput {
                            back,
                            arms,
                            legs,
                            load,
                        })
                        .expect("valid OWAS cell");
                        assert!((1..=4).contains(&out.action_category));
                    }
                }
            }
        }
    }

    #[test]
    fn derive_from_angles_boundaries() {
        let base = OwasFromAnglesInput {
            trunk_flexion_deg: Deg(19.9),
            trunk_twist_or_side_deg: Deg(19.9),
            arms_at_or_above_shoulder_count: 0,
            stance: OwasStance::StandingBothLegs,
            knee_flexion_deg: Deg(29.9),
            load_kg: 10.0,
            thresholds: OwasAngleThresholds::default(),
        };
        let c1 = derive_owas_codes(&base).expect("valid");
        assert_eq!((c1.back, c1.arms, c1.legs, c1.load), (1, 1, 2, 1));

        let bent = OwasFromAnglesInput {
            trunk_flexion_deg: Deg(20.0),
            trunk_twist_or_side_deg: Deg(20.0),
            arms_at_or_above_shoulder_count: 2,
            stance: OwasStance::StandingBothLegs,
            knee_flexion_deg: Deg(30.0),
            load_kg: 20.1,
            thresholds: OwasAngleThresholds::default(),
        };
        let c2 = derive_owas_codes(&bent).expect("valid");
        assert_eq!((c2.back, c2.arms, c2.legs, c2.load), (4, 3, 4, 3));
    }

    proptest! {
        #[test]
        fn prop_increasing_load_never_decreases_owas_category(
            back in 1u8..=4,
            arms in 1u8..=3,
            legs in 1u8..=7,
            load1 in 1u8..=3,
            load2 in 1u8..=3,
        ) {
            let (lo, hi) = if load1 <= load2 { (load1, load2) } else { (load2, load1) };
            let r1 = Owas::evaluate(&OwasInput { back, arms, legs, load: lo }).expect("valid");
            let r2 = Owas::evaluate(&OwasInput { back, arms, legs, load: hi }).expect("valid");
            prop_assert!(r2.action_category >= r1.action_category);
        }
    }
}
