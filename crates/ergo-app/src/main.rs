mod diagram;
mod i18n;
mod photo_editor;

use chrono::Local;
use diagram::{draw_niosh_diagram, draw_posture_diagram, PostureAngles};
use eframe::egui;
use egui::{Color32, RichText};
use ergo_core::{Deg, Method, NeutralTolerance};
use ergo_methods::niosh::{Niosh, NioshCoupling, NioshDuration, NioshInput, NioshOutput};
use ergo_methods::owas::{
    derive_owas_codes, Owas, OwasAngleThresholds, OwasFromAnglesInput, OwasInput, OwasOutput,
    OwasStance,
};
use ergo_methods::reba::{
    Reba, RebaActivity, RebaCoupling, RebaInput, RebaLegsBase, RebaLoad, RebaOutput,
};
use ergo_methods::rula::{
    Rula, RulaInput, RulaLegs, RulaLoad, RulaMuscleUse, RulaOutput, RulaWristTwist,
};
use ergo_report::{
    build_niosh_report, build_owas_report, build_reba_report, build_rula_report, export_csv,
    export_json, export_pdf, AssessmentReportData, ComparisonSummary, ReportMeta, RiskColor,
};
use ergo_storage::{
    Assessment, BodySide, MethodKind, NewAssessment, NewProject, NewTask, Project, Storage, Task,
};
use i18n::{tr, Lang};
use photo_editor::{ApplyTarget, PhotoEditorAction, PhotoEditorState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveTab {
    Assessment,
    PhotoEditor,
    Compare,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OwasMode {
    ManualCodes,
    FromAngles,
}

struct ErgoApp {
    lang: Lang,
    db: Option<Storage>,
    status_msg: Option<(bool, String)>,

    // Navigasi Proyek -> Tugas -> Asesmen
    projects: Vec<Project>,
    selected_project_id: Option<i64>,
    new_project_name: String,
    new_project_company: String,

    tasks: Vec<Task>,
    selected_task_id: Option<i64>,
    new_task_name: String,
    new_task_workstation: String,
    new_task_notes: String,

    assessments: Vec<Assessment>,

    // State layar utama
    active_tab: ActiveTab,
    selected_method: MethodKind,
    selected_side: BodySide,
    assessor_name: String,
    wizard_step: usize,

    // State form manual tiap metode
    rula_input: RulaInput,
    reba_input: RebaInput,
    owas_mode: OwasMode,
    owas_input: OwasInput,
    owas_angles_input: OwasFromAnglesInput,
    niosh_input: NioshInput,

    // State Editor Foto (Tahap 3)
    photo_editor: PhotoEditorState,

    // State perbandingan Sebelum vs Sesudah
    compare_before_id: Option<i64>,
    compare_after_id: Option<i64>,
}

impl ErgoApp {
    fn new() -> Self {
        let (db, status_msg) = match Storage::open("ergokita.db") {
            Ok(s) => (
                Some(s),
                Some((false, "Basis data lokal siap: ergokita.db".to_string())),
            ),
            Err(e) => (
                None,
                Some((true, format!("Gagal membuka ergokita.db: {e}"))),
            ),
        };

        let mut app = Self {
            lang: Lang::Id,
            db,
            status_msg,
            projects: Vec::new(),
            selected_project_id: None,
            new_project_name: String::new(),
            new_project_company: String::new(),
            tasks: Vec::new(),
            selected_task_id: None,
            new_task_name: String::new(),
            new_task_workstation: String::new(),
            new_task_notes: String::new(),
            assessments: Vec::new(),
            active_tab: ActiveTab::Assessment,
            selected_method: MethodKind::Rula,
            selected_side: BodySide::Right,
            assessor_name: "Penilai 1".to_string(),
            wizard_step: 0,
            rula_input: default_rula_input(),
            reba_input: default_reba_input(),
            owas_mode: OwasMode::ManualCodes,
            owas_input: OwasInput {
                back: 2,
                arms: 1,
                legs: 2,
                load: 1,
            },
            owas_angles_input: OwasFromAnglesInput {
                trunk_flexion_deg: Deg(25.0),
                trunk_twist_or_side_deg: Deg(0.0),
                arms_at_or_above_shoulder_count: 0,
                stance: OwasStance::StandingBothLegs,
                knee_flexion_deg: Deg(10.0),
                load_kg: 8.0,
                thresholds: OwasAngleThresholds::default(),
            },
            niosh_input: NioshInput {
                load_kg: 10.0,
                horizontal_cm: 40.0,
                vertical_cm: 50.0,
                distance_cm: 50.0,
                asymmetry_deg: 30.0,
                frequency_per_min: 1.0,
                duration: NioshDuration::UpTo1Hour,
                coupling: NioshCoupling::Fair,
            },
            photo_editor: PhotoEditorState::default(),
            compare_before_id: None,
            compare_after_id: None,
        };
        app.refresh_projects();
        app
    }

    fn set_ok(&mut self, msg: impl Into<String>) {
        self.status_msg = Some((false, msg.into()));
    }

    fn set_err(&mut self, msg: impl Into<String>) {
        self.status_msg = Some((true, msg.into()));
    }

    fn refresh_projects(&mut self) {
        let Some(db) = &self.db else {
            return;
        };
        match db.list_projects() {
            Ok(list) => {
                self.projects = list;
                if let Some(pid) = self.selected_project_id {
                    if !self.projects.iter().any(|p| p.id == pid) {
                        self.selected_project_id = self.projects.first().map(|p| p.id);
                    }
                } else {
                    self.selected_project_id = self.projects.first().map(|p| p.id);
                }
                self.refresh_tasks();
            }
            Err(e) => self.set_err(format!("Gagal memuat proyek: {e}")),
        }
    }

    fn refresh_tasks(&mut self) {
        let Some(db) = &self.db else {
            return;
        };
        let Some(pid) = self.selected_project_id else {
            self.tasks.clear();
            self.selected_task_id = None;
            self.assessments.clear();
            return;
        };
        match db.list_tasks(pid) {
            Ok(list) => {
                self.tasks = list;
                if let Some(tid) = self.selected_task_id {
                    if !self.tasks.iter().any(|t| t.id == tid) {
                        self.selected_task_id = self.tasks.first().map(|t| t.id);
                    }
                } else {
                    self.selected_task_id = self.tasks.first().map(|t| t.id);
                }
                self.refresh_assessments();
            }
            Err(e) => self.set_err(format!("Gagal memuat tugas: {e}")),
        }
    }

    fn refresh_assessments(&mut self) {
        let Some(db) = &self.db else {
            return;
        };
        let Some(tid) = self.selected_task_id else {
            self.assessments.clear();
            self.compare_before_id = None;
            self.compare_after_id = None;
            return;
        };
        match db.list_assessments_for_task(tid) {
            Ok(list) => {
                self.assessments = list;
                if self.assessments.len() >= 2 {
                    if self.compare_before_id.is_none() {
                        self.compare_before_id = self.assessments.last().map(|a| a.id);
                    }
                    if self.compare_after_id.is_none() {
                        self.compare_after_id = self.assessments.first().map(|a| a.id);
                    }
                }
            }
            Err(e) => self.set_err(format!("Gagal memuat asesmen: {e}")),
        }
    }

    fn current_meta(&self) -> ReportMeta {
        let proj = self
            .selected_project_id
            .and_then(|id| self.projects.iter().find(|p| p.id == id));
        let task = self
            .selected_task_id
            .and_then(|id| self.tasks.iter().find(|t| t.id == id));

        ReportMeta {
            project_name: proj
                .map(|p| p.name.clone())
                .unwrap_or_else(|| "Tanpa Proyek".to_string()),
            company: proj
                .map(|p| p.company.clone())
                .unwrap_or_else(|| "-".to_string()),
            task_name: task
                .map(|t| t.name.clone())
                .unwrap_or_else(|| "Asesmen Langsung".to_string()),
            workstation: task
                .map(|t| t.workstation.clone())
                .unwrap_or_else(|| "-".to_string()),
            notes: task.map(|t| t.notes.clone()).unwrap_or_default(),
            side: self.selected_side.as_str().to_string(),
            assessor: self.assessor_name.clone(),
            assessed_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
            method_version: self.selected_method.version().to_string(),
        }
    }

    fn evaluate_current(&self) -> Result<(AssessmentReportData, String, String), String> {
        let meta = self.current_meta();
        match self.selected_method {
            MethodKind::Rula => {
                let out = Rula::evaluate(&self.rula_input).map_err(|e| format!("{e}"))?;
                let inp_json =
                    serde_json::to_string(&self.rula_input).map_err(|e| format!("{e}"))?;
                let res_json = serde_json::to_string(&out).map_err(|e| format!("{e}"))?;
                Ok((build_rula_report(meta, &out), inp_json, res_json))
            }
            MethodKind::Reba => {
                let out = Reba::evaluate(&self.reba_input).map_err(|e| format!("{e}"))?;
                let inp_json =
                    serde_json::to_string(&self.reba_input).map_err(|e| format!("{e}"))?;
                let res_json = serde_json::to_string(&out).map_err(|e| format!("{e}"))?;
                Ok((build_reba_report(meta, &out), inp_json, res_json))
            }
            MethodKind::Owas => {
                let codes = match self.owas_mode {
                    OwasMode::ManualCodes => self.owas_input,
                    OwasMode::FromAngles => {
                        derive_owas_codes(&self.owas_angles_input).map_err(|e| format!("{e}"))?
                    }
                };
                let out = Owas::evaluate(&codes).map_err(|e| format!("{e}"))?;
                let inp_json = serde_json::to_string(&codes).map_err(|e| format!("{e}"))?;
                let res_json = serde_json::to_string(&out).map_err(|e| format!("{e}"))?;
                Ok((build_owas_report(meta, &out), inp_json, res_json))
            }
            MethodKind::Niosh => {
                let out = Niosh::evaluate(&self.niosh_input).map_err(|e| format!("{e}"))?;
                let inp_json =
                    serde_json::to_string(&self.niosh_input).map_err(|e| format!("{e}"))?;
                let res_json = serde_json::to_string(&out).map_err(|e| format!("{e}"))?;
                Ok((build_niosh_report(meta, &out), inp_json, res_json))
            }
        }
    }

    fn load_saved_assessment(&mut self, a: &Assessment) {
        self.assessor_name = a.assessor.clone();
        self.selected_side = BodySide::from_db(&a.side);
        let Some(kind) = MethodKind::from_db(&a.method) else {
            self.set_err(format!("Metode '{}' belum didukung di editor", a.method));
            return;
        };
        self.selected_method = kind;
        self.wizard_step = 0;
        self.active_tab = ActiveTab::Assessment;

        let res =
            match kind {
                MethodKind::Rula => serde_json::from_str::<RulaInput>(&a.inputs_json)
                    .map(|inp| self.rula_input = inp),
                MethodKind::Reba => serde_json::from_str::<RebaInput>(&a.inputs_json)
                    .map(|inp| self.reba_input = inp),
                MethodKind::Owas => serde_json::from_str::<OwasInput>(&a.inputs_json).map(|inp| {
                    self.owas_mode = OwasMode::ManualCodes;
                    self.owas_input = inp;
                }),
                MethodKind::Niosh => serde_json::from_str::<NioshInput>(&a.inputs_json)
                    .map(|inp| self.niosh_input = inp),
            };
        match res {
            Ok(()) => self.set_ok(format!("Asesmen #{} ({}) dimuat ke form", a.id, a.method)),
            Err(e) => self.set_err(format!("Gagal membaca JSON asesmen #{}: {e}", a.id)),
        }
    }

    fn report_from_saved(&self, a: &Assessment) -> Result<AssessmentReportData, String> {
        let mut meta = self.current_meta();
        meta.side = a.side.clone();
        meta.assessor = a.assessor.clone();
        meta.assessed_at = a.assessed_at.clone();
        meta.method_version = a.method_version.clone();

        match MethodKind::from_db(&a.method) {
            Some(MethodKind::Rula) => {
                let out: RulaOutput =
                    serde_json::from_str(&a.result_json).map_err(|e| format!("{e}"))?;
                Ok(build_rula_report(meta, &out))
            }
            Some(MethodKind::Reba) => {
                let out: RebaOutput =
                    serde_json::from_str(&a.result_json).map_err(|e| format!("{e}"))?;
                Ok(build_reba_report(meta, &out))
            }
            Some(MethodKind::Owas) => {
                let out: OwasOutput =
                    serde_json::from_str(&a.result_json).map_err(|e| format!("{e}"))?;
                Ok(build_owas_report(meta, &out))
            }
            Some(MethodKind::Niosh) => {
                let out: NioshOutput =
                    serde_json::from_str(&a.result_json).map_err(|e| format!("{e}"))?;
                Ok(build_niosh_report(meta, &out))
            }
            None => Err(format!("Metode tidak dikenal: {}", a.method)),
        }
    }

    fn render_photo_editor(&mut self, ui: &mut egui::Ui) {
        if let PhotoEditorAction::ApplyAngles {
            target,
            angles,
            side_is_left,
        } = self.photo_editor.ui(ui)
        {
            self.selected_side = if side_is_left {
                BodySide::Left
            } else {
                BodySide::Right
            };
            self.wizard_step = 0;

            match target {
                ApplyTarget::Rula => {
                    self.rula_input.trunk_deg = angles.trunk_deg;
                    self.rula_input.neck_deg = angles.neck_deg;
                    self.rula_input.upper_arm_deg = angles.upper_arm_deg;
                    self.rula_input.lower_arm_deg = angles.elbow_deg;
                    self.rula_input.wrist_deg = angles.wrist_deg;
                    self.selected_method = MethodKind::Rula;
                    self.active_tab = ActiveTab::Assessment;
                    self.set_ok(
                        "Sudut dari Editor Foto diterapkan ke RULA (verifikasi atau koreksi manual sebelum disimpan).",
                    );
                }
                ApplyTarget::Reba => {
                    self.reba_input.trunk_deg = angles.trunk_deg;
                    self.reba_input.neck_deg = angles.neck_deg;
                    self.reba_input.upper_arm_deg = angles.upper_arm_deg;
                    self.reba_input.lower_arm_deg = angles.elbow_deg;
                    self.reba_input.wrist_deg = angles.wrist_deg;
                    self.reba_input.knee_flexion_deg = angles.knee_deg;
                    self.selected_method = MethodKind::Reba;
                    self.active_tab = ActiveTab::Assessment;
                    self.set_ok(
                        "Sudut dari Editor Foto diterapkan ke REBA (verifikasi atau koreksi manual sebelum disimpan).",
                    );
                }
                ApplyTarget::Owas => {
                    self.owas_mode = OwasMode::FromAngles;
                    self.owas_angles_input.trunk_flexion_deg = angles.trunk_deg;
                    self.owas_angles_input.knee_flexion_deg = angles.knee_deg;
                    self.owas_angles_input.arms_at_or_above_shoulder_count =
                        u8::from(angles.upper_arm_deg.value() >= 90.0);
                    self.selected_method = MethodKind::Owas;
                    self.active_tab = ActiveTab::Assessment;
                    self.set_ok(
                        "Sudut dari Editor Foto diterapkan ke OWAS mode sudut (verifikasi atau koreksi manual sebelum disimpan).",
                    );
                }
            }
        }
    }

    fn render_sidebar(&mut self, ui: &mut egui::Ui) {
        let s = tr(self.lang);
        egui::ScrollArea::vertical()
            .id_salt("sidebar_scroll")
            .show(ui, |ui| {
                ui.heading(s.projects);
                ui.add_space(4.0);

                // Daftar proyek
                let mut delete_pid = None;
                let mut select_pid = None;
                for proj in &self.projects {
                    ui.horizontal(|ui| {
                        let selected = self.selected_project_id == Some(proj.id);
                        if ui
                            .selectable_label(selected, format!("{} ({})", proj.name, proj.company))
                            .clicked()
                        {
                            select_pid = Some(proj.id);
                        }
                        if ui.small_button("X").clicked() {
                            delete_pid = Some(proj.id);
                        }
                    });
                }
                if let Some(pid) = select_pid {
                    self.selected_project_id = Some(pid);
                    self.refresh_tasks();
                }
                if let Some(pid) = delete_pid {
                    if let Some(db) = &self.db {
                        match db.delete_project(pid) {
                            Ok(()) => {
                                self.set_ok("Proyek dihapus");
                                self.refresh_projects();
                            }
                            Err(e) => self.set_err(format!("Gagal hapus proyek: {e}")),
                        }
                    }
                }

                ui.collapsing(s.new_project, |ui| {
                    ui.label(s.project_name);
                    ui.text_edit_singleline(&mut self.new_project_name);
                    ui.label(s.company);
                    ui.text_edit_singleline(&mut self.new_project_company);
                    if ui.button(s.add_project).clicked() {
                        if let Some(db) = &self.db {
                            match db.create_project(&NewProject {
                                name: self.new_project_name.clone(),
                                company: self.new_project_company.clone(),
                            }) {
                                Ok(p) => {
                                    self.selected_project_id = Some(p.id);
                                    self.new_project_name.clear();
                                    self.new_project_company.clear();
                                    self.set_ok(format!("Proyek '{}' dibuat", p.name));
                                    self.refresh_projects();
                                }
                                Err(e) => self.set_err(format!("{e}")),
                            }
                        }
                    }
                });

                ui.separator();
                ui.heading(s.tasks);
                if let Some(pid) = self.selected_project_id {
                    let mut select_tid = None;
                    let mut delete_tid = None;
                    for task in &self.tasks {
                        ui.horizontal(|ui| {
                            let selected = self.selected_task_id == Some(task.id);
                            let label = if task.workstation.is_empty() {
                                task.name.clone()
                            } else {
                                format!("{} [{}]", task.name, task.workstation)
                            };
                            if ui.selectable_label(selected, label).clicked() {
                                select_tid = Some(task.id);
                            }
                            if ui.small_button("X").clicked() {
                                delete_tid = Some(task.id);
                            }
                        });
                    }
                    if let Some(tid) = select_tid {
                        self.selected_task_id = Some(tid);
                        self.refresh_assessments();
                    }
                    if let Some(tid) = delete_tid {
                        if let Some(db) = &self.db {
                            match db.delete_task(tid) {
                                Ok(()) => {
                                    self.set_ok("Tugas dihapus");
                                    self.refresh_tasks();
                                }
                                Err(e) => self.set_err(format!("Gagal hapus tugas: {e}")),
                            }
                        }
                    }

                    ui.collapsing(s.new_task, |ui| {
                        ui.label(s.task_name);
                        ui.text_edit_singleline(&mut self.new_task_name);
                        ui.label(s.workstation);
                        ui.text_edit_singleline(&mut self.new_task_workstation);
                        ui.label(s.notes);
                        ui.text_edit_multiline(&mut self.new_task_notes);
                        if ui.button(s.add_task).clicked() {
                            if let Some(db) = &self.db {
                                match db.create_task(&NewTask {
                                    project_id: pid,
                                    name: self.new_task_name.clone(),
                                    workstation: self.new_task_workstation.clone(),
                                    notes: self.new_task_notes.clone(),
                                }) {
                                    Ok(t) => {
                                        self.selected_task_id = Some(t.id);
                                        self.new_task_name.clear();
                                        self.new_task_workstation.clear();
                                        self.new_task_notes.clear();
                                        self.set_ok(format!("Tugas '{}' ditambahkan", t.name));
                                        self.refresh_tasks();
                                    }
                                    Err(e) => self.set_err(format!("{e}")),
                                }
                            }
                        }
                    });
                } else {
                    ui.label(RichText::new("Pilih proyek terlebih dahulu.").weak());
                }

                ui.separator();
                ui.heading(s.saved_assessments);
                let mut load_item = None;
                let mut delete_aid = None;
                for a in &self.assessments {
                    ui.horizontal(|ui| {
                        let summary =
                            format!("#{} {} ({}) {}", a.id, a.method, a.side, a.assessed_at);
                        if ui.selectable_label(false, summary).clicked() {
                            load_item = Some(a.clone());
                        }
                        if ui.small_button("X").clicked() {
                            delete_aid = Some(a.id);
                        }
                    });
                }
                if let Some(a) = load_item {
                    self.load_saved_assessment(&a);
                }
                if let Some(aid) = delete_aid {
                    if let Some(db) = &self.db {
                        match db.delete_assessment(aid) {
                            Ok(()) => {
                                self.set_ok(format!("Asesmen #{aid} dihapus"));
                                self.refresh_assessments();
                            }
                            Err(e) => self.set_err(format!("Gagal hapus asesmen: {e}")),
                        }
                    }
                }
            });
    }

    fn render_assessment_form(&mut self, ui: &mut egui::Ui) {
        let s = tr(self.lang);

        // Baris metadata asesmen
        ui.horizontal_wrapped(|ui| {
            ui.label(s.method);
            for (kind, label) in [
                (MethodKind::Rula, "RULA"),
                (MethodKind::Reba, "REBA"),
                (MethodKind::Owas, "OWAS"),
                (MethodKind::Niosh, "NIOSH"),
            ] {
                if ui
                    .selectable_label(self.selected_method == kind, label)
                    .clicked()
                {
                    self.selected_method = kind;
                    self.wizard_step = 0;
                }
            }
            ui.separator();
            ui.label(s.side);
            ui.selectable_value(&mut self.selected_side, BodySide::Right, s.side_right);
            ui.selectable_value(&mut self.selected_side, BodySide::Left, s.side_left);
            ui.selectable_value(
                &mut self.selected_side,
                BodySide::Bilateral,
                s.side_bilateral,
            );
            ui.separator();
            ui.label(s.assessor);
            ui.add(egui::TextEdit::singleline(&mut self.assessor_name).desired_width(140.0));
        });

        ui.separator();

        // Hitung live sebelum menggambar kolom kiri & kanan
        let live_eval = self.evaluate_current();

        ui.columns(2, |cols| {
            // Kolom kiri: Wizard input per segmen
            egui::ScrollArea::vertical().id_salt("wizard_scroll").show(
                &mut cols[0],
                |ui| match self.selected_method {
                    MethodKind::Rula => self.render_rula_wizard(ui),
                    MethodKind::Reba => self.render_reba_wizard(ui),
                    MethodKind::Owas => self.render_owas_wizard(ui),
                    MethodKind::Niosh => self.render_niosh_wizard(ui),
                },
            );

            // Kolom kanan: Diagram sudut + Skor Live + Panel "Mengapa Skor Ini" + Aksi
            egui::ScrollArea::vertical()
                .id_salt("result_scroll")
                .show(&mut cols[1], |ui| {
                    ui.heading(s.live_diagram);
                    match self.selected_method {
                        MethodKind::Rula => draw_posture_diagram(
                            ui,
                            PostureAngles {
                                trunk_deg: self.rula_input.trunk_deg.value(),
                                neck_deg: self.rula_input.neck_deg.value(),
                                upper_arm_deg: self.rula_input.upper_arm_deg.value(),
                                elbow_deg: self.rula_input.lower_arm_deg.value(),
                                wrist_deg: self.rula_input.wrist_deg.value(),
                                knee_deg: 0.0,
                            },
                        ),
                        MethodKind::Reba => draw_posture_diagram(
                            ui,
                            PostureAngles {
                                trunk_deg: self.reba_input.trunk_deg.value(),
                                neck_deg: self.reba_input.neck_deg.value(),
                                upper_arm_deg: self.reba_input.upper_arm_deg.value(),
                                elbow_deg: self.reba_input.lower_arm_deg.value(),
                                wrist_deg: self.reba_input.wrist_deg.value(),
                                knee_deg: self.reba_input.knee_flexion_deg.value(),
                            },
                        ),
                        MethodKind::Owas => {
                            let trunk = match self.owas_mode {
                                OwasMode::FromAngles => {
                                    self.owas_angles_input.trunk_flexion_deg.value()
                                }
                                OwasMode::ManualCodes => {
                                    if matches!(self.owas_input.back, 2 | 4) {
                                        35.0
                                    } else {
                                        0.0
                                    }
                                }
                            };
                            let knee = match self.owas_mode {
                                OwasMode::FromAngles => {
                                    self.owas_angles_input.knee_flexion_deg.value()
                                }
                                OwasMode::ManualCodes => {
                                    if matches!(self.owas_input.legs, 4..=6) {
                                        45.0
                                    } else {
                                        0.0
                                    }
                                }
                            };
                            draw_posture_diagram(
                                ui,
                                PostureAngles {
                                    trunk_deg: trunk,
                                    neck_deg: 0.0,
                                    upper_arm_deg: if self.owas_input.arms >= 2 {
                                        100.0
                                    } else {
                                        10.0
                                    },
                                    elbow_deg: 40.0,
                                    wrist_deg: 0.0,
                                    knee_deg: knee,
                                },
                            );
                        }
                        MethodKind::Niosh => draw_niosh_diagram(
                            ui,
                            self.niosh_input.horizontal_cm,
                            self.niosh_input.vertical_cm,
                            self.niosh_input.distance_cm,
                            self.niosh_input.asymmetry_deg,
                        ),
                    }

                    ui.add_space(8.0);
                    match &live_eval {
                        Ok((report, inp_json, res_json)) => {
                            render_risk_card(ui, report);
                            ui.add_space(8.0);

                            // Tombol Simpan & Ekspor
                            ui.horizontal_wrapped(|ui| {
                                let can_save = self.db.is_some() && self.selected_task_id.is_some();
                                if ui
                                    .add_enabled(can_save, egui::Button::new(s.save_to_db))
                                    .clicked()
                                {
                                    if let (Some(db), Some(tid)) = (&self.db, self.selected_task_id)
                                    {
                                        match db.save_assessment(&NewAssessment {
                                            task_id: tid,
                                            method: self.selected_method,
                                            side: self.selected_side,
                                            assessor: self.assessor_name.clone(),
                                            inputs_json: inp_json.clone(),
                                            result_json: res_json.clone(),
                                        }) {
                                            Ok(saved) => {
                                                self.set_ok(format!(
                                                    "Asesmen #{} ({}) tersimpan ke SQLite",
                                                    saved.id, saved.method
                                                ));
                                                self.refresh_assessments();
                                            }
                                            Err(e) => self.set_err(format!("Gagal simpan: {e}")),
                                        }
                                    }
                                }

                                if ui.button(s.export_pdf).clicked() {
                                    if let Some(path) = rfd::FileDialog::new()
                                        .add_filter("PDF", &["pdf"])
                                        .set_file_name(format!(
                                            "ergokita_{}.pdf",
                                            report.method.to_lowercase()
                                        ))
                                        .save_file()
                                    {
                                        match export_pdf(report, &path) {
                                            Ok(()) => self.set_ok(format!(
                                                "PDF tersimpan: {}",
                                                path.display()
                                            )),
                                            Err(e) => {
                                                self.set_err(format!("Gagal ekspor PDF: {e}"))
                                            }
                                        }
                                    }
                                }

                                if ui.button(s.export_csv).clicked() {
                                    if let Some(path) = rfd::FileDialog::new()
                                        .add_filter("CSV", &["csv"])
                                        .set_file_name(format!(
                                            "ergokita_{}.csv",
                                            report.method.to_lowercase()
                                        ))
                                        .save_file()
                                    {
                                        match export_csv(std::slice::from_ref(report), &path) {
                                            Ok(()) => self.set_ok(format!(
                                                "CSV tersimpan: {}",
                                                path.display()
                                            )),
                                            Err(e) => {
                                                self.set_err(format!("Gagal ekspor CSV: {e}"))
                                            }
                                        }
                                    }
                                }

                                if ui.button(s.export_json).clicked() {
                                    if let Some(path) = rfd::FileDialog::new()
                                        .add_filter("JSON", &["json"])
                                        .set_file_name(format!(
                                            "ergokita_{}.json",
                                            report.method.to_lowercase()
                                        ))
                                        .save_file()
                                    {
                                        match export_json(report, &path) {
                                            Ok(()) => self.set_ok(format!(
                                                "JSON tersimpan: {}",
                                                path.display()
                                            )),
                                            Err(e) => {
                                                self.set_err(format!("Gagal ekspor JSON: {e}"))
                                            }
                                        }
                                    }
                                }
                            });

                            if self.selected_task_id.is_none() {
                                ui.label(RichText::new(s.select_task_hint).small().weak());
                            }

                            ui.add_space(10.0);
                            render_why_panel(ui, s.why_this_score, report);
                        }
                        Err(err) => {
                            ui.colored_label(
                                Color32::from_rgb(239, 68, 68),
                                format!("Validasi input gagal: {err}"),
                            );
                        }
                    }
                });
        });
    }

    fn render_wizard_nav(&mut self, ui: &mut egui::Ui, steps: &[&str]) {
        let s = tr(self.lang);
        ui.horizontal_wrapped(|ui| {
            for (i, label) in steps.iter().enumerate() {
                if ui.selectable_label(self.wizard_step == i, *label).clicked() {
                    self.wizard_step = i;
                }
            }
        });
        ui.separator();
        ui.horizontal(|ui| {
            if ui
                .add_enabled(self.wizard_step > 0, egui::Button::new(s.prev_step))
                .clicked()
            {
                self.wizard_step -= 1;
            }
            if ui
                .add_enabled(
                    self.wizard_step + 1 < steps.len(),
                    egui::Button::new(s.next_step),
                )
                .clicked()
            {
                self.wizard_step += 1;
            }
        });
        ui.add_space(6.0);
    }

    fn render_rula_wizard(&mut self, ui: &mut egui::Ui) {
        self.render_wizard_nav(
            ui,
            &[
                "1. Lengan & Pergelangan (Grup A)",
                "2. Leher, Tubuh & Kaki (Grup B)",
                "3. Otot, Beban & Toleransi",
            ],
        );

        match self.wizard_step {
            0 => {
                ui.strong("Lengan Atas");
                deg_slider(
                    ui,
                    "Sudut lengan atas",
                    &mut self.rula_input.upper_arm_deg,
                    -60.0..=150.0,
                );
                ui.checkbox(&mut self.rula_input.shoulder_raised, "Bahu terangkat (+1)");
                ui.checkbox(
                    &mut self.rula_input.upper_arm_abducted,
                    "Lengan atas abduksi (+1)",
                );
                ui.checkbox(&mut self.rula_input.arm_supported, "Lengan ditopang (-1)");

                ui.separator();
                ui.strong("Lengan Bawah (Siku)");
                deg_slider(
                    ui,
                    "Sudut siku",
                    &mut self.rula_input.lower_arm_deg,
                    0.0..=150.0,
                );
                ui.checkbox(
                    &mut self.rula_input.lower_arm_across_midline_or_out,
                    "Menyilang garis tengah atau keluar samping (+1)",
                );

                ui.separator();
                ui.strong("Pergelangan Tangan");
                deg_slider(
                    ui,
                    "Sudut pergelangan",
                    &mut self.rula_input.wrist_deg,
                    -45.0..=45.0,
                );
                ui.checkbox(
                    &mut self.rula_input.wrist_radial_ulnar_deviation,
                    "Deviasi radial/ulnar (+1)",
                );
                ui.horizontal(|ui| {
                    ui.label("Putaran pergelangan:");
                    ui.selectable_value(
                        &mut self.rula_input.wrist_twist,
                        RulaWristTwist::MidRange,
                        "Rentang tengah (1)",
                    );
                    ui.selectable_value(
                        &mut self.rula_input.wrist_twist,
                        RulaWristTwist::EndRange,
                        "Ujung rentang (2)",
                    );
                });
            }
            1 => {
                ui.strong("Leher");
                deg_slider(
                    ui,
                    "Sudut leher",
                    &mut self.rula_input.neck_deg,
                    -30.0..=60.0,
                );
                ui.checkbox(
                    &mut self.rula_input.neck_twisted,
                    "Leher memutar / twist (+1)",
                );
                ui.checkbox(
                    &mut self.rula_input.neck_side_bent,
                    "Leher miring / side bend (+1)",
                );

                ui.separator();
                ui.strong("Batang Tubuh");
                deg_slider(
                    ui,
                    "Sudut batang tubuh",
                    &mut self.rula_input.trunk_deg,
                    -30.0..=90.0,
                );
                ui.checkbox(
                    &mut self.rula_input.trunk_well_supported_sitting,
                    "Duduk tertopang dengan baik (skor dasar 1)",
                );
                ui.checkbox(
                    &mut self.rula_input.trunk_twisted,
                    "Batang tubuh twist (+1)",
                );
                ui.checkbox(
                    &mut self.rula_input.trunk_side_bent,
                    "Batang tubuh side bend (+1)",
                );

                ui.separator();
                ui.strong("Kaki");
                ui.selectable_value(
                    &mut self.rula_input.legs,
                    RulaLegs::SupportedBalanced,
                    "Tertopang dan seimbang (1)",
                );
                ui.selectable_value(
                    &mut self.rula_input.legs,
                    RulaLegs::Unsupported,
                    "Tidak tertopang / tidak seimbang (2)",
                );
            }
            _ => {
                ui.strong("Otot & Beban — Grup A (Lengan/Pergelangan)");
                rula_muscle_ui(ui, "rula_ma", &mut self.rula_input.muscle_arm_wrist);
                rula_load_combo(ui, "rula_la", &mut self.rula_input.load_arm_wrist);

                ui.separator();
                ui.strong("Otot & Beban — Grup B (Leher/Tubuh/Kaki)");
                rula_muscle_ui(ui, "rula_mb", &mut self.rula_input.muscle_neck_trunk_leg);
                rula_load_combo(ui, "rula_lb", &mut self.rula_input.load_neck_trunk_leg);

                ui.separator();
                ui.strong("Toleransi Netral (Konvensi Aplikasi)");
                ui.add(
                    egui::Slider::new(&mut self.rula_input.tolerance.trunk_deg, 0.0..=15.0)
                        .text("Toleransi tegak tubuh (°)"),
                );
                ui.add(
                    egui::Slider::new(&mut self.rula_input.tolerance.wrist_deg, 0.0..=10.0)
                        .text("Toleransi netral pergelangan (°)"),
                );
            }
        }
    }

    fn render_reba_wizard(&mut self, ui: &mut egui::Ui) {
        self.render_wizard_nav(
            ui,
            &[
                "1. Leher, Tubuh & Kaki (Grup A)",
                "2. Lengan & Pergelangan (Grup B)",
                "3. Beban, Coupling & Aktivitas",
            ],
        );

        match self.wizard_step {
            0 => {
                ui.strong("Leher (maks 3)");
                deg_slider(
                    ui,
                    "Sudut leher",
                    &mut self.reba_input.neck_deg,
                    -30.0..=60.0,
                );
                ui.checkbox(&mut self.reba_input.neck_twisted, "Leher twist");
                ui.checkbox(
                    &mut self.reba_input.neck_side_bent,
                    "Leher side bend (+1 sekali saja)",
                );

                ui.separator();
                ui.strong("Batang Tubuh (maks 5)");
                deg_slider(
                    ui,
                    "Sudut batang tubuh",
                    &mut self.reba_input.trunk_deg,
                    -45.0..=90.0,
                );
                ui.checkbox(&mut self.reba_input.trunk_twisted, "Batang tubuh twist");
                ui.checkbox(
                    &mut self.reba_input.trunk_side_bent,
                    "Batang tubuh side bend (+1 sekali saja)",
                );

                ui.separator();
                ui.strong("Kaki & Lutut (maks 4)");
                ui.selectable_value(
                    &mut self.reba_input.legs_base,
                    RebaLegsBase::BilateralWalkingOrSitting,
                    "Dua kaki, berjalan, atau duduk (1)",
                );
                ui.selectable_value(
                    &mut self.reba_input.legs_base,
                    RebaLegsBase::UnilateralOrUnstable,
                    "Satu kaki atau tidak stabil (2)",
                );
                ui.checkbox(
                    &mut self.reba_input.is_sitting,
                    "Posisi duduk (penyesuaian lutut 0)",
                );
                deg_slider(
                    ui,
                    "Fleksi lutut",
                    &mut self.reba_input.knee_flexion_deg,
                    0.0..=120.0,
                );
            }
            1 => {
                ui.strong("Lengan Atas (maks 6)");
                deg_slider(
                    ui,
                    "Sudut lengan atas",
                    &mut self.reba_input.upper_arm_deg,
                    -60.0..=150.0,
                );
                ui.checkbox(
                    &mut self.reba_input.upper_arm_abducted_or_rotated,
                    "Abduksi atau rotasi (+1)",
                );
                ui.checkbox(&mut self.reba_input.shoulder_raised, "Bahu terangkat (+1)");
                ui.checkbox(&mut self.reba_input.arm_supported, "Lengan ditopang (-1)");

                ui.separator();
                ui.strong("Lengan Bawah (Siku)");
                deg_slider(
                    ui,
                    "Sudut siku",
                    &mut self.reba_input.lower_arm_deg,
                    0.0..=150.0,
                );

                ui.separator();
                ui.strong("Pergelangan Tangan (maks 3)");
                deg_slider(
                    ui,
                    "Sudut pergelangan",
                    &mut self.reba_input.wrist_deg,
                    -45.0..=45.0,
                );
                ui.checkbox(
                    &mut self.reba_input.wrist_deviated_or_twisted,
                    "Deviasi atau twist (+1)",
                );
            }
            _ => {
                ui.strong("Beban");
                ui.selectable_value(&mut self.reba_input.load, RebaLoad::Under5Kg, "< 5 kg (0)");
                ui.selectable_value(
                    &mut self.reba_input.load,
                    RebaLoad::From5To10Kg,
                    "5–10 kg (+1)",
                );
                ui.selectable_value(
                    &mut self.reba_input.load,
                    RebaLoad::Over10Kg,
                    "> 10 kg (+2)",
                );
                ui.checkbox(
                    &mut self.reba_input.shock_or_rapid_force,
                    "Kejut atau gaya mendadak (+1)",
                );

                ui.separator();
                ui.strong("Coupling (Pegangan)");
                ui.selectable_value(
                    &mut self.reba_input.coupling,
                    RebaCoupling::Good,
                    "Baik (0)",
                );
                ui.selectable_value(
                    &mut self.reba_input.coupling,
                    RebaCoupling::Fair,
                    "Cukup (+1)",
                );
                ui.selectable_value(
                    &mut self.reba_input.coupling,
                    RebaCoupling::Poor,
                    "Buruk (+2)",
                );
                ui.selectable_value(
                    &mut self.reba_input.coupling,
                    RebaCoupling::Unacceptable,
                    "Tidak dapat diterima (+3)",
                );

                ui.separator();
                ui.strong("Aktivitas");
                ui.checkbox(
                    &mut self.reba_input.activity.static_over_1min,
                    "Statis > 1 menit (+1)",
                );
                ui.checkbox(
                    &mut self.reba_input.activity.repeated_small_range_over_4_per_min,
                    "Gerakan kecil berulang > 4 kali/menit (+1)",
                );
                ui.checkbox(
                    &mut self
                        .reba_input
                        .activity
                        .rapid_large_posture_change_or_unstable_base,
                    "Perubahan postur besar & cepat / pijakan tidak stabil (+1)",
                );
            }
        }
    }

    fn render_owas_wizard(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Mode Input OWAS:");
            ui.selectable_value(&mut self.owas_mode, OwasMode::ManualCodes, "Kode 4 Digit");
            ui.selectable_value(
                &mut self.owas_mode,
                OwasMode::FromAngles,
                "Turunkan dari Sudut",
            );
        });
        ui.separator();

        match self.owas_mode {
            OwasMode::ManualCodes => {
                ui.strong("1. Punggung");
                for (code, txt) in [
                    (1, "1 - Lurus"),
                    (2, "2 - Membungkuk"),
                    (3, "3 - Memutar / miring"),
                    (4, "4 - Membungkuk dan memutar"),
                ] {
                    ui.selectable_value(&mut self.owas_input.back, code, txt);
                }

                ui.separator();
                ui.strong("2. Lengan");
                for (code, txt) in [
                    (1, "1 - Keduanya di bawah bahu"),
                    (2, "2 - Satu setinggi/di atas bahu"),
                    (3, "3 - Keduanya setinggi/di atas bahu"),
                ] {
                    ui.selectable_value(&mut self.owas_input.arms, code, txt);
                }

                ui.separator();
                ui.strong("3. Kaki");
                for (code, txt) in [
                    (1, "1 - Duduk"),
                    (2, "2 - Berdiri dua kaki lurus"),
                    (3, "3 - Bertumpu satu kaki lurus"),
                    (4, "4 - Dua lutut ditekuk"),
                    (5, "5 - Satu lutut ditekuk"),
                    (6, "6 - Berlutut"),
                    (7, "7 - Berjalan"),
                ] {
                    ui.selectable_value(&mut self.owas_input.legs, code, txt);
                }

                ui.separator();
                ui.strong("4. Beban");
                for (code, txt) in [
                    (1, "1 - <= 10 kg"),
                    (2, "2 - > 10–20 kg"),
                    (3, "3 - > 20 kg"),
                ] {
                    ui.selectable_value(&mut self.owas_input.load, code, txt);
                }
            }
            OwasMode::FromAngles => {
                deg_slider(
                    ui,
                    "Fleksi batang tubuh",
                    &mut self.owas_angles_input.trunk_flexion_deg,
                    -30.0..=90.0,
                );
                deg_slider(
                    ui,
                    "Twist / miring batang tubuh",
                    &mut self.owas_angles_input.trunk_twist_or_side_deg,
                    -60.0..=60.0,
                );
                ui.horizontal(|ui| {
                    ui.label("Jumlah lengan >= bahu:");
                    for n in 0..=2u8 {
                        ui.selectable_value(
                            &mut self.owas_angles_input.arms_at_or_above_shoulder_count,
                            n,
                            n.to_string(),
                        );
                    }
                });
                egui::ComboBox::from_id_salt("owas_stance")
                    .selected_text(format!("{:?}", self.owas_angles_input.stance))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut self.owas_angles_input.stance,
                            OwasStance::Sitting,
                            "Duduk",
                        );
                        ui.selectable_value(
                            &mut self.owas_angles_input.stance,
                            OwasStance::StandingBothLegs,
                            "Berdiri dua kaki",
                        );
                        ui.selectable_value(
                            &mut self.owas_angles_input.stance,
                            OwasStance::StandingOneLeg,
                            "Bertumpu satu kaki",
                        );
                        ui.selectable_value(
                            &mut self.owas_angles_input.stance,
                            OwasStance::Kneeling,
                            "Berlutut",
                        );
                        ui.selectable_value(
                            &mut self.owas_angles_input.stance,
                            OwasStance::Walking,
                            "Berjalan",
                        );
                    });
                deg_slider(
                    ui,
                    "Fleksi lutut",
                    &mut self.owas_angles_input.knee_flexion_deg,
                    0.0..=120.0,
                );
                ui.add(
                    egui::Slider::new(&mut self.owas_angles_input.load_kg, 0.0..=50.0)
                        .text("Beban (kg)"),
                );
            }
        }
    }

    fn render_niosh_wizard(&mut self, ui: &mut egui::Ui) {
        self.render_wizard_nav(
            ui,
            &[
                "1. Beban & Geometri Angkat",
                "2. Frekuensi, Durasi & Pegangan",
            ],
        );

        match self.wizard_step {
            0 => {
                ui.add(
                    egui::Slider::new(&mut self.niosh_input.load_kg, 0.0..=60.0)
                        .text("Berat beban (kg)"),
                );
                ui.add(
                    egui::Slider::new(&mut self.niosh_input.horizontal_cm, 15.0..=75.0)
                        .text("Jarak horizontal H (cm)"),
                );
                ui.add(
                    egui::Slider::new(&mut self.niosh_input.vertical_cm, 0.0..=190.0)
                        .text("Tinggi vertikal V (cm)"),
                );
                ui.add(
                    egui::Slider::new(&mut self.niosh_input.distance_cm, 10.0..=190.0)
                        .text("Jarak perpindahan D (cm)"),
                );
                ui.add(
                    egui::Slider::new(&mut self.niosh_input.asymmetry_deg, 0.0..=150.0)
                        .text("Sudut asimetri A (°)"),
                );
            }
            _ => {
                ui.add(
                    egui::Slider::new(&mut self.niosh_input.frequency_per_min, 0.1..=16.0)
                        .text("Frekuensi angkatan (/menit)"),
                );
                ui.separator();
                ui.strong("Durasi Kerja");
                ui.selectable_value(
                    &mut self.niosh_input.duration,
                    NioshDuration::UpTo1Hour,
                    "<= 1 jam",
                );
                ui.selectable_value(
                    &mut self.niosh_input.duration,
                    NioshDuration::From1To2Hours,
                    "1–2 jam",
                );
                ui.selectable_value(
                    &mut self.niosh_input.duration,
                    NioshDuration::From2To8Hours,
                    "2–8 jam",
                );

                ui.separator();
                ui.strong("Coupling (Kualitas Pegangan)");
                ui.selectable_value(
                    &mut self.niosh_input.coupling,
                    NioshCoupling::Good,
                    "Baik (1,00)",
                );
                ui.selectable_value(
                    &mut self.niosh_input.coupling,
                    NioshCoupling::Fair,
                    "Cukup (0,95 jika V<75, selain itu 1,00)",
                );
                ui.selectable_value(
                    &mut self.niosh_input.coupling,
                    NioshCoupling::Poor,
                    "Buruk (0,90)",
                );
            }
        }
    }

    fn render_comparison_view(&mut self, ui: &mut egui::Ui) {
        let s = tr(self.lang);
        ui.heading(s.compare_title);
        ui.add_space(6.0);

        if self.assessments.len() < 2 {
            ui.label(s.need_two_assessments);
            return;
        }

        ui.horizontal_wrapped(|ui| {
            ui.label(s.before_label);
            egui::ComboBox::from_id_salt("cmp_before")
                .selected_text(
                    self.compare_before_id
                        .map(|id| format!("Asesmen #{id}"))
                        .unwrap_or_else(|| "Pilih...".to_string()),
                )
                .show_ui(ui, |ui| {
                    for a in &self.assessments {
                        ui.selectable_value(
                            &mut self.compare_before_id,
                            Some(a.id),
                            format!("#{} {} ({}) - {}", a.id, a.method, a.side, a.assessed_at),
                        );
                    }
                });

            ui.separator();
            ui.label(s.after_label);
            egui::ComboBox::from_id_salt("cmp_after")
                .selected_text(
                    self.compare_after_id
                        .map(|id| format!("Asesmen #{id}"))
                        .unwrap_or_else(|| "Pilih...".to_string()),
                )
                .show_ui(ui, |ui| {
                    for a in &self.assessments {
                        ui.selectable_value(
                            &mut self.compare_after_id,
                            Some(a.id),
                            format!("#{} {} ({}) - {}", a.id, a.method, a.side, a.assessed_at),
                        );
                    }
                });
        });

        ui.separator();

        let before = self
            .compare_before_id
            .and_then(|id| self.assessments.iter().find(|a| a.id == id))
            .cloned();
        let after = self
            .compare_after_id
            .and_then(|id| self.assessments.iter().find(|a| a.id == id))
            .cloned();

        let (Some(b_rec), Some(a_rec)) = (before, after) else {
            return;
        };

        let (Ok(b_rep), Ok(mut a_rep)) = (
            self.report_from_saved(&b_rec),
            self.report_from_saved(&a_rec),
        ) else {
            ui.colored_label(
                Color32::from_rgb(239, 68, 68),
                "Gagal memuat rincian JSON salah satu asesmen.",
            );
            return;
        };

        let delta_note = if b_rep.method != a_rep.method {
            format!(
                "Perhatian: metode berbeda ({} vs {}). Gunakan metode yang sama untuk perbandingan langsung.",
                b_rep.method, a_rep.method
            )
        } else {
            format!(
                "Metode {}: skor berubah dari '{}' ({}) menjadi '{}' ({}).",
                a_rep.method,
                b_rep.final_score_text,
                b_rep.risk_level_text,
                a_rep.final_score_text,
                a_rep.risk_level_text
            )
        };

        ui.label(RichText::new(&delta_note).strong());
        if ui.button("Ekspor PDF Perbandingan").clicked() {
            a_rep.comparison = Some(ComparisonSummary {
                before_label: format!("#{} ({})", b_rec.id, b_rec.assessed_at),
                before_score: b_rep.final_score_text.clone(),
                before_risk: b_rep.risk_level_text.clone(),
                after_label: format!("#{} ({})", a_rec.id, a_rec.assessed_at),
                after_score: a_rep.final_score_text.clone(),
                after_risk: a_rep.risk_level_text.clone(),
                delta_note: delta_note.clone(),
            });
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("PDF", &["pdf"])
                .set_file_name("ergokita_perbandingan.pdf")
                .save_file()
            {
                match export_pdf(&a_rep, &path) {
                    Ok(()) => {
                        self.set_ok(format!("PDF perbandingan tersimpan: {}", path.display()))
                    }
                    Err(e) => self.set_err(format!("Gagal ekspor PDF perbandingan: {e}")),
                }
            }
        }

        ui.add_space(8.0);
        ui.columns(2, |cols| {
            cols[0].heading(format!("Sebelum (#{} — {})", b_rec.id, b_rec.assessed_at));
            render_risk_card(&mut cols[0], &b_rep);
            render_why_panel(&mut cols[0], "Rincian Sebelum", &b_rep);

            cols[1].heading(format!("Sesudah (#{} — {})", a_rec.id, a_rec.assessed_at));
            render_risk_card(&mut cols[1], &a_rep);
            render_why_panel(&mut cols[1], "Rincian Sesudah", &a_rep);
        });
    }
}

