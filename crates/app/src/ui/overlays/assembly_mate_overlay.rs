//! 3D Viewport Overlay for CAD Kinematic Mates, Mate Connector Triads & Exploded View Trails.
//!
//! Visualizes parametric multi-body assembly relationships directly over the 3D scene:
//! - RGB coordinate frame triads (Red = X tangent, Green = Y binormal, Blue = Z mating axis)
//! - Mate connector anchor halos and body attachment labels
//! - Dashed kinematic joint relationship lines with floating constraint badges
//! - 3D dashed exploded view disassembly trail lines with live displacement distances

use crate::state::AppState;
use core_math::Vec3;
use geo_kernel::{MateAlignment, MateType};

pub fn render(state: &mut AppState) {
    if !state.show_mate_connectors && !state.show_exploded_trails {
        return;
    }

    let width = state.surface_config.width as f32;
    let height = state.surface_config.height as f32;

    let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("cad_assembly_mate_overlay"),
    ));

    // 1. Assembly Telemetry HUD (when active mates or trails exist)
    if (!state.active_mates.is_empty() && state.show_mate_connectors)
        || (!state.exploded_trails.is_empty() && state.show_exploded_trails)
    {
        let hud_w = 300.0_f32;
        let hud_h = 42.0_f32;
        let hud_rect = egui::Rect::from_min_size(
            egui::pos2(72.0, height - hud_h - 28.0),
            egui::vec2(hud_w, hud_h),
        );

        painter.rect_filled(
            hud_rect,
            5.0,
            egui::Color32::from_rgba_premultiplied(17, 24, 39, 220),
        );
        painter.rect_stroke(
            hud_rect,
            5.0,
            egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(245, 158, 11)),
        );

        painter.text(
            hud_rect.min + egui::vec2(10.0, 6.0),
            egui::Align2::LEFT_TOP,
            "CAD ASSEMBLY & KINEMATICS",
            egui::FontId::proportional(11.0),
            egui::Color32::from_rgb(251, 191, 36),
        );

        painter.text(
            hud_rect.min + egui::vec2(10.0, 22.0),
            egui::Align2::LEFT_TOP,
            format!(
                "Active Mates: {} | Exploded Trails: {}",
                state.active_mates.len(),
                state.exploded_trails.len()
            ),
            egui::FontId::monospace(10.0),
            egui::Color32::from_rgb(229, 231, 235),
        );
    }

    // 2. Render Active Kinematic Mate Connector Triads & Badges
    if state.show_mate_connectors {
        let axis_len = 0.25_f32; // 250mm standard visual triad arm

        for (idx, &(parent_id, child_id, ref mate)) in state.active_mates.iter().enumerate() {
            let parent_node = state.scene.nodes.get(parent_id);
            let child_node = state.scene.nodes.get(child_id);

            let (w_parent_tf, p_name) = match parent_node {
                Some(n) => (n.world_matrix, n.name.clone()),
                None => (core_math::Mat4::IDENTITY, "Parent".into()),
            };

            let (w_child_tf, c_name) = match child_node {
                Some(n) => (n.world_matrix, n.name.clone()),
                None => (core_math::Mat4::IDENTITY, "Child".into()),
            };

            // Parent connector in world space
            let p_orig = w_parent_tf.transform_point3(mate.first_connector.origin);
            let p_norm = w_parent_tf
                .transform_vector3(mate.first_connector.normal)
                .normalize();
            let p_tan = w_parent_tf
                .transform_vector3(mate.first_connector.tangent)
                .normalize();
            let p_binorm = p_norm.cross(p_tan).normalize();

            // Child connector in world space
            let c_orig = w_child_tf.transform_point3(mate.second_connector.origin);
            let c_norm = w_child_tf
                .transform_vector3(mate.second_connector.normal)
                .normalize();
            let c_tan = w_child_tf
                .transform_vector3(mate.second_connector.tangent)
                .normalize();
            let c_binorm = c_norm.cross(c_tan).normalize();

            // Draw parent triad
            draw_connector_triad(
                &painter,
                state,
                p_orig,
                p_norm,
                p_tan,
                p_binorm,
                width,
                height,
                axis_len,
                &format!("P: {}", p_name),
            );

            // Draw child triad
            draw_connector_triad(
                &painter,
                state,
                c_orig,
                c_norm,
                c_tan,
                c_binorm,
                width,
                height,
                axis_len,
                &format!("C: {}", c_name),
            );

            // Draw dashed constraint relation line between parent and child connectors
            if let (Some(s_p), Some(s_c)) = (
                state.camera.world_to_screen(p_orig, width, height),
                state.camera.world_to_screen(c_orig, width, height),
            ) {
                let pos_p = egui::pos2(s_p.x, s_p.y);
                let pos_c = egui::pos2(s_c.x, s_c.y);

                painter.line_segment(
                    [pos_p, pos_c],
                    egui::Stroke::new(1.2_f32, egui::Color32::from_rgb(251, 191, 36)),
                );

                // Midpoint floating badge
                let s_mid = (pos_p.to_vec2() + pos_c.to_vec2()) * 0.5_f32;
                let mid_pos = egui::pos2(s_mid.x, s_mid.y);

                let mate_name = match mate.mate_type {
                    MateType::Coincident => "Coincident",
                    MateType::Concentric { .. } => "Concentric",
                    MateType::Revolute { .. } => "Revolute (Hinge)",
                    MateType::Prismatic { .. } => "Prismatic (Slider)",
                    MateType::Cylindrical { .. } => "Cylindrical",
                    _ => "Fixed Weld",
                };

                let align_str = match mate.alignment {
                    MateAlignment::AntiAligned => "Opposed",
                    MateAlignment::Aligned => "Flush",
                };

                let badge_label = format!("⚡ Mate #{}: {} [{}]", idx + 1, mate_name, align_str);

                let galley = painter.layout_no_wrap(
                    badge_label,
                    egui::FontId::proportional(10.5),
                    egui::Color32::from_rgb(254, 240, 138),
                );

                let badge_rect =
                    egui::Rect::from_center_size(mid_pos, galley.size() + egui::vec2(12.0, 6.0));

                painter.rect_filled(
                    badge_rect,
                    4.0,
                    egui::Color32::from_rgba_premultiplied(17, 24, 39, 220),
                );
                painter.rect_stroke(
                    badge_rect,
                    4.0,
                    egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(245, 158, 11)),
                );
                painter.galley(
                    badge_rect.min + egui::vec2(6.0, 3.0),
                    galley,
                    egui::Color32::WHITE,
                );
            }
        }
    }

    // 3. Render Exploded View 3D Trail Lines
    if state.show_exploded_trails {
        for trail in &state.exploded_trails {
            if let (Some(s_start), Some(s_end)) = (
                state
                    .camera
                    .world_to_screen(trail.assembled_origin, width, height),
                state
                    .camera
                    .world_to_screen(trail.exploded_origin, width, height),
            ) {
                let p0 = egui::pos2(s_start.x, s_start.y);
                let p1 = egui::pos2(s_end.x, s_end.y);

                painter.line_segment(
                    [p0, p1],
                    egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(6, 182, 212)),
                );

                // Origin anchor point
                painter.circle_filled(p0, 4.0, egui::Color32::from_rgb(59, 130, 246));

                // Exploded destination marker
                painter.circle_filled(p1, 5.0, egui::Color32::from_rgb(6, 182, 212));
                painter.circle_stroke(
                    p1,
                    6.5,
                    egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(103, 232, 249)),
                );

                // Trail length badge
                let dist_mm = trail.assembled_origin.distance(trail.exploded_origin) * 1000.0_f32;
                let mid = (p0.to_vec2() + p1.to_vec2()) * 0.5_f32;
                let mid_pos = egui::pos2(mid.x, mid.y);

                let badge_text = format!("{:.1}mm Trail", dist_mm);
                let galley = painter.layout_no_wrap(
                    badge_text,
                    egui::FontId::monospace(9.5),
                    egui::Color32::from_rgb(165, 243, 252),
                );

                let rect =
                    egui::Rect::from_center_size(mid_pos, galley.size() + egui::vec2(8.0, 4.0));

                painter.rect_filled(
                    rect,
                    3.0,
                    egui::Color32::from_rgba_premultiplied(15, 23, 42, 210),
                );
                painter.rect_stroke(
                    rect,
                    3.0,
                    egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(6, 182, 212)),
                );
                painter.galley(
                    rect.min + egui::vec2(4.0, 2.0),
                    galley,
                    egui::Color32::WHITE,
                );
            }
        }
    }
}

