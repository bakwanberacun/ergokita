use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

use ergo_core::SCREENING_DISCLAIMER_ID;
use ergo_methods::niosh::NioshOutput;
use ergo_methods::owas::{OwasActionCategory, OwasOutput};
use ergo_methods::reba::{RebaOutput, RebaRiskLevel};
use ergo_methods::rula::{RulaActionLevel, RulaOutput, SegmentBreakdown};
use printpdf::{BuiltinFont, Mm, PdfDocument};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ReportError {
    #[error("Kesalahan I/O file laporan: {0}")]
    Io(#[from] std::io::Error),

    #[error("Kesalahan pembuatan PDF: {0}")]
    Pdf(#[from] printpdf::Error),

    #[error("Kesalahan penulisan CSV: {0}")]
    Csv(#[from] csv::Error),

    #[error("Kesalahan serialisasi JSON: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RiskColor {
    Green,
    Yellow,
    Orange,
    Red,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportMeta {
    pub project_name: String,
    pub company: String,
    pub task_name: String,
    pub workstation: String,
    pub notes: String,
    pub side: String,
    pub assessor: String,
    pub assessed_at: String,
    pub method_version: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BreakdownRow {
    pub segment: String,
    pub raw_and_rounded: String,
    pub base_score: String,
    pub adjustments: String,
    pub final_value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComparisonSummary {
    pub before_label: String,
    pub before_score: String,
    pub before_risk: String,
    pub after_label: String,
    pub after_score: String,
    pub after_risk: String,
    pub delta_note: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssessmentReportData {
    pub meta: ReportMeta,
    pub method: String,
    pub final_score_text: String,
    pub risk_level_text: String,
    pub risk_color: RiskColor,
    pub recommendation: String,
    pub breakdown: Vec<BreakdownRow>,
    pub table_lookups: Vec<String>,
    pub comparison: Option<ComparisonSummary>,
    pub disclaimer: String,
}

fn format_segment_row(label: &str, seg: &SegmentBreakdown) -> BreakdownRow {
    let raw_and_rounded = match (seg.raw_angle_deg, seg.rounded_angle_deg) {
        (Some(raw), Some(rnd)) => format!("{raw:.1}° (bulat {rnd:.1}°)"),
        _ => "-".to_string(),
    };
    let adjustments = if seg.adjustments.is_empty() {
        "Tidak ada".to_string()
    } else {
        seg.adjustments
            .iter()
            .map(|a| format!("{} ({:+})", a.label, a.delta))
            .collect::<Vec<_>>()
            .join(", ")
    };
    BreakdownRow {
        segment: label.to_string(),
        raw_and_rounded,
        base_score: seg.base_score.to_string(),
        adjustments,
        final_value: seg.final_score.to_string(),
    }
}

pub fn build_rula_report(meta: ReportMeta, out: &RulaOutput) -> AssessmentReportData {
    let (risk_color, recommendation) = match out.summary.action_level {
        RulaActionLevel::Acceptable => (
            RiskColor::Green,
            "Postur dapat diterima selama tidak dipertahankan atau diulang terlalu lama.",
        ),
        RulaActionLevel::InvestigateFurther => (
            RiskColor::Yellow,
            "Selidiki lebih lanjut; pertimbangkan perbaikan stasiun kerja atau rotasi tugas.",
        ),
        RulaActionLevel::InvestigateAndChangeSoon => (
            RiskColor::Orange,
            "Selidiki dan lakukan perubahan ergonomi dalam waktu dekat.",
        ),
        RulaActionLevel::ChangeNow => (
            RiskColor::Red,
            "Segera lakukan tindakan perbaikan postur, beban, atau desain kerja.",
        ),
    };

    AssessmentReportData {
        meta,
        method: "RULA".to_string(),
        final_score_text: format!("{} / 7", out.summary.final_score),
        risk_level_text: out.summary.action_label_id.clone(),
        risk_color,
        recommendation: recommendation.to_string(),
        breakdown: vec![
            format_segment_row("Lengan atas", &out.upper_arm),
            format_segment_row("Lengan bawah", &out.lower_arm),
            format_segment_row("Pergelangan", &out.wrist),
            format_segment_row("Putaran pergelangan", &out.wrist_twist),
            format_segment_row("Leher", &out.neck),
            format_segment_row("Batang tubuh", &out.trunk),
            format_segment_row("Kaki", &out.legs),
        ],
        table_lookups: vec![
            format!("Tabel A = {}", out.summary.table_a),
            format!(
                "Skor C = Tabel A ({}) + Otot ({}) + Beban ({}) => {} (maks 8)",
                out.summary.table_a, out.summary.muscle_a, out.summary.load_a, out.summary.score_c
            ),
            format!("Tabel B = {}", out.summary.table_b),
            format!(
                "Skor D = Tabel B ({}) + Otot ({}) + Beban ({}) => {} (maks 7)",
                out.summary.table_b, out.summary.muscle_b, out.summary.load_b, out.summary.score_d
            ),
            format!(
                "Tabel C [C={}, D={}] => Skor Akhir {}",
                out.summary.score_c, out.summary.score_d, out.summary.final_score
            ),
        ],
        comparison: None,
        disclaimer: SCREENING_DISCLAIMER_ID.to_string(),
    }
}

pub fn build_reba_report(meta: ReportMeta, out: &RebaOutput) -> AssessmentReportData {
    let (risk_color, recommendation) = match out.summary.risk_level {
        RebaRiskLevel::Negligible => (
            RiskColor::Green,
            "Risiko dapat diabaikan; tidak diperlukan tindakan segera.",
        ),
        RebaRiskLevel::Low => (
            RiskColor::Green,
            "Risiko rendah; perubahan mungkin diperlukan bila paparan meningkat.",
        ),
        RebaRiskLevel::Medium => (
            RiskColor::Yellow,
            "Risiko sedang; lakukan investigasi lanjutan dan rencanakan perbaikan.",
        ),
        RebaRiskLevel::High => (
            RiskColor::Orange,
            "Risiko tinggi; lakukan investigasi dan implementasikan perbaikan segera.",
        ),
        RebaRiskLevel::VeryHigh => (
            RiskColor::Red,
            "Risiko sangat tinggi; implementasikan tindakan pengendalian sekarang juga.",
        ),
    };

    AssessmentReportData {
        meta,
        method: "REBA".to_string(),
        final_score_text: format!("{} / 15", out.summary.final_score),
        risk_level_text: out.summary.risk_label_id.clone(),
        risk_color,
        recommendation: recommendation.to_string(),
        breakdown: vec![
            format_segment_row("Leher", &out.neck),
            format_segment_row("Batang tubuh", &out.trunk),
            format_segment_row("Kaki & Lutut", &out.legs),
            format_segment_row("Lengan atas", &out.upper_arm),
            format_segment_row("Lengan bawah", &out.lower_arm),
            format_segment_row("Pergelangan", &out.wrist),
        ],
        table_lookups: vec![
            format!(
                "Tabel A = {} + Beban ({}) => Skor A = {}",
                out.summary.table_a, out.summary.load_total, out.summary.score_a
            ),
            format!(
                "Tabel B = {} + Coupling ({}) => Skor B = {}",
                out.summary.table_b, out.summary.coupling, out.summary.score_b
            ),
            format!(
                "Tabel C [A={}, B={}] = {} + Aktivitas ({}) => Skor Akhir {}",
                out.summary.score_a,
                out.summary.score_b,
                out.summary.table_c,
                out.summary.activity,
                out.summary.final_score
            ),
        ],
        comparison: None,
        disclaimer: SCREENING_DISCLAIMER_ID.to_string(),
    }
}

pub fn build_owas_report(meta: ReportMeta, out: &OwasOutput) -> AssessmentReportData {
    let (risk_color, recommendation) = match out.action_enum {
        OwasActionCategory::Cat1NoAction => (
            RiskColor::Green,
            "Postur kerja normal; tidak diperlukan tindakan perbaikan.",
        ),
        OwasActionCategory::Cat2NearFuture => (
            RiskColor::Yellow,
            "Postur berpotensi membebani muskuloskeletal; perbaiki dalam waktu dekat.",
        ),
        OwasActionCategory::Cat3AsSoonAsPossible => (
            RiskColor::Orange,
            "Postur berdampak merugikan; perbaiki secepat mungkin.",
        ),
        OwasActionCategory::Cat4Immediately => (
            RiskColor::Red,
            "Postur sangat membebani; lakukan tindakan perbaikan sekarang juga.",
        ),
    };

    AssessmentReportData {
        meta,
        method: "OWAS".to_string(),
        final_score_text: format!("Kategori {} (Kode {})", out.action_category, out.code),
        risk_level_text: out.action_label_id.clone(),
        risk_color,
        recommendation: recommendation.to_string(),
        breakdown: vec![
            BreakdownRow {
                segment: "Punggung".to_string(),
                raw_and_rounded: "-".to_string(),
                base_score: out.back.to_string(),
                adjustments: "-".to_string(),
                final_value: out.back.to_string(),
            },
            BreakdownRow {
                segment: "Lengan".to_string(),
                raw_and_rounded: "-".to_string(),
                base_score: out.arms.to_string(),
                adjustments: "-".to_string(),
                final_value: out.arms.to_string(),
            },
            BreakdownRow {
                segment: "Kaki".to_string(),
                raw_and_rounded: "-".to_string(),
                base_score: out.legs.to_string(),
                adjustments: "-".to_string(),
                final_value: out.legs.to_string(),
            },
            BreakdownRow {
                segment: "Beban".to_string(),
                raw_and_rounded: "-".to_string(),
                base_score: out.load.to_string(),
                adjustments: "-".to_string(),
                final_value: out.load.to_string(),
            },
        ],
        table_lookups: vec![format!(
            "Lookup OWAS_TABLE[punggung={}, lengan={}, kaki={}, beban={}] => Kategori {}",
            out.back, out.arms, out.legs, out.load, out.action_category
        )],
        comparison: None,
        disclaimer: SCREENING_DISCLAIMER_ID.to_string(),
    }
}

pub fn build_niosh_report(meta: ReportMeta, out: &NioshOutput) -> AssessmentReportData {
    let (risk_color, recommendation) = match out.li {
        None => (
            RiskColor::Red,
            "RWL = 0 kg karena parameter melebihi batas aman; wajib desain ulang tugas angkat.",
        ),
        Some(li) if li <= 1.0 => (
            RiskColor::Green,
            "Lifting Index <= 1,0; risiko cedera punggung bawah relatif rendah bagi sebagian besar pekerja.",
        ),
        Some(li) if li <= 3.0 => (
            RiskColor::Orange,
            "Lifting Index antara 1,0 dan 3,0; kurangi jarak horizontal, beban, asimetri, atau frekuensi.",
        ),
        Some(_) => (
            RiskColor::Red,
            "Lifting Index > 3,0; risiko tinggi, gunakan alat bantu angkat atau ubah tata letak segera.",
        ),
    };

    let li_text = match out.li {
        Some(v) => format!("{v:.3}"),
        None => "Tak terdefinisi (RWL = 0)".to_string(),
    };

    AssessmentReportData {
        meta,
        method: "NIOSH".to_string(),
        final_score_text: format!("RWL = {:.3} kg | LI = {li_text}", out.rwl_kg),
        risk_level_text: out.risk_label_id.clone(),
        risk_color,
        recommendation: recommendation.to_string(),
        breakdown: vec![
            BreakdownRow {
                segment: "HM (Horizontal)".to_string(),
                raw_and_rounded: format!("H efektif = {:.1} cm", out.effective_h_cm),
                base_score: format!("{:.3}", out.hm),
                adjustments: "25 / H (H>63 => 0)".to_string(),
                final_value: format!("{:.3}", out.hm),
            },
            BreakdownRow {
                segment: "VM (Vertikal)".to_string(),
                raw_and_rounded: "1 - 0,003*|V-75|".to_string(),
                base_score: format!("{:.3}", out.vm),
                adjustments: "V>175 => 0".to_string(),
                final_value: format!("{:.3}", out.vm),
            },
            BreakdownRow {
                segment: "DM (Jarak)".to_string(),
                raw_and_rounded: format!("D efektif = {:.1} cm", out.effective_d_cm),
                base_score: format!("{:.3}", out.dm),
                adjustments: "0,82 + 4,5/D (D>175 => 0)".to_string(),
                final_value: format!("{:.3}", out.dm),
            },
            BreakdownRow {
                segment: "AM (Asimetri)".to_string(),
                raw_and_rounded: "1 - 0,0032*A".to_string(),
                base_score: format!("{:.3}", out.am),
                adjustments: "A>135° => 0".to_string(),
                final_value: format!("{:.3}", out.am),
            },
            BreakdownRow {
                segment: "FM (Frekuensi)".to_string(),
                raw_and_rounded: format!("F efektif = {:.2}/mnt", out.effective_f_per_min),
                base_score: format!("{:.3}", out.fm),
                adjustments: "Interpolasi tabel FM".to_string(),
                final_value: format!("{:.3}", out.fm),
            },
            BreakdownRow {
                segment: "CM (Coupling)".to_string(),
                raw_and_rounded: "Pegangan".to_string(),
                base_score: format!("{:.3}", out.cm),
                adjustments: "Baik/Cukup/Buruk".to_string(),
                final_value: format!("{:.3}", out.cm),
            },
        ],
        table_lookups: vec![
            format!(
                "FIRWL = 23 x {:.3} x {:.3} x {:.3} x {:.3} x {:.3} = {:.3} kg",
                out.hm, out.vm, out.dm, out.am, out.cm, out.firwl_kg
            ),
            format!(
                "RWL = FIRWL ({:.3}) x FM ({:.3}) = {:.3} kg",
                out.firwl_kg, out.fm, out.rwl_kg
            ),
            format!("LI = Beban / RWL = {li_text}"),
        ],
        comparison: None,
        disclaimer: SCREENING_DISCLAIMER_ID.to_string(),
    }
}

/// Pastikan teks aman untuk font bawaan Helvetica (WinAnsi) agar tidak ada karakter hilang.
fn pdf_safe(text: &str) -> String {
    text.replace('°', " deg")
        .replace('≤', "<=")
        .replace('≥', ">=")
        .replace('≈', "~")
        .replace(['—', '–'], "-")
}

fn wrap_text(text: &str, max_chars: usize) -> Vec<String> {
    let clean = pdf_safe(text);
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in clean.split_whitespace() {
        if current.is_empty() {
            current.push_str(word);
        } else if current.len() + 1 + word.len() <= max_chars {
            current.push(' ');
            current.push_str(word);
        } else {
            lines.push(current);
            current = word.to_string();
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

pub fn generate_pdf_bytes(report: &AssessmentReportData) -> Result<Vec<u8>, ReportError> {
    let title = format!("Laporan ErgoKita - {}", report.method);
    let (doc, first_page, first_layer) =
        PdfDocument::new(pdf_safe(&title), Mm(210.0), Mm(297.0), "Layer 1");
    let font_regular = doc.add_builtin_font(BuiltinFont::Helvetica)?;
    let font_bold = doc.add_builtin_font(BuiltinFont::HelveticaBold)?;

    let mut page_idx = first_page;
    let mut layer_idx = first_layer;
    let mut y: f32 = 280.0;

    let mut write_line = |text: &str, size: f32, bold: bool, step_mm: f32| {
        if text.is_empty() {
            y -= step_mm;
            return;
        }
        if y < 22.0 {
            let (new_page, new_layer) = doc.add_page(Mm(210.0), Mm(297.0), "Layer 1");
            page_idx = new_page;
            layer_idx = new_layer;
            y = 280.0;
        }
        let layer = doc.get_page(page_idx).get_layer(layer_idx);
        let font = if bold { &font_bold } else { &font_regular };
        layer.use_text(pdf_safe(text), size, Mm(18.0), Mm(y), font);
        y -= step_mm;
    };

    // Judul
    write_line(
        &format!("LAPORAN ANALISIS ERGONOMI - {}", report.method),
        15.0,
        true,
        8.0,
    );
    write_line(
        "Dibuat secara lokal menggunakan ErgoKita (Alat Skrining Ergonomi)",
        9.0,
        false,
        8.0,
    );

    // Identitas
    write_line("1. IDENTITAS ASESMEN", 11.5, true, 6.0);
    let meta_lines = [
        format!("Proyek      : {}", report.meta.project_name),
        format!("Perusahaan  : {}", report.meta.company),
        format!("Tugas       : {}", report.meta.task_name),
        format!("Stasiun     : {}", report.meta.workstation),
        format!("Sisi Tubuh  : {}", report.meta.side),
        format!("Penilai     : {}", report.meta.assessor),
        format!("Tanggal     : {}", report.meta.assessed_at),
        format!("Versi Metode: {}", report.meta.method_version),
    ];
    for line in &meta_lines {
        write_line(line, 9.5, false, 5.0);
    }
    if !report.meta.notes.trim().is_empty() {
        for wrapped in wrap_text(&format!("Catatan     : {}", report.meta.notes), 86) {
            write_line(&wrapped, 9.5, false, 5.0);
        }
    }
    write_line("", 0.0, false, 3.0);

    // Ringkasan Skor
    write_line("2. RINGKASAN HASIL & REKOMENDASI", 11.5, true, 6.0);
    write_line(
        &format!("Skor Akhir    : {}", report.final_score_text),
        10.5,
        true,
        5.5,
    );
    write_line(
        &format!("Tingkat Risiko: {}", report.risk_level_text),
        10.0,
        true,
        5.5,
    );
    for wrapped in wrap_text(&format!("Rekomendasi   : {}", report.recommendation), 86) {
        write_line(&wrapped, 9.5, false, 5.0);
    }
    write_line("", 0.0, false, 3.0);

    // Rincian Segmen
    write_line("3. RINCIAN PER SEGMEN / FAKTOR", 11.5, true, 6.0);
    for row in &report.breakdown {
        let entry = format!(
            "- {}: Input={} | Dasar={} | Penyesuaian={} | Akhir={}",
            row.segment, row.raw_and_rounded, row.base_score, row.adjustments, row.final_value
        );
        for wrapped in wrap_text(&entry, 88) {
            write_line(&wrapped, 9.0, false, 4.8);
        }
    }
    write_line("", 0.0, false, 3.0);

    // Penelusuran Tabel
    write_line("4. PENELUSURAN LOOKUP TABEL & PERHITUNGAN", 11.5, true, 6.0);
    for step in &report.table_lookups {
        for wrapped in wrap_text(&format!("* {step}"), 88) {
            write_line(&wrapped, 9.0, false, 4.8);
        }
    }

    // Perbandingan (opsional)
    if let Some(cmp) = &report.comparison {
        write_line("", 0.0, false, 3.0);
        write_line(
            "5. PERBANDINGAN SEBELUM VS SESUDAH PERBAIKAN",
            11.5,
            true,
            6.0,
        );
        write_line(
            &format!(
                "Sebelum ({}) : {} - {}",
                cmp.before_label, cmp.before_score, cmp.before_risk
            ),
            9.5,
            false,
            5.0,
        );
        write_line(
            &format!(
                "Sesudah ({}) : {} - {}",
                cmp.after_label, cmp.after_score, cmp.after_risk
            ),
            9.5,
            false,
            5.0,
        );
        for wrapped in wrap_text(&format!("Ringkasan perubahan: {}", cmp.delta_note), 86) {
            write_line(&wrapped, 9.5, true, 5.0);
        }
    }

    // Disclaimer
    write_line("", 0.0, false, 6.0);
    write_line("CATATAN BATASAN PENGGUNAAN:", 9.5, true, 5.0);
    for wrapped in wrap_text(&report.disclaimer, 88) {
        write_line(&wrapped, 8.5, false, 4.5);
    }

    let mut buf = BufWriter::new(Vec::new());
    doc.save(&mut buf)?;
    buf.into_inner()
        .map_err(|e| ReportError::Io(e.into_error()))
}

pub fn export_pdf(
    report: &AssessmentReportData,
    path: impl AsRef<Path>,
) -> Result<(), ReportError> {
    let bytes = generate_pdf_bytes(report)?;
    std::fs::write(path, bytes)?;
    Ok(())
}

pub fn export_csv(
    reports: &[AssessmentReportData],
    path: impl AsRef<Path>,
) -> Result<(), ReportError> {
    let mut wtr = csv::Writer::from_path(path)?;
    wtr.write_record([
        "Proyek",
        "Perusahaan",
        "Tugas",
        "Stasiun",
        "Metode",
        "Sisi",
        "Penilai",
        "Tanggal",
        "Versi",
        "Skor_Akhir",
        "Tingkat_Risiko",
        "Rekomendasi",
    ])?;
    for r in reports {
        wtr.write_record([
            &r.meta.project_name,
            &r.meta.company,
            &r.meta.task_name,
            &r.meta.workstation,
            &r.method,
            &r.meta.side,
            &r.meta.assessor,
            &r.meta.assessed_at,
            &r.meta.method_version,
            &r.final_score_text,
            &r.risk_level_text,
            &r.recommendation,
        ])?;
    }
    wtr.flush()?;
    Ok(())
}

pub fn export_json(
    report: &AssessmentReportData,
    path: impl AsRef<Path>,
) -> Result<(), ReportError> {
    let file = File::create(path)?;
    let writer = BufWriter::new(file);
    serde_json::to_writer_pretty(writer, report)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use ergo_core::{Deg, Method, NeutralTolerance};
    use ergo_methods::rula::{Rula, RulaInput, RulaLegs, RulaLoad, RulaMuscleUse, RulaWristTwist};

    use super::*;

    fn sample_report() -> AssessmentReportData {
        let out = Rula::evaluate(&RulaInput {
            upper_arm_deg: Deg(50.0),
            shoulder_raised: false,
            upper_arm_abducted: false,
            arm_supported: false,
            lower_arm_deg: Deg(45.0),
            lower_arm_across_midline_or_out: false,
            wrist_deg: Deg(20.0),
            wrist_radial_ulnar_deviation: false,
            wrist_twist: RulaWristTwist::MidRange,
            neck_deg: Deg(25.0),
            neck_twisted: false,
            neck_side_bent: false,
            trunk_deg: Deg(30.0),
            trunk_well_supported_sitting: false,
            trunk_twisted: false,
            trunk_side_bent: false,
            legs: RulaLegs::SupportedBalanced,
            muscle_arm_wrist: RulaMuscleUse {
                static_duration_min: 2.0,
                static_threshold_min: 1.0,
                repetitions_per_min: 0.0,
            },
            load_arm_wrist: RulaLoad::IntermittentUnder2Kg,
            muscle_neck_trunk_leg: RulaMuscleUse {
                static_duration_min: 2.0,
                static_threshold_min: 1.0,
                repetitions_per_min: 0.0,
            },
            load_neck_trunk_leg: RulaLoad::IntermittentUnder2Kg,
            tolerance: NeutralTolerance::default(),
        })
        .expect("valid RULA");

        build_rula_report(
            ReportMeta {
                project_name: "Proyek Uji".to_string(),
                company: "PT Ergo".to_string(),
                task_name: "Perakitan".to_string(),
                workstation: "Lini 1".to_string(),
                notes: "Tes otomatis".to_string(),
                side: "kanan".to_string(),
                assessor: "Penguji".to_string(),
                assessed_at: "2026-12-29 10:00:00".to_string(),
                method_version: "rula-1993-v1".to_string(),
            },
            &out,
        )
    }

    #[test]
    fn pdf_bytes_have_valid_header() {
        let report = sample_report();
        let bytes = generate_pdf_bytes(&report).expect("generate PDF");
        assert!(bytes.starts_with(b"%PDF-"));
        assert!(bytes.len() > 500);
    }

    #[test]
    fn csv_and_json_export_roundtrip() {
        let report = sample_report();
        let dir = std::env::temp_dir();
        let csv_path = dir.join("ergokita_test_export.csv");
        let json_path = dir.join("ergokita_test_export.json");

        export_csv(std::slice::from_ref(&report), &csv_path).expect("export csv");
        export_json(&report, &json_path).expect("export json");

        let csv_text = std::fs::read_to_string(&csv_path).expect("read csv");
        assert!(csv_text.contains("Proyek Uji"));
        assert!(csv_text.contains("RULA"));

        let json_text = std::fs::read_to_string(&json_path).expect("read json");
        let parsed: AssessmentReportData = serde_json::from_str(&json_text).expect("valid json");
        assert_eq!(parsed.method, "RULA");
        assert_eq!(parsed.final_score_text, "6 / 7");

        let _ = std::fs::remove_file(csv_path);
        let _ = std::fs::remove_file(json_path);
    }
}