impl eframe::App for ErgoApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let s = tr(self.lang);
        let photo_tab_label = match self.lang {
            Lang::Id => "📷 Editor Foto",
            Lang::En => "📷 Photo Editor",
        };

        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading(s.app_title);
                ui.separator();
                ui.selectable_value(
                    &mut self.active_tab,
                    ActiveTab::Assessment,
                    s.tab_assessment,
                );
                ui.selectable_value(
                    &mut self.active_tab,
                    ActiveTab::PhotoEditor,
                    photo_tab_label,
                );
                ui.selectable_value(&mut self.active_tab, ActiveTab::Compare, s.tab_compare);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.selectable_value(&mut self.lang, Lang::En, "EN");
                    ui.selectable_value(&mut self.lang, Lang::Id, "ID");
                });
            });
            if let Some((is_err, msg)) = &self.status_msg {
                let color = if *is_err {
                    Color32::from_rgb(239, 68, 68)
                } else {
                    Color32::from_rgb(34, 197, 94)
                };
                ui.colored_label(color, msg);
            }
        });

        egui::TopBottomPanel::bottom("disclaimer_bar").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(Color32::from_rgb(234, 179, 8), s.disclaimer);
            });
        });

        egui::SidePanel::left("nav_panel")
            .resizable(true)
            .default_width(275.0)
            .show(ctx, |ui| {
                self.render_sidebar(ui);
            });

        egui::CentralPanel::default().show(ctx, |ui| match self.active_tab {
            ActiveTab::Assessment => self.render_assessment_form(ui),
            ActiveTab::PhotoEditor => self.render_photo_editor(ui),
            ActiveTab::Compare => self.render_comparison_view(ui),
        });
    }
}