/// Helper to render a 3D RGB coordinate triad for a mate connector
fn draw_connector_triad(
    painter: &egui::Painter,
    state: &AppState,
    origin: Vec3,
    normal: Vec3,
    tangent: Vec3,
    binormal: Vec3,
    width: f32,
    height: f32,
    axis_len: f32,
    label: &str,
) {
    let s_orig = match state.camera.world_to_screen(origin, width, height) {
        Some(p) => egui::pos2(p.x, p.y),
        None => return,
    };

    // Draw Origin Anchor Disc
    painter.circle_filled(s_orig, 4.0, egui::Color32::from_rgb(245, 158, 11));
    painter.circle_stroke(
        s_orig,
        5.5,
        egui::Stroke::new(1.0_f32, egui::Color32::WHITE),
    );

    // X-axis (Tangent - Red)
    let p_x = origin + tangent * axis_len;
    if let Some(s_x) = state.camera.world_to_screen(p_x, width, height) {
        let p_end = egui::pos2(s_x.x, s_x.y);
        painter.line_segment(
            [s_orig, p_end],
            egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(239, 68, 68)),
        );
        painter.circle_filled(p_end, 2.5, egui::Color32::from_rgb(239, 68, 68));
    }

    // Y-axis (Binormal - Green)
    let p_y = origin + binormal * axis_len;
    if let Some(s_y) = state.camera.world_to_screen(p_y, width, height) {
        let p_end = egui::pos2(s_y.x, s_y.y);
        painter.line_segment(
            [s_orig, p_end],
            egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(34, 197, 94)),
        );
        painter.circle_filled(p_end, 2.5, egui::Color32::from_rgb(34, 197, 94));
    }

    // Z-axis (Normal/Mating - Blue)
    let p_z = origin + normal * axis_len;
    if let Some(s_z) = state.camera.world_to_screen(p_z, width, height) {
        let p_end = egui::pos2(s_z.x, s_z.y);
        painter.line_segment(
            [s_orig, p_end],
            egui::Stroke::new(2.5_f32, egui::Color32::from_rgb(59, 130, 246)),
        );
        painter.circle_filled(p_end, 3.0, egui::Color32::from_rgb(59, 130, 246));
    }

    // Connector label
    painter.text(
        s_orig + egui::vec2(8.0, 8.0),
        egui::Align2::LEFT_TOP,
        label,
        egui::FontId::proportional(10.0),
        egui::Color32::from_rgb(253, 224, 71),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use geo_kernel::{ExplodedTrailLine, KinematicMate, MateConnector, MateType};

    #[test]
    fn test_mate_connector_triad_orthogonality() {
        let conn = MateConnector::new(Vec3::new(1.0, 2.0, 3.0), Vec3::Z, Vec3::X);
        let normal = conn.normal;
        let tangent = conn.tangent;
        let binormal = conn.binormal();

        assert!((normal.dot(tangent)).abs() < 1e-5);
        assert!((normal.dot(binormal)).abs() < 1e-5);
        assert!((tangent.dot(binormal)).abs() < 1e-5);

        let mate = KinematicMate::new(
            0,
            "TestRevolute",
            0,
            conn,
            1,
            conn,
            MateType::Revolute { limits: None },
        );
        assert_eq!(mate.first_body, 0);
        assert_eq!(mate.second_body, 1);
        assert!(matches!(mate.mate_type, MateType::Revolute { .. }));
    }

    #[test]
    fn test_exploded_trail_line_distance() {
        let trail = ExplodedTrailLine {
            body_id: 1,
            assembled_origin: Vec3::ZERO,
            exploded_origin: Vec3::new(0.0, 0.05, 0.0),
        };
        let dist = trail.assembled_origin.distance(trail.exploded_origin);
        assert!((dist - 0.05).abs() < 1e-5);
    }
}
