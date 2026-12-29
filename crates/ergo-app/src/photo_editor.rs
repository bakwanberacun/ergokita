use std::path::PathBuf;

use egui::{
    Align2, Color32, ColorImage, FontId, Pos2, Rect, Sense, Shape, Stroke, TextureHandle, Ui, Vec2,
};
use ergo_vision::{
    apply_face_blur, export_annotated_image, EditorSnapshot, Facing, LandmarkId, MeasuredAngles,
    PhotoSession, Point2D,
};
use image::RgbaImage;

/// Target metode ketika sudut dari foto dikirim ke form asesmen manual.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplyTarget {
    Rula,
    Reba,
    Owas,
}

/// Aksi yang dikembalikan oleh UI editor foto ke state utama aplikasi.
#[derive(Debug, Clone)]
pub enum PhotoEditorAction {
    None,
    ApplyAngles {
        target: ApplyTarget,
        angles: MeasuredAngles,
        side_is_left: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DragTarget {
    Landmark(LandmarkId),
    FaceBlurCenter,
    PanCanvas,
}

pub struct PhotoEditorState {
    pub image_path: Option<PathBuf>,
    base_image: Option<RgbaImage>,
    texture: Option<TextureHandle>,
    texture_dirty: bool,
    pub session: Option<PhotoSession>,
    pub side_is_left: bool,
    zoom: f32,
    pan: Vec2,
    drag_target: Option<DragTarget>,
    pre_drag_snapshot: Option<EditorSnapshot>,
    pub status_msg: String,
    pub last_error: Option<String>,
}

impl Default for PhotoEditorState {
    fn default() -> Self {
        Self {
            image_path: None,
            base_image: None,
            texture: None,
            texture_dirty: false,
            session: None,
            side_is_left: false,
            zoom: 1.0_f32,
            pan: Vec2::ZERO,
            drag_target: None,
            pre_drag_snapshot: None,
            status_msg: "Impor foto JPG/PNG tampak samping untuk mulai mengukur sudut postur."
                .to_string(),
            last_error: None,
        }
    }
}

impl PhotoEditorState {
    fn open_image_dialog(&mut self) {
        let picked = rfd::FileDialog::new()
            .add_filter(
                "Gambar (JPG/PNG)",
                &["jpg", "jpeg", "png", "JPG", "JPEG", "PNG"],
            )
            .pick_file();
        if let Some(path) = picked {
            self.load_image_from_path(path);
        }
    }

    pub fn load_image_from_path(&mut self, path: PathBuf) {
        match image::open(&path) {
            Ok(dyn_img) => {
                let rgba = dyn_img.to_rgba8();
                let session = PhotoSession::new(rgba.width(), rgba.height());
                self.image_path = Some(path.clone());
                self.base_image = Some(rgba);
                self.session = Some(session);
                self.texture = None;
                self.texture_dirty = true;
                self.zoom = 1.0_f32;
                self.pan = Vec2::ZERO;
                self.drag_target = None;
                self.pre_drag_snapshot = None;
                self.last_error = None;
                self.status_msg = format!(
                    "Foto dimuat: {}. Seret titik landmark agar tepat pada sendi subjek.",
                    path.display()
                );
            }
            Err(err) => {
                self.last_error = Some(format!("Gagal membuka gambar: {err}"));
            }
        }
    }

    fn refresh_texture_if_needed(&mut self, ctx: &egui::Context) {
        if !self.texture_dirty {
            return;
        }
        let (Some(base), Some(session)) = (&self.base_image, &self.session) else {
            return;
        };
        let mut display_img = base.clone();
        apply_face_blur(&mut display_img, &session.current.face_blur);

        let size = [display_img.width() as usize, display_img.height() as usize];
        let color_image = ColorImage::from_rgba_unmultiplied(size, display_img.as_raw());
        self.texture = Some(ctx.load_texture(
            "ergokita_photo_editor",
            color_image,
            egui::TextureOptions::LINEAR,
        ));
        self.texture_dirty = false;
    }

    fn export_annotated_dialog(&mut self) {
        let (Some(base), Some(session)) = (&self.base_image, &self.session) else {
            return;
        };
        let saved = rfd::FileDialog::new()
            .set_file_name("postur_beranotasi.png")
            .add_filter("PNG", &["png"])
            .add_filter("JPEG", &["jpg", "jpeg"])
            .save_file();
        if let Some(path) = saved {
            match export_annotated_image(
                base,
                &session.current.landmarks,
                session.current.facing,
                &session.current.face_blur,
                session.min_confidence,
                &path,
            ) {
                Ok(()) => {
                    self.last_error = None;
                    self.status_msg = format!("Foto beranotasi disimpan ke {}", path.display());
                }
                Err(err) => {
                    self.last_error = Some(format!("Gagal mengekspor foto: {err}"));
                }
            }
        }
    }

    pub fn ui(&mut self, ui: &mut Ui) -> PhotoEditorAction {
        let mut action = PhotoEditorAction::None;

        // Peringatan wajib keterbatasan 2D (selalu tampil jelas di atas editor)
        egui::Frame::none()
            .fill(Color32::from_rgb(66, 48, 18))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(217, 119, 6)))
            .rounding(6.0_f32)
            .inner_margin(8.0_f32)
            .show(ui, |ui| {
                ui.colored_label(
                    Color32::from_rgb(254, 243, 199),
                    "⚠ Peringatan Pengukuran 2D: Sudut 2D hanya valid jika kamera tegak lurus bidang gerak (tampak samping sejajar subjek). Lakukan penilaian sisi kiri dan kanan secara terpisah.",
                );
            });

        ui.add_space(6.0_f32);

        // Shortcut Undo/Redo (Ctrl+Z / Ctrl+Y / Ctrl+Shift+Z)
        let (want_undo, want_redo) = ui.input(|i| {
            let undo = i.modifiers.ctrl && !i.modifiers.shift && i.key_pressed(egui::Key::Z);
            let redo = (i.modifiers.ctrl && i.key_pressed(egui::Key::Y))
                || (i.modifiers.ctrl && i.modifiers.shift && i.key_pressed(egui::Key::Z));
            (undo, redo)
        });
        if let Some(session) = self.session.as_mut() {
            if want_undo && session.undo() {
                self.texture_dirty = true;
            }
            if want_redo && session.redo() {
                self.texture_dirty = true;
            }
        }

        // Toolbar atas
        ui.horizontal_wrapped(|ui| {
            if ui.button("📂 Impor Foto (JPG/PNG)").clicked() {
                self.open_image_dialog();
            }

            let has_session = self.session.is_some();
            if ui
                .add_enabled(has_session, egui::Button::new("💾 Ekspor Foto Beranotasi"))
                .clicked()
            {
                self.export_annotated_dialog();
            }

            ui.separator();

            if let Some(session) = self.session.as_mut() {
                if ui
                    .add_enabled(session.can_undo(), egui::Button::new("↩ Undo"))
                    .clicked()
                    && session.undo()
                {
                    self.texture_dirty = true;
                }
                if ui
                    .add_enabled(session.can_redo(), egui::Button::new("↪ Redo"))
                    .clicked()
                    && session.redo()
                {
                    self.texture_dirty = true;
                }

                ui.separator();

                if ui.button("🔍+").on_hover_text("Perbesar").clicked() {
                    self.zoom = (self.zoom * 1.2_f32).clamp(0.25_f32, 8.0_f32);
                }
                if ui.button("🔍-").on_hover_text("Perkecil").clicked() {
                    self.zoom = (self.zoom / 1.2_f32).clamp(0.25_f32, 8.0_f32);
                }
                if ui.button("Reset Tampilan").clicked() {
                    self.zoom = 1.0_f32;
                    self.pan = Vec2::ZERO;
                }
                ui.label(format!("Zoom: {:.0}%", self.zoom * 100.0_f32));
            }
        });

        if let Some(err) = &self.last_error {
            ui.colored_label(Color32::from_rgb(248, 113, 113), err);
        } else {
            ui.label(egui::RichText::new(&self.status_msg).weak());
        }

        ui.separator();

        self.refresh_texture_if_needed(ui.ctx());

        if self.session.is_none() {
            ui.centered_and_justified(|ui| {
                ui.label(
                    "Belum ada foto dimuat. Klik 'Impor Foto (JPG/PNG)' di atas untuk mulai menempatkan landmark.",
                );
            });
            return action;
        }

        // Layout dua kolom: Kanvas foto (kiri) + Panel kontrol & hasil sudut (kanan)
        ui.columns(2, |cols| {
            // Kolom 0: Kanvas interaktif
            self.draw_canvas(&mut cols[0]);

            // Kolom 1: Kontrol & hasil sudut
            action = self.draw_inspector(&mut cols[1]);
        });

        action
    }