fn risk_bg_and_fg(color: RiskColor) -> (Color32, Color32) {
    match color {
        RiskColor::Green => (Color32::from_rgb(22, 101, 52), Color32::WHITE),
        RiskColor::Yellow => (Color32::from_rgb(202, 138, 4), Color32::BLACK),
        RiskColor::Orange => (Color32::from_rgb(194, 65, 12), Color32::WHITE),
        RiskColor::Red => (Color32::from_rgb(185, 28, 28), Color32::WHITE),
    }
}

fn render_risk_card(ui: &mut egui::Ui, report: &AssessmentReportData) {
    let (bg, fg) = risk_bg_and_fg(report.risk_color);
    egui::Frame::none()
        .fill(bg)
        .rounding(6.0)
        .inner_margin(10.0)
        .show(ui, |ui| {
            ui.label(
                RichText::new(format!(
                    "{} — Skor: {}",
                    report.method, report.final_score_text
                ))
                .strong()
                .size(16.0)
                .color(fg),
            );
            ui.label(
                RichText::new(format!("Tingkat Risiko: {}", report.risk_level_text))
                    .strong()
                    .color(fg),
            );
            ui.label(RichText::new(&report.recommendation).color(fg));
        });
}

fn render_why_panel(ui: &mut egui::Ui, title: &str, report: &AssessmentReportData) {
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.heading(title);
        ui.add_space(4.0);
        egui::Grid::new(format!("why_grid_{}_{}", title, report.method))
            .num_columns(5)
            .striped(true)
            .show(ui, |ui| {
                ui.strong("Segmen");
                ui.strong("Sudut / Input");
                ui.strong("Dasar");
                ui.strong("Penyesuaian");
                ui.strong("Skor");
                ui.end_row();

                for row in &report.breakdown {
                    ui.label(&row.segment);
                    ui.label(&row.raw_and_rounded);
                    ui.label(&row.base_score);
                    ui.label(&row.adjustments);
                    ui.strong(&row.final_value);
                    ui.end_row();
                }
            });
        ui.separator();
        ui.strong("Lookup Tabel & Rumus:");
        for line in &report.table_lookups {
            ui.label(format!("• {line}"));
        }
    });
}

