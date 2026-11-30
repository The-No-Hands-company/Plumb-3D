//! 3D Viewport Overlay for FEA Structural Stress & Von Mises Heatmap Telemetry.
//!
//! Provides false-color heatmap visual feedback and structural failure diagnostics directly over the 3D model:
//! - Color-mapped Von Mises equivalent stress heatmap (Jet/Rainbow gradient: Blue = low stress -> Cyan -> Green -> Yellow -> Red = peak stress)
//! - Floating Peak Stress Hot-Spot badge (`⚡ PEAK STRESS: {:.1} MPa [YIELD EXCEEDED]`)
//! - Telemetry HUD card with Maximum Von Mises stress, Peak Deflection (mm), and Factor of Safety (FoS) rating pill
//! - Stress colormap legend gradient bar

use crate::state::AppState;
use core_math::Mat4;

/// Maps a normalized stress value t in [0.0, 1.0] to a Jet/Rainbow gradient Color32.
/// Blue (0.0) -> Cyan (0.25) -> Green (0.5) -> Yellow (0.75) -> Red (1.0)
pub fn stress_colormap(t: f32) -> egui::Color32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.25 {
        let s = t / 0.25;
        let r = 0u8;
        let g = (60.0 * (1.0 - s) + 215.0 * s) as u8;
        let b = (240.0 * (1.0 - s) + 245.0 * s) as u8;
        egui::Color32::from_rgb(r, g, b)
    } else if t < 0.50 {
        let s = (t - 0.25) / 0.25;
        let r = (34.0 * s) as u8;
        let g = (215.0 * (1.0 - s) + 197.0 * s) as u8;
        let b = (245.0 * (1.0 - s) + 94.0 * s) as u8;
        egui::Color32::from_rgb(r, g, b)
    } else if t < 0.75 {
        let s = (t - 0.50) / 0.25;
        let r = (34.0 * (1.0 - s) + 245.0 * s) as u8;
        let g = (197.0 * (1.0 - s) + 158.0 * s) as u8;
        let b = (94.0 * (1.0 - s) + 11.0 * s) as u8;
        egui::Color32::from_rgb(r, g, b)
    } else {
        let s = (t - 0.75) / 0.25;
        let r = (245.0 * (1.0 - s) + 239.0 * s) as u8;
        let g = (158.0 * (1.0 - s) + 68.0 * s) as u8;
        let b = (11.0 * (1.0 - s) + 68.0 * s) as u8;
        egui::Color32::from_rgb(r, g, b)
    }
}