    fn draw_canvas(&mut self, ui: &mut Ui) {
        let avail = ui.available_size();
        let canvas_size = egui::vec2(avail.x.max(320.0_f32), avail.y.max(420.0_f32));
        let (response, painter) = ui.allocate_painter(canvas_size, Sense::click_and_drag());
        let rect = response.rect;

        painter.rect_filled(rect, 6.0_f32, Color32::from_rgb(17, 24, 39));
        painter.rect_stroke(
            rect,
            6.0_f32,
            Stroke::new(1.0_f32, Color32::from_rgb(71, 85, 105)),
        );

        let (Some(tex), Some(session)) = (&self.texture, &mut self.session) else {
            return;
        };

        // Zoom dengan roda mouse saat kursor berada di atas kanvas
        if response.hovered() {
            let scroll_y = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll_y.abs() > 0.1_f32 {
                let factor = (1.0_f32 + scroll_y * 0.0025_f32).clamp(0.8_f32, 1.25_f32);
                self.zoom = (self.zoom * factor).clamp(0.25_f32, 8.0_f32);
            }
        }

        let img_w = session.image_width as f32;
        let img_h = session.image_height as f32;
        let fit_scale = (rect.width() / img_w).min(rect.height() / img_h) * 0.94_f32;
        let scale = (fit_scale * self.zoom).max(0.01_f32);
        let draw_size = egui::vec2(img_w * scale, img_h * scale);
        let img_origin = rect.center() + self.pan - draw_size * 0.5_f32;
        let img_rect = Rect::from_min_size(img_origin, draw_size);

        let img_to_screen = |p: Point2D| -> Pos2 {
            Pos2::new(
                img_origin.x + p.x as f32 * scale,
                img_origin.y + p.y as f32 * scale,
            )
        };
        let screen_to_img = |s: Pos2| -> Point2D {
            Point2D::new(
                f64::from((s.x - img_origin.x) / scale),
                f64::from((s.y - img_origin.y) / scale),
            )
        };

        // Tangani interaksi seret landmark / blur wajah / geser kanvas
        if response.drag_started_by(egui::PointerButton::Secondary)
            || response.drag_started_by(egui::PointerButton::Middle)
        {
            self.drag_target = Some(DragTarget::PanCanvas);
        } else if response.drag_started_by(egui::PointerButton::Primary) {
            if let Some(pointer) = response.interact_pointer_pos() {
                let mut picked: Option<(DragTarget, f32)> = None;
                let hit_radius = 14.0_f32;

                for (id, lm) in session.current.landmarks.all_entries() {
                    let dist = img_to_screen(lm.pos).distance(pointer);
                    if dist <= hit_radius && picked.is_none_or(|(_, best)| dist < best) {
                        picked = Some((DragTarget::Landmark(id), dist));
                    }
                }

                if picked.is_none() && session.current.face_blur.enabled {
                    let blur_pos = img_to_screen(session.current.face_blur.center);
                    if blur_pos.distance(pointer) <= hit_radius + 4.0_f32 {
                        picked = Some((DragTarget::FaceBlurCenter, 0.0_f32));
                    }
                }

                match picked {
                    Some((target, _)) => {
                        self.pre_drag_snapshot = Some(session.snapshot());
                        self.drag_target = Some(target);
                    }
                    None => {
                        self.drag_target = Some(DragTarget::PanCanvas);
                    }
                }
            }
        }

        if let Some(target) = self.drag_target {
            match target {
                DragTarget::PanCanvas => {
                    if response.dragged() {
                        self.pan += response.drag_delta();
                    }
                }
                DragTarget::Landmark(id) => {
                    if response.dragged_by(egui::PointerButton::Primary) {
                        if let Some(pointer) = response.interact_pointer_pos() {
                            session.set_landmark_pos_live(id, screen_to_img(pointer));
                        }
                    }
                }
                DragTarget::FaceBlurCenter => {
                    if response.dragged_by(egui::PointerButton::Primary) {
                        if let Some(pointer) = response.interact_pointer_pos() {
                            let pt = screen_to_img(pointer);
                            session.current.face_blur.center = Point2D::new(
                                pt.x.clamp(0.0, session.image_width),
                                pt.y.clamp(0.0, session.image_height),
                            );
                            self.texture_dirty = true;
                        }
                    }
                }
            }
        }

        if response.drag_stopped() {
            if let Some(before) = self.pre_drag_snapshot.take() {
                session.push_undo_snapshot(before);
            }
            self.drag_target = None;
        }

        // Gambar foto di dalam clipping area kanvas
        let clipped = painter.with_clip_rect(rect);
        clipped.image(
            tex.id(),
            img_rect,
            Rect::from_min_max(Pos2::new(0.0_f32, 0.0_f32), Pos2::new(1.0_f32, 1.0_f32)),
            Color32::WHITE,
        );

        let lm = session.current.landmarks;
        let hip = img_to_screen(lm.hip.pos);
        let shoulder = img_to_screen(lm.shoulder.pos);
        let ear = img_to_screen(lm.ear.pos);
        let elbow = img_to_screen(lm.elbow.pos);
        let wrist = img_to_screen(lm.wrist.pos);
        let hand = img_to_screen(lm.hand.pos);
        let knee = img_to_screen(lm.knee.pos);
        let ankle = img_to_screen(lm.ankle.pos);

        // Garis referensi vertikal melalui pinggul
        clipped.line_segment(
            [
                Pos2::new(hip.x, hip.y - 110.0_f32 * self.zoom.clamp(0.5_f32, 2.0_f32)),
                Pos2::new(hip.x, hip.y + 70.0_f32 * self.zoom.clamp(0.5_f32, 2.0_f32)),
            ],
            Stroke::new(1.2_f32, Color32::from_rgb(148, 163, 184)),
        );

        // Busur sudut batang tubuh
        let t_vec = shoulder - hip;
        if t_vec.length() > 1.0_f32 {
            let f = session.current.facing.sign() as f32;
            let trunk_rad = (t_vec.x * f).atan2(-t_vec.y);
            if trunk_rad.abs() >= 0.02_f32 {
                let steps = 18;
                let arc_r = (32.0_f32 * self.zoom).clamp(18.0_f32, 64.0_f32);
                let mut pts = Vec::with_capacity(steps + 1);
                for i in 0..=steps {
                    let a = trunk_rad * (i as f32 / steps as f32);
                    pts.push(hip + egui::vec2(f * a.sin(), -a.cos()) * arc_r);
                }
                clipped.add(Shape::line(
                    pts,
                    Stroke::new(2.2_f32, Color32::from_rgb(250, 204, 21)),
                ));
            }
        }

        // Garis segmen tubuh
        let col_leg = Color32::from_rgb(148, 163, 184);
        let col_trunk = Color32::from_rgb(56, 189, 248);
        let col_neck = Color32::from_rgb(167, 139, 250);
        let col_arm = Color32::from_rgb(52, 211, 153);
        let col_wrist = Color32::from_rgb(251, 146, 60);

        clipped.line_segment([hip, knee], Stroke::new(3.0_f32, col_leg));
        clipped.line_segment([knee, ankle], Stroke::new(3.0_f32, col_leg));
        clipped.line_segment([hip, shoulder], Stroke::new(4.0_f32, col_trunk));
        clipped.line_segment([shoulder, ear], Stroke::new(3.0_f32, col_neck));
        clipped.line_segment([shoulder, elbow], Stroke::new(3.5_f32, col_arm));
        clipped.line_segment([elbow, wrist], Stroke::new(3.0_f32, col_arm));
        clipped.line_segment([wrist, hand], Stroke::new(2.5_f32, col_wrist));

        // Indikator lingkaran blur wajah (jika aktif)
        if session.current.face_blur.enabled {
            let bc = img_to_screen(session.current.face_blur.center);
            let br = session.current.face_blur.radius_px as f32 * scale;
            clipped.circle_stroke(
                bc,
                br,
                Stroke::new(1.5_f32, Color32::from_rgb(244, 114, 182)),
            );
            clipped.circle_filled(bc, 4.5_f32, Color32::from_rgb(244, 114, 182));
        }

        // Titik landmark yang bisa diseret
        for (id, item) in lm.all_entries() {
            let pos = img_to_screen(item.pos);
            let is_low = item.needs_confirmation(session.min_confidence);
            let ring_color = if is_low {
                Color32::from_rgb(245, 158, 11)
            } else {
                Color32::from_rgb(15, 23, 42)
            };
            clipped.circle_filled(pos, 6.0_f32, Color32::WHITE);
            clipped.circle_stroke(pos, 6.5_f32, Stroke::new(2.2_f32, ring_color));
            clipped.text(
                pos + egui::vec2(8.0_f32, -8.0_f32),
                Align2::LEFT_BOTTOM,
                id.label_id(),
                FontId::proportional(11.5_f32),
                Color32::from_rgb(248, 250, 252),
            );
        }

        // Petunjuk navigasi ringkas di pojok kiri bawah kanvas
        clipped.text(
            Pos2::new(rect.left() + 8.0_f32, rect.bottom() - 8.0_f32),
            Align2::LEFT_BOTTOM,
            "Seret titik putih: ubah landmark | Seret area kosong: geser | Scroll: zoom",
            FontId::proportional(11.0_f32),
            Color32::from_rgb(203, 213, 225),
        );
    }

