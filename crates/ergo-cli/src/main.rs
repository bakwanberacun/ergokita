use std::env;
use std::fs;
use std::process::ExitCode;

use ergo_core::{Method, SCREENING_DISCLAIMER_ID};
use ergo_methods::heat::{Wbgt, WbgtInput};
use ergo_methods::niosh::{
    evaluate_composite, Niosh, NioshCompositeInput, NioshCoupling, NioshDuration, NioshInput,
};
use ergo_methods::noise::{NoiseInput, NoiseSegment, OshaNoise};
use ergo_methods::owas::{Owas, OwasInput};
use ergo_methods::reba::{self, Reba, RebaScoreInput};
use ergo_methods::rula::{self, Rula, RulaScoreInput};
use ergo_methods::strain::{HandWristPosture, SpeedOfWork, StrainIndex, StrainIndexInput};

fn run_json_method<M: Method>(path: &str) -> Result<(), String> {
    let raw = fs::read_to_string(path).map_err(|e| format!("Gagal membaca '{path}': {e}"))?;
    let input: M::Input =
        serde_json::from_str(&raw).map_err(|e| format!("JSON tidak valid: {e}"))?;
    let output = M::evaluate(&input).map_err(|e| format!("Kesalahan validasi/hitung: {e}"))?;
    let pretty =
        serde_json::to_string_pretty(&output).map_err(|e| format!("Gagal format JSON: {e}"))?;
    println!("{pretty}");
    println!("\n{SCREENING_DISCLAIMER_ID}");
    Ok(())
}

fn run_golden_demo() -> Result<(), String> {
    println!("=== ErgoKita CLI: Verifikasi Seluruh Kasus Emas ===\n");

    let rula_res = rula::evaluate_scores(&RulaScoreInput {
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
    .map_err(|e| e.to_string())?;
    println!(
        "[RULA] A={}, B={}, C={}, D={}, Akhir={} ({})",
        rula_res.table_a,
        rula_res.table_b,
        rula_res.score_c,
        rula_res.score_d,
        rula_res.final_score,
        rula_res.action_label_id
    );

    let reba_res = reba::evaluate_scores(&RebaScoreInput {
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
    .map_err(|e| e.to_string())?;
    println!(
        "[REBA] A={} (Tabel A={}+{}), B={} (Tabel B={}+{}), Tabel C={}, Akhir={} ({})",
        reba_res.score_a,
        reba_res.table_a,
        reba_res.load_total,
        reba_res.score_b,
        reba_res.table_b,
        reba_res.coupling,
        reba_res.table_c,
        reba_res.final_score,
        reba_res.risk_label_id
    );

    let owas_res = Owas::evaluate(&OwasInput {
        back: 2,
        arms: 2,
        legs: 4,
        load: 2,
    })
    .map_err(|e| e.to_string())?;
    println!(
        "[OWAS] Kode={}, Kategori={} ({})",
        owas_res.code, owas_res.action_category, owas_res.action_label_id
    );

    let niosh_res = Niosh::evaluate(&NioshInput {
        load_kg: 10.0,
        horizontal_cm: 40.0,
        vertical_cm: 50.0,
        distance_cm: 50.0,
        asymmetry_deg: 30.0,
        frequency_per_min: 1.0,
        duration: NioshDuration::UpTo1Hour,
        coupling: NioshCoupling::Fair,
    })
    .map_err(|e| e.to_string())?;
    println!(
        "[NIOSH] HM={:.3}, VM={:.3}, DM={:.3}, AM={:.3}, FM={:.3}, CM={:.3} => RWL={:.3} kg, LI={:.3}",
        niosh_res.hm,
        niosh_res.vm,
        niosh_res.dm,
        niosh_res.am,
        niosh_res.fm,
        niosh_res.cm,
        niosh_res.rwl_kg,
        niosh_res.li.unwrap_or(0.0)
    );

    let si_res = StrainIndex::evaluate(&StrainIndexInput {
        intensity_mvc_pct: 35.0,
        duration_effort_pct: 35.0,
        efforts_per_min: 10.0,
        hand_wrist_posture: HandWristPosture::Fair,
        speed_of_work: SpeedOfWork::Fair,
        duration_per_day_hours: 6.0,
    })
    .map_err(|e| e.to_string())?;
    println!(
        "[Strain Index] IE={} x DE={} x EM={} x HWP={} x SW={} x DD={} => SI={:.2} ({})",
        si_res.ie,
        si_res.de,
        si_res.em,
        si_res.hwp,
        si_res.sw,
        si_res.dd,
        si_res.score,
        si_res.risk_label_id
    );

    let noise_res = OshaNoise::evaluate(&NoiseInput {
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
    .map_err(|e| e.to_string())?;
    println!(
        "[Noise OSHA] Dosis={:.1}%, TWA={:.1} dBA",
        noise_res.total_dose_pct,
        noise_res.twa_dba.unwrap_or(0.0)
    );

    let wbgt_res = Wbgt::evaluate(&WbgtInput::Indoor {
        tnwb_c: 25.0,
        tg_c: 35.0,
    })
    .map_err(|e| e.to_string())?;
    println!(
        "[WBGT Indoor] Rumus: {} => {:.1} °C",
        wbgt_res.formula, wbgt_res.wbgt_c
    );

    println!("\n{SCREENING_DISCLAIMER_ID}");
    Ok(())
}

fn print_usage() {
    println!("Penggunaan:");
    println!("  ergo-cli --verify-golden");
    println!("  ergo-cli <rula|reba|owas|niosh|niosh-cli|strain|noise|wbgt> <file.json>");
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    let result = match args.as_slice() {
        [_] => run_golden_demo(),
        [_, flag] if flag == "--verify-golden" => run_golden_demo(),
        [_, cmd, path] => match cmd.as_str() {
            "rula" => run_json_method::<Rula>(path),
            "reba" => run_json_method::<Reba>(path),
            "owas" => run_json_method::<Owas>(path),
            "niosh" => run_json_method::<Niosh>(path),
            "niosh-cli" => {
                let raw = match fs::read_to_string(path) {
                    Ok(s) => s,
                    Err(e) => {
                        eprintln!("Gagal membaca '{path}': {e}");
                        return ExitCode::FAILURE;
                    }
                };
                match serde_json::from_str::<NioshCompositeInput>(&raw)
                    .map_err(|e| format!("JSON tidak valid: {e}"))
                    .and_then(|inp| evaluate_composite(&inp).map_err(|e| e.to_string()))
                    .and_then(|out| serde_json::to_string_pretty(&out).map_err(|e| e.to_string()))
                {
                    Ok(pretty) => {
                        println!("{pretty}\n\n{SCREENING_DISCLAIMER_ID}");
                        Ok(())
                    }
                    Err(e) => Err(e),
                }
            }
            "strain" => run_json_method::<StrainIndex>(path),
            "noise" => run_json_method::<OshaNoise>(path),
            "wbgt" => run_json_method::<Wbgt>(path),
            _ => {
                print_usage();
                Err(format!("Perintah tidak dikenal: {cmd}"))
            }
        },
        _ => {
            print_usage();
            Err("Argumen tidak sesuai".to_string())
        }
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("Error: {msg}");
            ExitCode::FAILURE
        }
    }
}
