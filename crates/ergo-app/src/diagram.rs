use egui::{Align2, Color32, FontId, Pos2, Shape, Stroke, Ui};

#[derive(Debug, Clone, Copy)]
pub struct PostureAngles {
    pub trunk_deg: f64,
    pub neck_deg: f64,
    pub upper_arm_deg: f64,
    pub elbow_deg: f64,
    pub wrist_deg: f64,
    pub knee_deg: f64,
}

/// Gambar diagram postur tampak samping (menghadap kanan) beserta busur sudut batang tubuh & lengan atas.
pub fn draw_posture_diagram(ui: &mut Ui, angles: PostureAngles) {
    let desired_size = egui::vec2(ui.available_width().clamp(240.0, 420.0), 235.0);
    let (response, painter) = ui.allocate_painter(desired_size, egui::Sense::hover());
    let rect = response.rect;

    painter.rect_filled(rect, 6.0, Color32::from_rgb(24, 28, 36));
    painter.rect_stroke(
        rect,
        6.0,
        Stroke::new(1.0_f32, Color32::from_rgb(70, 80, 96)),
    );

    let hip = Pos2::new(
        rect.left() + rect.width() * 0.42,
        rect.top() + rect.height() * 0.62,
    );

    // Panjang segmen piksel proporsional
    let l_trunk = 66.0_f32;
    let l_neck = 26.0_f32;
    let l_upper = 46.0_f32;
    let l_lower = 42.0_f32;
    let l_hand = 18.0_f32;
    let l_thigh = 42.0_f32;
    let l_shank = 42.0_f32;

    // Garis referensi vertikal melalui pinggul
    let vert_top = Pos2::new(hip.x, hip.y - 95.0);
    let vert_bot = Pos2::new(hip.x, hip.y + 85.0);
    painter.line_segment(
        [vert_top, vert_bot],
        Stroke::new(1.0_f32, Color32::from_rgb(90, 100, 115)),
    );

    // Batang tubuh: 0° = vertikal ke atas (0, -1), positif = fleksi ke depan (+x)
    let t_rad = (angles.trunk_deg as f32).to_radians();
    let trunk_dir = egui::vec2(t_rad.sin(), -t_rad.cos());
    let shoulder = hip + trunk_dir * l_trunk;

    // Leher: relatif terhadap batang tubuh
    let n_abs = ((angles.trunk_deg + angles.neck_deg) as f32).to_radians();
    let neck_dir = egui::vec2(n_abs.sin(), -n_abs.cos());
    let head = shoulder + neck_dir * l_neck;

    // Lengan atas: relatif terhadap batang tubuh ke bawah (-trunk_dir), positif ke depan
    let ua_rad = (angles.upper_arm_deg as f32).to_radians();
    let down_trunk = -trunk_dir;
    let fwd_trunk = egui::vec2(-trunk_dir.y, trunk_dir.x);
    let ua_dir = down_trunk * ua_rad.cos() + fwd_trunk * ua_rad.sin();
    let elbow = shoulder + ua_dir * l_upper;

    // Siku: fleksi ke depan relatif terhadap vektor bahu->siku
    let el_rad = (angles.elbow_deg as f32).to_radians();
    let fwd_ua = egui::vec2(ua_dir.y, -ua_dir.x);
    let la_dir = ua_dir * el_rad.cos() + fwd_ua * el_rad.sin();
    let wrist = elbow + la_dir * l_lower;

    // Pergelangan tangan
    let wr_rad = (angles.wrist_deg as f32).to_radians();
    let fwd_la = egui::vec2(-la_dir.y, la_dir.x);
    let hand_dir = la_dir * wr_rad.cos() + fwd_la * wr_rad.sin();
    let hand_tip = wrist + hand_dir * l_hand;

    // Kaki & lutut
    let k_rad = (angles.knee_deg as f32).to_radians();
    let thigh_angle = (k_rad * 0.5).min(1.2);
    let knee = hip + egui::vec2(thigh_angle.sin(), thigh_angle.cos()) * l_thigh;
    let shank_angle = thigh_angle - k_rad;
    let ankle = knee + egui::vec2(shank_angle.sin(), shank_angle.cos()) * l_shank;

    // Busur sudut batang tubuh
    if angles.trunk_deg.abs() >= 1.0 {
        let steps = 16;
        let radius = 26.0_f32;
        let mut pts = Vec::with_capacity(steps + 1);
        for i in 0..=steps {
            let a = t_rad * (i as f32 / steps as f32);
            pts.push(hip + egui::vec2(a.sin(), -a.cos()) * radius);
        }
        painter.add(Shape::line(
            pts,
            Stroke::new(2.0_f32, Color32::from_rgb(250, 204, 21)),
        ));
    }

    // Gambar tulang segmen
    let col_leg = Color32::from_rgb(148, 163, 184);
    let col_trunk = Color32::from_rgb(56, 189, 248);
    let col_neck = Color32::from_rgb(167, 139, 250);
    let col_arm = Color32::from_rgb(52, 211, 153);
    let col_wrist = Color32::from_rgb(251, 146, 60);

    painter.line_segment([hip, knee], Stroke::new(4.0_f32, col_leg));
    painter.line_segment([knee, ankle], Stroke::new(4.0_f32, col_leg));
    painter.line_segment([hip, shoulder], Stroke::new(5.0_f32, col_trunk));
    painter.line_segment([shoulder, head], Stroke::new(4.0_f32, col_neck));
    painter.line_segment([shoulder, elbow], Stroke::new(4.0_f32, col_arm));
    painter.line_segment([elbow, wrist], Stroke::new(3.5_f32, col_arm));
    painter.line_segment([wrist, hand_tip], Stroke::new(3.0_f32, col_wrist));

    // Kepala & sendi
    painter.circle_stroke(head, 9.0, Stroke::new(2.0_f32, col_neck));
    for joint in [hip, shoulder, elbow, wrist, knee, ankle] {
        painter.circle_filled(joint, 3.5, Color32::WHITE);
    }

    // Label angka sudut ringkas di sudut kanan atas
    let info = format!(
        "Tubuh: {:.1}°\nLeher: {:.1}°\nLengan atas: {:.1}°\nSiku: {:.1}°\nPergelangan: {:.1}°\nLutut: {:.1}°",
        angles.trunk_deg,
        angles.neck_deg,
        angles.upper_arm_deg,
        angles.elbow_deg,
        angles.wrist_deg,
        angles.knee_deg
    );
    painter.text(
        Pos2::new(rect.right() - 8.0, rect.top() + 8.0),
        Align2::RIGHT_TOP,
        info,
        FontId::monospace(11.0),
        Color32::from_rgb(226, 232, 240),
    );
}