    fn draw_inspector(&mut self, ui: &mut Ui) -> PhotoEditorAction {
        let mut action = PhotoEditorAction::None;
        let Some(session) = self.session.as_mut() else {
            return action;
        };

        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.heading("Pengaturan Foto & Landmark");
            ui.add_space(4.0_f32);

            // Arah hadap & sisi tubuh
            ui.horizontal(|ui| {
                ui.label("Arah hadap subjek:");
                let mut facing = session.current.facing;
                if ui
                    .radio_value(&mut facing, Facing::Right, "Kanan (+1)")
                    .clicked()
                {
                    session.set_facing(Facing::Right);
                    if session.current.face_blur.enabled {
                        self.texture_dirty = true;
                    }
                }
                if ui
                    .radio_value(&mut facing, Facing::Left, "Kiri (-1)")
                    .clicked()
                {
                    session.set_facing(Facing::Left);
                    if session.current.face_blur.enabled {
                        self.texture_dirty = true;
                    }
                }
            });

            ui.horizontal(|ui| {
                ui.label("Sisi tubuh yang dinilai:");
                ui.radio_value(&mut self.side_is_left, false, "Sisi Kanan");
                ui.radio_value(&mut self.side_is_left, true, "Sisi Kiri");
            });

            ui.horizontal_wrapped(|ui| {
                if ui.button("Kalibrasi Netral Leher = 0°").clicked() {
                    match session.calibrate_neutral_neck() {
                        Ok(off) => {
                            self.last_error = None;
                            self.status_msg =
                                format!("Offset kalibrasi netral leher disetel ke {off:.1}°.");
                        }
                        Err(e) => self.last_error = Some(e.to_string()),
                    }
                }
                if ui.button("⇄ Balik Rangka Kiri/Kanan").clicked() {
                    session.mirror_landmarks_in_place();
                    if session.current.face_blur.enabled {
                        self.texture_dirty = true;
                    }
                }
                if ui.button("Reset Titik Landmark").clicked() {
                    session.reset_landmarks();
                    if session.current.face_blur.enabled {
                        self.texture_dirty = true;
                    }
                }
            });

            ui.label(format!(
                "Offset kalibrasi leher aktif: {:.1}°",
                session.current.neck_neutral_offset_deg
            ));

            ui.separator();

            // Privasi: Blur wajah
            ui.heading("Privasi (Blur Wajah)");
            let before_blur = session.snapshot();
            let mut blur_changed = false;
            if ui
                .checkbox(
                    &mut session.current.face_blur.enabled,
                    "Aktifkan blur wajah (seret titik merah muda di foto)",
                )
                .changed()
            {
                blur_changed = true;
            }
            if session.current.face_blur.enabled {
                ui.horizontal(|ui| {
                    ui.label("Radius area wajah (px):");
                    if ui
                        .add(egui::Slider::new(
                            &mut session.current.face_blur.radius_px,
                            12.0..=220.0,
                        ))
                        .changed()
                    {
                        blur_changed = true;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Intensitas blur:");
                    if ui
                        .add(egui::Slider::new(
                            &mut session.current.face_blur.blur_kernel,
                            4..=24,
                        ))
                        .changed()
                    {
                        blur_changed = true;
                    }
                });
            }
            if blur_changed {
                session.push_undo_snapshot(before_blur);
                self.texture_dirty = true;
            }

            ui.separator();

            // Konfirmasi landmark confidence rendah (jika ada)
            let unconfirmed = session.unconfirmed_low_confidence();
            if !unconfirmed.is_empty() {
                egui::Frame::none()
                    .fill(Color32::from_rgb(76, 29, 29))
                    .rounding(4.0_f32)
                    .inner_margin(6.0_f32)
                    .show(ui, |ui| {
                        ui.colored_label(
                            Color32::from_rgb(254, 202, 202),
                            "Landmark dengan confidence rendah wajib dikonfirmasi sebelum menghitung:",
                        );
                        for id in &unconfirmed {
                            let conf = session.current.landmarks.get(*id).confidence;
                            ui.horizontal(|ui| {
                                ui.label(format!(
                                    "- {} (confidence {:.0}%)",
                                    id.label_id(),
                                    conf * 100.0
                                ));
                                if ui.button("Konfirmasi").clicked() {
                                    session.confirm_landmark(*id);
                                }
                            });
                        }
                        if ui.button("Konfirmasi Semua Landmark").clicked() {
                            session.confirm_all_landmarks();
                        }
                    });
                ui.add_space(6.0_f32);
            }

            // Hasil pengukuran sudut langsung
            ui.heading("Sudut Terukur (Derajat)");
            match session.measure() {
                Ok(angles) => {
                    egui::Grid::new("photo_angles_grid")
                        .striped(true)
                        .num_columns(3)
                        .show(ui, |ui| {
                            ui.strong("Segmen");
                            ui.strong("Sudut Mentah");
                            ui.strong("Bulat (0,1°)");
                            ui.end_row();

                            let rows = [
                                ("Batang tubuh", angles.trunk_deg.0),
                                ("Leher", angles.neck_deg.0),
                                ("Lengan atas", angles.upper_arm_deg.0),
                                ("Siku (lengan bawah)", angles.elbow_deg.0),
                                ("Pergelangan", angles.wrist_deg.0),
                                ("Lutut", angles.knee_deg.0),
                            ];
                            for (label, val) in rows {
                                ui.label(label);
                                ui.monospace(format!("{val:+.2}°"));
                                ui.monospace(format!("{:.1}°", (val * 10.0).round() / 10.0));
                                ui.end_row();
                            }
                        });

                    ui.add_space(8.0_f32);
                    ui.label(
                        egui::RichText::new(
                            "Kirim sudut ke form asesmen (semua angka tetap dapat dikoreksi manual sebelum disimpan):",
                        )
                        .weak(),
                    );
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("➡ Terapkan ke RULA").clicked() {
                            action = PhotoEditorAction::ApplyAngles {
                                target: ApplyTarget::Rula,
                                angles,
                                side_is_left: self.side_is_left,
                            };
                        }
                        if ui.button("➡ Terapkan ke REBA").clicked() {
                            action = PhotoEditorAction::ApplyAngles {
                                target: ApplyTarget::Reba,
                                angles,
                                side_is_left: self.side_is_left,
                            };
                        }
                        if ui.button("➡ Terapkan ke OWAS").clicked() {
                            action = PhotoEditorAction::ApplyAngles {
                                target: ApplyTarget::Owas,
                                angles,
                                side_is_left: self.side_is_left,
                            };
                        }
                    });
                }
                Err(err) => {
                    ui.colored_label(Color32::from_rgb(248, 113, 113), err.to_string());
                }
            }
        });

        action
    }
}
