//! Sketch-Based 3D Inflation (Teddy) & Photo-Match Camera Projection (fSpy) Studio Window.

use super::state::SketchPhotoStudioState;

use core_math::Vec2;


pub(super) fn draw_and_drag_vp_lines(
    st: &mut SketchPhotoStudioState,
    rect: egui::Rect,
    resp: &egui::Response,
    painter: &egui::Painter,
) {
    let to_pos = |uv: [f32; 2]| {
        egui::pos2(
            rect.min.x + uv[0] * rect.width(),
            rect.min.y + uv[1] * rect.height(),
        )
    };

    if resp.drag_started() {
        if let Some(mp) = resp.interact_pointer_pos() {
            let handles = [
                st.x_line_a[0],
                st.x_line_a[1],
                st.x_line_b[0],
                st.x_line_b[1],
                st.z_line_a[0],
                st.z_line_a[1],
                st.z_line_b[0],
                st.z_line_b[1],
            ];
            let mut best = None;
            let mut best_d = 18.0_f32 * 18.0_f32;
            for (idx, uv) in handles.iter().enumerate() {
                let d = to_pos(*uv).distance_sq(mp);
                if d < best_d {
                    best_d = d;
                    best = Some((idx / 2, idx % 2));
                }
            }
            st.dragging_handle = best;
        }
    }
    if resp.drag_stopped() {
        st.dragging_handle = None;
    }
    if resp.dragged() {
        if let (Some((li, ei)), Some(mp)) = (st.dragging_handle, resp.interact_pointer_pos()) {
            let u = ((mp.x - rect.min.x) / rect.width().max(1.0)).clamp(0.0, 1.0);
            let v = ((mp.y - rect.min.y) / rect.height().max(1.0)).clamp(0.0, 1.0);
            let line = match li {
                0 => &mut st.x_line_a,
                1 => &mut st.x_line_b,
                2 => &mut st.z_line_a,
                _ => &mut st.z_line_b,
            };
            line[ei] = [u, v];
        }
    }

    let lines = [
        (st.x_line_a, egui::Color32::from_rgb(245, 90, 90)),
        (st.x_line_b, egui::Color32::from_rgb(245, 90, 90)),
        (st.z_line_a, egui::Color32::from_rgb(90, 175, 255)),
        (st.z_line_b, egui::Color32::from_rgb(90, 175, 255)),
    ];
    for (pts, col) in lines {
        let p0 = to_pos(pts[0]);
        let p1 = to_pos(pts[1]);
        painter.line_segment([p0, p1], egui::Stroke::new(2.0_f32, col));
        painter.circle_filled(p0, 4.5, col);
        painter.circle_filled(p1, 4.5, col);
    }
}

pub(super) fn preset_star_contour() -> Vec<Vec2> {
    (0..10)
        .map(|i| {
            let a = (i as f32 / 10.0) * std::f32::consts::TAU + std::f32::consts::FRAC_PI_2;
            let r = if i % 2 == 0 { 1.0 } else { 0.45 };
            Vec2::new(r * a.cos(), r * a.sin())
        })
        .collect()
}

pub(super) fn preset_heart_contour() -> Vec<Vec2> {
    (0..24)
        .map(|i| {
            let t = (i as f32 / 24.0) * std::f32::consts::TAU;
            let x = 16.0 * t.sin().powi(3);
            let y = 13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos();
            Vec2::new(x / 16.0, y / 16.0)
        })
        .collect()
}