pub fn render(state: &mut AppState) {
    if !state.show_fea_heatmap {
        return;
    }

    let rep = match state.fea_report.as_ref() {
        Some(r) => r,
        None => return,
    };

    let width = state.surface_config.width as f32;
    let height = state.surface_config.height as f32;

    let target_node_id = state.fea_node_id.or(state.selected_node);
    let world_tf = match target_node_id.and_then(|id| state.scene.nodes.get(id)) {
        Some(n) => n.world_matrix,
        None => Mat4::IDENTITY,
    };

    let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("fea_stress_heatmap_overlay"),
    ));

    // Determine Y position for FEA HUD (avoid overlapping Mold Draft HUD if both are active)
    let hud_y = if state.show_draft_heatmap && state.draft_report.is_some() {
        138.0_f32
    } else {
        48.0_f32
    };

    // 1. FEA Telemetry HUD Card
    let hud_width = 330.0_f32;
    let hud_height = 92.0_f32;
    let hud_rect = egui::Rect::from_min_size(
        egui::pos2(width - hud_width - 24.0, hud_y),
        egui::vec2(hud_width, hud_height),
    );

    let (fos_color, fos_status) = if rep.min_factor_of_safety >= 2.0 {
        (egui::Color32::from_rgb(34, 197, 94), "SAFE (ELASTIC)")
    } else if rep.min_factor_of_safety >= 1.0 {
        (egui::Color32::from_rgb(234, 179, 8), "MARGINAL YIELD")
    } else {
        (egui::Color32::from_rgb(239, 68, 68), "CRITICAL FAILURE")
    };

    painter.rect_filled(
        hud_rect,
        6.0,
        egui::Color32::from_rgba_premultiplied(15, 23, 42, 235),
    );
    painter.rect_stroke(hud_rect, 6.0, egui::Stroke::new(1.2_f32, fos_color));

    painter.text(
        hud_rect.min + egui::vec2(10.0, 8.0),
        egui::Align2::LEFT_TOP,
        "FEA STRUCTURAL STRESS TELEMETRY",
        egui::FontId::proportional(12.0),
        egui::Color32::from_rgb(241, 245, 249),
    );

    painter.text(
        hud_rect.min + egui::vec2(10.0, 28.0),
        egui::Align2::LEFT_TOP,
        format!("FoS: {:.2} [{}]", rep.min_factor_of_safety, fos_status),
        egui::FontId::proportional(11.5),
        fos_color,
    );

    painter.text(
        hud_rect.min + egui::vec2(10.0, 48.0),
        egui::Align2::LEFT_TOP,
        format!(
            "Peak Von Mises: {:.2} MPa | Yield: {}",
            rep.max_von_mises_mpa,
            if rep.is_yield_exceeded {
                "EXCEEDED"
            } else {
                "OK"
            }
        ),
        egui::FontId::monospace(10.5),
        egui::Color32::from_rgb(226, 232, 240),
    );

    painter.text(
        hud_rect.min + egui::vec2(10.0, 68.0),
        egui::Align2::LEFT_TOP,
        format!(
            "Max Deflection: {:.3} mm | Solved Nodes: {}",
            rep.max_displacement_mm,
            rep.deformed_nodes.len()
        ),
        egui::FontId::monospace(9.5),
        egui::Color32::from_rgb(148, 163, 184),
    );

    // 2. Colormap Legend Gradient Bar
    let legend_width = 16.0_f32;
    let legend_height = 140.0_f32;
    let legend_top = hud_y + hud_height + 16.0_f32;
    let legend_right = width - 42.0_f32;
    let legend_rect = egui::Rect::from_min_size(
        egui::pos2(legend_right, legend_top),
        egui::vec2(legend_width, legend_height),
    );

    // Background and border
    painter.rect_filled(
        legend_rect.expand(2.0),
        3.0,
        egui::Color32::from_rgba_premultiplied(15, 23, 42, 200),
    );
    painter.rect_stroke(
        legend_rect.expand(2.0),
        3.0,
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(71, 85, 105)),
    );

    let num_steps = 28;
    let step_h = legend_height / num_steps as f32;
    for step in 0..num_steps {
        let t_top = 1.0 - (step as f32 / num_steps as f32);
        let color = stress_colormap(t_top);
        let y0 = legend_top + step as f32 * step_h;
        let rect = egui::Rect::from_min_size(
            egui::pos2(legend_right, y0),
            egui::vec2(legend_width, step_h + 0.5),
        );
        painter.rect_filled(rect, 0.0, color);
    }

    // Legend Title & Labels
    painter.text(
        egui::pos2(legend_right + legend_width * 0.5, legend_top - 12.0),
        egui::Align2::CENTER_CENTER,
        "Stress (MPa)",
        egui::FontId::proportional(10.0),
        egui::Color32::from_rgb(203, 213, 225),
    );

    painter.text(
        egui::pos2(legend_right - 6.0, legend_top),
        egui::Align2::RIGHT_CENTER,
        format!("{:.1}", rep.max_von_mises_mpa),
        egui::FontId::monospace(9.5),
        egui::Color32::from_rgb(239, 68, 68),
    );

    painter.text(
        egui::pos2(legend_right - 6.0, legend_top + legend_height * 0.5),
        egui::Align2::RIGHT_CENTER,
        format!("{:.1}", rep.max_von_mises_mpa * 0.5),
        egui::FontId::monospace(9.5),
        egui::Color32::from_rgb(34, 197, 94),
    );

    painter.text(
        egui::pos2(legend_right - 6.0, legend_top + legend_height),
        egui::Align2::RIGHT_CENTER,
        "0.0",
        egui::FontId::monospace(9.5),
        egui::Color32::from_rgb(59, 130, 246),
    );

    // 3. Render 3D Node Heatmap & Identify Peak Stress Node
    let max_stress = rep.max_von_mises_mpa.max(1e-4);
    let mut peak_node_info: Option<(egui::Pos2, f32, f32)> = None;
    let mut highest_stress_found = -1.0_f32;

    for (i, &local_pos) in rep.deformed_nodes.iter().enumerate() {
        let stress = rep.node_von_mises_mpa.get(i).copied().unwrap_or(0.0);
        let world_pos = world_tf.transform_point3(local_pos);

        let screen_pt = match state.camera.world_to_screen(world_pos, width, height) {
            Some(p) => egui::pos2(p.x, p.y),
            None => continue,
        };

        let t = (stress / max_stress).clamp(0.0, 1.0);
        let color = stress_colormap(t);
        let radius = 3.5_f32 + t * 2.0_f32;

        // Glowing outer halo for high stress zones (t > 0.8)
        if t > 0.8 {
            painter.circle_filled(
                screen_pt,
                radius + 3.0,
                egui::Color32::from_rgba_premultiplied(color.r(), color.g(), color.b(), 60),
            );
        }

        painter.circle_filled(screen_pt, radius, color);

        if stress > highest_stress_found {
            highest_stress_found = stress;
            let disp = rep
                .node_displacements
                .get(i)
                .map(|d| d.length())
                .unwrap_or(0.0);
            peak_node_info = Some((screen_pt, stress, disp));
        }
    }

    // 4. Floating Peak Stress Hot-Spot Badge
    if let Some((peak_pos, peak_val, peak_disp)) = peak_node_info {
        if peak_val > 0.01 {
            // Target highlight rings around peak node
            painter.circle_stroke(
                peak_pos,
                10.0,
                egui::Stroke::new(1.8_f32, egui::Color32::from_rgb(239, 68, 68)),
            );
            painter.circle_stroke(
                peak_pos,
                15.0,
                egui::Stroke::new(
                    0.8_f32,
                    egui::Color32::from_rgba_premultiplied(239, 68, 68, 140),
                ),
            );

            let badge_offset = egui::vec2(28.0, -32.0);
            let badge_pos = peak_pos + badge_offset;

            // Connecting leader line
            painter.line_segment(
                [peak_pos, badge_pos + egui::vec2(0.0, 10.0)],
                egui::Stroke::new(1.2_f32, egui::Color32::from_rgb(239, 68, 68)),
            );

            let badge_title = format!("⚡ PEAK: {:.1} MPa", peak_val);
            let badge_sub = format!("Disp: {:.2} mm", peak_disp);
            let badge_w = 120.0_f32;
            let badge_h = if rep.is_yield_exceeded {
                42.0_f32
            } else {
                32.0_f32
            };
            let badge_rect = egui::Rect::from_min_size(badge_pos, egui::vec2(badge_w, badge_h));

            painter.rect_filled(
                badge_rect,
                4.0,
                egui::Color32::from_rgba_premultiplied(24, 24, 27, 240),
            );
            painter.rect_stroke(
                badge_rect,
                4.0,
                egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(239, 68, 68)),
            );

            painter.text(
                badge_pos + egui::vec2(6.0, 3.0),
                egui::Align2::LEFT_TOP,
                badge_title,
                egui::FontId::monospace(10.0),
                egui::Color32::from_rgb(248, 113, 113),
            );

            painter.text(
                badge_pos + egui::vec2(6.0, 16.0),
                egui::Align2::LEFT_TOP,
                badge_sub,
                egui::FontId::monospace(9.0),
                egui::Color32::from_rgb(203, 213, 225),
            );

            if rep.is_yield_exceeded {
                painter.text(
                    badge_pos + egui::vec2(6.0, 28.0),
                    egui::Align2::LEFT_TOP,
                    "[YIELD EXCEEDED]",
                    egui::FontId::monospace(8.5),
                    egui::Color32::from_rgb(239, 68, 68),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::stress_colormap;
    use core_math::Vec3;
    use geo_kernel::FeaReport;

    #[test]
    fn test_stress_colormap_endpoints() {
        let low = stress_colormap(0.0);
        let mid = stress_colormap(0.5);
        let high = stress_colormap(1.0);

        // Low stress should be predominantly blue
        assert!(low.b() > low.r());
        // Mid stress should be green
        assert!(mid.g() > mid.r() && mid.g() > mid.b());
        // High stress should be predominantly red
        assert!(high.r() > high.b());
    }

    #[test]
    fn test_fea_report_invariants() {
        let report = FeaReport {
            node_displacements: vec![Vec3::ZERO, Vec3::new(0.0, 0.0, -0.05)],
            node_von_mises_mpa: vec![10.0, 240.0],
            max_von_mises_mpa: 240.0,
            min_factor_of_safety: 1.04,
            max_displacement_mm: 0.05,
            deformed_nodes: vec![Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 0.95)],
            is_yield_exceeded: false,
        };

        assert_eq!(report.node_displacements.len(), 2);
        assert_eq!(report.node_von_mises_mpa.len(), 2);
        assert_eq!(report.max_von_mises_mpa, 240.0);
        assert!(!report.is_yield_exceeded);
    }
}