/// Diagram geometri angkat NIOSH (jarak horizontal H dan tinggi vertikal V).
pub fn draw_niosh_diagram(ui: &mut Ui, h_cm: f64, v_cm: f64, d_cm: f64, a_deg: f64) {
    let desired_size = egui::vec2(ui.available_width().clamp(240.0, 420.0), 210.0);
    let (response, painter) = ui.allocate_painter(desired_size, egui::Sense::hover());
    let rect = response.rect;

    painter.rect_filled(rect, 6.0, Color32::from_rgb(24, 28, 36));
    painter.rect_stroke(
        rect,
        6.0,
        Stroke::new(1.0_f32, Color32::from_rgb(70, 80, 96)),
    );

    let floor_y = rect.bottom() - 24.0;
    let body_x = rect.left() + 62.0;

    // Lantai
    painter.line_segment(
        [
            Pos2::new(rect.left() + 14.0, floor_y),
            Pos2::new(rect.right() - 14.0, floor_y),
        ],
        Stroke::new(2.0_f32, Color32::from_rgb(100, 116, 139)),
    );

    // Siluet tubuh pekerja
    painter.line_segment(
        [
            Pos2::new(body_x, floor_y),
            Pos2::new(body_x, floor_y - 125.0),
        ],
        Stroke::new(4.0_f32, Color32::from_rgb(56, 189, 248)),
    );
    painter.circle_stroke(
        Pos2::new(body_x, floor_y - 137.0),
        10.0,
        Stroke::new(2.0_f32, Color32::from_rgb(56, 189, 248)),
    );

    // Posisi beban berdasarkan H (25..75 cm) dan V (0..175 cm)
    let h_px = ((h_cm.clamp(0.0, 80.0) as f32) / 80.0) * 145.0;
    let v_px = ((v_cm.clamp(0.0, 180.0) as f32) / 180.0) * 145.0;
    let box_center = Pos2::new(body_x + 18.0 + h_px, floor_y - v_px.max(12.0));
    let box_rect = egui::Rect::from_center_size(box_center, egui::vec2(26.0, 22.0));
    painter.rect_filled(box_rect, 3.0, Color32::from_rgb(245, 158, 11));

    // Garis H
    painter.line_segment(
        [Pos2::new(body_x, box_center.y), box_center],
        Stroke::new(2.0_f32, Color32::from_rgb(52, 211, 153)),
    );
    // Garis V
    painter.line_segment(
        [Pos2::new(box_center.x, floor_y), box_center],
        Stroke::new(2.0_f32, Color32::from_rgb(167, 139, 250)),
    );

    let info = format!("H = {h_cm:.1} cm\nV = {v_cm:.1} cm\nD = {d_cm:.1} cm\nA = {a_deg:.1}°");
    painter.text(
        Pos2::new(rect.right() - 8.0, rect.top() + 8.0),
        Align2::RIGHT_TOP,
        info,
        FontId::monospace(11.5),
        Color32::from_rgb(226, 232, 240),
    );
}