fn deg_slider(ui: &mut egui::Ui, label: &str, deg: &mut Deg, range: std::ops::RangeInclusive<f64>) {
    let mut v = deg.value();
    if ui
        .add(egui::Slider::new(&mut v, range).text(label).suffix("°"))
        .changed()
    {
        if let Ok(new_deg) = Deg::new(v) {
            *deg = new_deg;
        }
    }
}

fn rula_muscle_ui(ui: &mut egui::Ui, id_prefix: &str, m: &mut RulaMuscleUse) {
    ui.add(egui::Slider::new(&mut m.static_duration_min, 0.0..=15.0).text("Durasi statis (menit)"));
    ui.horizontal(|ui| {
        ui.label("Ambang statis:");
        ui.selectable_value(&mut m.static_threshold_min, 1.0, "1 menit");
        ui.selectable_value(&mut m.static_threshold_min, 10.0, "10 menit");
    });
    ui.horizontal(|ui| {
        ui.label("Repetisi/menit:");
        ui.add(
            egui::DragValue::new(&mut m.repetitions_per_min)
                .speed(0.5)
                .range(0.0..=60.0),
        );
        ui.label(format!("=> Skor otot: +{}", m.score()));
    });
    let _ = id_prefix;
}

fn rula_load_combo(ui: &mut egui::Ui, id: &str, load: &mut RulaLoad) {
    let label = match *load {
        RulaLoad::IntermittentUnder2Kg => "< 2 kg intermiten (0)",
        RulaLoad::Intermittent2To10Kg => "2–10 kg intermiten (+1)",
        RulaLoad::StaticOrRepeated2To10KgOrIntermittentOver10Kg => {
            "2–10 kg statis/berulang atau >10 kg intermiten (+2)"
        }
        RulaLoad::StaticOrRepeatedOver10KgOrShock => "> 10 kg statis/berulang atau kejut (+3)",
    };
    egui::ComboBox::from_id_salt(id)
        .selected_text(label)
        .show_ui(ui, |ui| {
            ui.selectable_value(
                load,
                RulaLoad::IntermittentUnder2Kg,
                "< 2 kg intermiten (0)",
            );
            ui.selectable_value(
                load,
                RulaLoad::Intermittent2To10Kg,
                "2–10 kg intermiten (+1)",
            );
            ui.selectable_value(
                load,
                RulaLoad::StaticOrRepeated2To10KgOrIntermittentOver10Kg,
                "2–10 kg statis/berulang atau >10 kg intermiten (+2)",
            );
            ui.selectable_value(
                load,
                RulaLoad::StaticOrRepeatedOver10KgOrShock,
                "> 10 kg statis/berulang atau kejut (+3)",
            );
        });
}

