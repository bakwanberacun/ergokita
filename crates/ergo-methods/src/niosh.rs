use std::cmp::Ordering;

use ergo_core::{ErgoError, Method};
use serde::{Deserialize, Serialize};

pub const LOAD_CONSTANT_KG: f64 = 23.0;

/// Tabel FM: (frekuensi angkatan/menit, [<=1j V<75, <=1j V>=75, 1-2j V<75, 1-2j V>=75, 2-8j V<75, 2-8j V>=75])
pub const NIOSH_FM_TABLE: [(f64, [f64; 6]); 17] = [
    (0.2, [1.00, 1.00, 0.95, 0.95, 0.85, 0.85]),
    (0.5, [0.97, 0.97, 0.92, 0.92, 0.81, 0.81]),
    (1.0, [0.94, 0.94, 0.88, 0.88, 0.75, 0.75]),
    (2.0, [0.91, 0.91, 0.84, 0.84, 0.65, 0.65]),
    (3.0, [0.88, 0.88, 0.79, 0.79, 0.55, 0.55]),
    (4.0, [0.84, 0.84, 0.72, 0.72, 0.45, 0.45]),
    (5.0, [0.80, 0.80, 0.60, 0.60, 0.35, 0.35]),
    (6.0, [0.75, 0.75, 0.50, 0.50, 0.27, 0.27]),
    (7.0, [0.70, 0.70, 0.42, 0.42, 0.22, 0.22]),
    (8.0, [0.60, 0.60, 0.35, 0.35, 0.18, 0.18]),
    (9.0, [0.52, 0.52, 0.30, 0.30, 0.00, 0.15]),
    (10.0, [0.45, 0.45, 0.26, 0.26, 0.00, 0.13]),
    (11.0, [0.41, 0.41, 0.00, 0.23, 0.00, 0.00]),
    (12.0, [0.37, 0.37, 0.00, 0.21, 0.00, 0.00]),
    (13.0, [0.00, 0.34, 0.00, 0.00, 0.00, 0.00]),
    (14.0, [0.00, 0.31, 0.00, 0.00, 0.00, 0.00]),
    (15.0, [0.00, 0.28, 0.00, 0.00, 0.00, 0.00]),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NioshDuration {
    UpTo1Hour,
    From1To2Hours,
    From2To8Hours,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NioshCoupling {
    Good,
    Fair,
    Poor,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NioshInput {
    pub load_kg: f64,
    pub horizontal_cm: f64,
    pub vertical_cm: f64,
    pub distance_cm: f64,
    pub asymmetry_deg: f64,
    pub frequency_per_min: f64,
    pub duration: NioshDuration,
    pub coupling: NioshCoupling,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NioshOutput {
    pub load_constant_kg: f64,
    pub effective_h_cm: f64,
    pub effective_d_cm: f64,
    pub effective_f_per_min: f64,
    pub hm: f64,
    pub vm: f64,
    pub dm: f64,
    pub am: f64,
    pub fm: f64,
    pub cm: f64,
    pub firwl_kg: f64,
    pub rwl_kg: f64,
    pub fili: Option<f64>,
    pub li: Option<f64>,
    pub risk_label_id: String,
}

pub fn lookup_fm(frequency_per_min: f64, duration: NioshDuration, vertical_cm: f64) -> f64 {
    if frequency_per_min > 15.0 {
        return 0.0;
    }
    let f = frequency_per_min.max(0.2);
    let col = match (duration, vertical_cm >= 75.0) {
        (NioshDuration::UpTo1Hour, false) => 0,
        (NioshDuration::UpTo1Hour, true) => 1,
        (NioshDuration::From1To2Hours, false) => 2,
        (NioshDuration::From1To2Hours, true) => 3,
        (NioshDuration::From2To8Hours, false) => 4,
        (NioshDuration::From2To8Hours, true) => 5,
    };

    for pair in NIOSH_FM_TABLE.windows(2) {
        let (f0, row0) = pair[0];
        let (f1, row1) = pair[1];
        if (f0..=f1).contains(&f) {
            let t = (f - f0) / (f1 - f0);
            return row0[col] + (row1[col] - row0[col]) * t;
        }
    }
    NIOSH_FM_TABLE[NIOSH_FM_TABLE.len() - 1].1[col]
}

pub struct Niosh;

impl Method for Niosh {
    type Input = NioshInput;
    type Output = NioshOutput;

    fn validate(input: &Self::Input) -> Result<(), ErgoError> {
        let checks = [
            ("load_kg", input.load_kg),
            ("horizontal_cm", input.horizontal_cm),
            ("vertical_cm", input.vertical_cm),
            ("distance_cm", input.distance_cm),
            ("asymmetry_deg", input.asymmetry_deg),
            ("frequency_per_min", input.frequency_per_min),
        ];
        for (field, val) in checks {
            if !val.is_finite() || val < 0.0 {
                return Err(ErgoError::invalid(field, "harus bilangan terhingga >= 0"));
            }
        }
        Ok(())
    }

    fn evaluate(input: &Self::Input) -> Result<Self::Output, ErgoError> {
        Self::validate(input)?;

        let effective_h = input.horizontal_cm.max(25.0);
        let hm = if input.horizontal_cm > 63.0 {
            0.0
        } else {
            25.0 / effective_h
        };

        let vm = if input.vertical_cm > 175.0 {
            0.0
        } else {
            (1.0 - 0.003 * (input.vertical_cm - 75.0).abs()).max(0.0)
        };

        let effective_d = input.distance_cm.max(25.0);
        let dm = if input.distance_cm > 175.0 {
            0.0
        } else {
            0.82 + 4.5 / effective_d
        };

        let am = if input.asymmetry_deg > 135.0 {
            0.0
        } else {
            (1.0 - 0.0032 * input.asymmetry_deg).max(0.0)
        };

        let effective_f = input.frequency_per_min.max(0.2);
        let fm = lookup_fm(input.frequency_per_min, input.duration, input.vertical_cm);

        let cm = match input.coupling {
            NioshCoupling::Good => 1.00,
            NioshCoupling::Fair => {
                if input.vertical_cm < 75.0 {
                    0.95
                } else {
                    1.00
                }
            }
            NioshCoupling::Poor => 0.90,
        };

        let firwl_kg = LOAD_CONSTANT_KG * hm * vm * dm * am * cm;
        let rwl_kg = firwl_kg * fm;

        let fili = if firwl_kg > 0.0 {
            Some(input.load_kg / firwl_kg)
        } else {
            None
        };
        let li = if rwl_kg > 0.0 {
            Some(input.load_kg / rwl_kg)
        } else {
            None
        };

        let risk_label_id = match li {
            None => "Melebihi batas (RWL = 0 kg)".to_string(),
            Some(v) if v <= 1.0 => "Risiko rendah (LI <= 1,0)".to_string(),
            Some(v) if v <= 3.0 => "Risiko meningkat (1,0 < LI <= 3,0)".to_string(),
            Some(_) => "Risiko tinggi (LI > 3,0)".to_string(),
        };

        Ok(NioshOutput {
            load_constant_kg: LOAD_CONSTANT_KG,
            effective_h_cm: effective_h,
            effective_d_cm: effective_d,
            effective_f_per_min: effective_f,
            hm,
            vm,
            dm,
            am,
            fm,
            cm,
            firwl_kg,
            rwl_kg,
            fili,
            li,
            risk_label_id,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NioshSubtaskInput {
    pub task_name: String,
    pub input: NioshInput,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NioshCompositeInput {
    pub duration: NioshDuration,
    pub subtasks: Vec<NioshSubtaskInput>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NioshSubtaskBreakdown {
    pub rank: usize,
    pub task_name: String,
    pub single_task: NioshOutput,
    pub cumulative_freq_per_min: f64,
    pub fm_cum_current: f64,
    pub fm_cum_prev: Option<f64>,
    pub delta_li: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NioshCompositeOutput {
    pub ordered_subtasks: Vec<NioshSubtaskBreakdown>,
    pub cli: Option<f64>,
}

/// Evaluasi Composite Lifting Index (CLI) untuk multi-task NIOSH.
pub fn evaluate_composite(input: &NioshCompositeInput) -> Result<NioshCompositeOutput, ErgoError> {
    if input.subtasks.is_empty() {
        return Err(ErgoError::invalid(
            "subtasks",
            "minimal harus ada 1 subtugas",
        ));
    }

    let mut evaluated = Vec::with_capacity(input.subtasks.len());
    for st in &input.subtasks {
        let mut adjusted = st.input.clone();
        adjusted.duration = input.duration;
        let out = Niosh::evaluate(&adjusted)?;
        evaluated.push((st.task_name.clone(), adjusted, out));
    }

    // Urutkan menurut STLI dari besar ke kecil; None (RWL = 0 / tak hingga) ditempatkan paling atas.
    evaluated.sort_by(|a, b| match (a.2.li, b.2.li) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Less,
        (Some(_), None) => Ordering::Greater,
        (Some(la), Some(lb)) => lb.partial_cmp(&la).unwrap_or(Ordering::Equal),
    });

    let mut breakdown = Vec::with_capacity(evaluated.len());
    let mut cum_freq = 0.0;
    let mut cli_acc: Option<f64> = Some(0.0);

    for (idx, (name, st_input, out)) in evaluated.into_iter().enumerate() {
        let prev_freq = cum_freq;
        cum_freq += st_input.frequency_per_min;
        let fm_curr = lookup_fm(cum_freq, input.duration, st_input.vertical_cm);

        if idx == 0 {
            cli_acc = out.li;
            breakdown.push(NioshSubtaskBreakdown {
                rank: 1,
                task_name: name,
                single_task: out.clone(),
                cumulative_freq_per_min: cum_freq,
                fm_cum_current: fm_curr,
                fm_cum_prev: None,
                delta_li: out.li,
            });
        } else {
            let fm_prev = lookup_fm(prev_freq, input.duration, st_input.vertical_cm);
            let delta = match out.fili {
                Some(fili) if fm_curr > 0.0 && fm_prev > 0.0 => {
                    Some(fili * (1.0 / fm_curr - 1.0 / fm_prev))
                }
                _ => None,
            };
            cli_acc = match (cli_acc, delta) {
                (Some(acc), Some(d)) => Some(acc + d),
                _ => None,
            };
            breakdown.push(NioshSubtaskBreakdown {
                rank: idx + 1,
                task_name: name,
                single_task: out,
                cumulative_freq_per_min: cum_freq,
                fm_cum_current: fm_curr,
                fm_cum_prev: Some(fm_prev),
                delta_li: delta,
            });
        }
    }

    Ok(NioshCompositeOutput {
        ordered_subtasks: breakdown,
        cli: cli_acc,
    })
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn golden_case_niosh() {
        let out = Niosh::evaluate(&NioshInput {
            load_kg: 10.0,
            horizontal_cm: 40.0,
            vertical_cm: 50.0,
            distance_cm: 50.0,
            asymmetry_deg: 30.0,
            frequency_per_min: 1.0,
            duration: NioshDuration::UpTo1Hour,
            coupling: NioshCoupling::Fair,
        })
        .expect("golden NIOSH valid");

        assert!((out.hm - 0.625).abs() < 1e-9);
        assert!((out.vm - 0.925).abs() < 1e-9);
        assert!((out.dm - 0.91).abs() < 1e-9);
        assert!((out.am - 0.904).abs() < 1e-9);
        assert!((out.fm - 0.94).abs() < 1e-9);
        assert!((out.cm - 0.95).abs() < 1e-9);
        assert!((out.rwl_kg - 9.768).abs() < 0.001);
        let li = out.li.expect("LI finite");
        assert!((li - 1.024).abs() < 0.001);
    }

    #[test]
    fn niosh_fm_linear_interpolation_and_limits() {
        // Antara F=1 (0.94) dan F=2 (0.91) untuk <=1 jam -> F=1.5 harus 0.925
        let fm = lookup_fm(1.5, NioshDuration::UpTo1Hour, 50.0);
        assert!((fm - 0.925).abs() < 1e-9);
        // F < 0.2 dianggap 0.2
        assert!((lookup_fm(0.05, NioshDuration::UpTo1Hour, 50.0) - 1.00).abs() < 1e-9);
        // F > 15 -> 0
        assert!((lookup_fm(15.1, NioshDuration::UpTo1Hour, 100.0) - 0.0).abs() < 1e-9);
    }

    #[test]
    fn niosh_composite_cli_sorting_and_sum() {
        let t1 = NioshInput {
            load_kg: 10.0,
            horizontal_cm: 40.0,
            vertical_cm: 50.0,
            distance_cm: 50.0,
            asymmetry_deg: 30.0,
            frequency_per_min: 1.0,
            duration: NioshDuration::UpTo1Hour,
            coupling: NioshCoupling::Fair,
        };
        let t2 = NioshInput {
            load_kg: 15.0,
            horizontal_cm: 40.0,
            vertical_cm: 50.0,
            distance_cm: 50.0,
            asymmetry_deg: 0.0,
            frequency_per_min: 2.0,
            duration: NioshDuration::UpTo1Hour,
            coupling: NioshCoupling::Good,
        };
        let comp = evaluate_composite(&NioshCompositeInput {
            duration: NioshDuration::UpTo1Hour,
            subtasks: vec![
                NioshSubtaskInput {
                    task_name: "Tugas A".to_string(),
                    input: t1,
                },
                NioshSubtaskInput {
                    task_name: "Tugas B".to_string(),
                    input: t2,
                },
            ],
        })
        .expect("CLI valid");

        assert_eq!(comp.ordered_subtasks[0].task_name, "Tugas B");
        let stli1 = comp.ordered_subtasks[0].single_task.li.expect("finite");
        let cli = comp.cli.expect("finite");
        assert!(cli >= stli1);
    }

    proptest! {
        #[test]
        fn prop_increasing_load_never_decreases_niosh_li(
            h in 10.0f64..=63.0,
            v in 0.0f64..=175.0,
            d in 10.0f64..=175.0,
            a in 0.0f64..=135.0,
            f in 0.1f64..=8.0,
            load1 in 0.1f64..=50.0,
            load2 in 0.1f64..=50.0,
        ) {
            let (lo, hi) = if load1 <= load2 { (load1, load2) } else { (load2, load1) };
            let r1 = Niosh::evaluate(&NioshInput {
                load_kg: lo, horizontal_cm: h, vertical_cm: v, distance_cm: d,
                asymmetry_deg: a, frequency_per_min: f,
                duration: NioshDuration::UpTo1Hour, coupling: NioshCoupling::Fair,
            }).expect("valid");
            let r2 = Niosh::evaluate(&NioshInput {
                load_kg: hi, horizontal_cm: h, vertical_cm: v, distance_cm: d,
                asymmetry_deg: a, frequency_per_min: f,
                duration: NioshDuration::UpTo1Hour, coupling: NioshCoupling::Fair,
            }).expect("valid");
            if let (Some(li1), Some(li2)) = (r1.li, r2.li) {
                prop_assert!(li2 >= li1);
            }
        }
    }
}