fn default_rula_input() -> RulaInput {
    RulaInput {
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
    }
}

fn default_reba_input() -> RebaInput {
    RebaInput {
        neck_deg: Deg(25.0),
        neck_twisted: false,
        neck_side_bent: false,
        trunk_deg: Deg(65.0),
        trunk_twisted: true,
        trunk_side_bent: false,
        legs_base: RebaLegsBase::BilateralWalkingOrSitting,
        is_sitting: false,
        knee_flexion_deg: Deg(45.0),
        load: RebaLoad::Over10Kg,
        shock_or_rapid_force: false,
        upper_arm_deg: Deg(60.0),
        upper_arm_abducted_or_rotated: false,
        shoulder_raised: false,
        arm_supported: false,
        lower_arm_deg: Deg(45.0),
        wrist_deg: Deg(20.0),
        wrist_deviated_or_twisted: false,
        coupling: RebaCoupling::Fair,
        activity: RebaActivity {
            static_over_1min: true,
            repeated_small_range_over_4_per_min: false,
            rapid_large_posture_change_or_unstable_base: false,
        },
        tolerance: NeutralTolerance::default(),
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([960.0, 640.0]),
        ..Default::default()
    };
    eframe::run_native(
        "ErgoKita",
        options,
        Box::new(|_cc| Ok(Box::new(ErgoApp::new()))),
    )
}
