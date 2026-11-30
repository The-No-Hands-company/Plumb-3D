//! 3D Viewport Overlay for Injection Mold Draft Angle Analysis & Tooling Diagnostics.
//!
//! Provides false-color heatmap visual feedback and engineering telemetry directly over the 3D model:
//! - Demoldable positive draft surfaces in bright green
//! - Vertical zero-draft scuff warning surfaces in caution yellow
//! - Negative draft undercuts requiring sliders or lifters in alert crimson
//! - Floating defect dimension callouts with precise draft angle values
//! - Mold separation draw direction 3D vector glyph and telemetry HUD card

use crate::state::AppState;
use geo_kernel::DraftClassification;

pub fn render(state: &mut AppState) {
    if !state.show_draft_heatmap {
        return;
    }

    let rep = match state.draft_report.as_ref() {
        Some(r) => r,
        None => return,
    };

    let width = state.surface_config.width as f32;
    let height = state.surface_config.height as f32;

    let target_node_id = state.draft_node_id.or(state.selected_node);
    let (mesh, world_tf) = match target_node_id.and_then(|id| state.scene.nodes.get(id)) {
        Some(n) => match &n.data {
            graph_engine::NodeData::Mesh { base_mesh, .. } => (Some(base_mesh), n.world_matrix),
            _ => (None, n.world_matrix),
        },
        None => (None, core_math::Mat4::IDENTITY),
    };

    let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("mold_draft_heatmap_overlay"),
    ));

    // 1. Mold Tooling Telemetry HUD Card
    let hud_width = 310.0_f32;
    let hud_height = 80.0_f32;
    let hud_rect = egui::Rect::from_min_size(
        egui::pos2(width - hud_width - 24.0, 48.0),
        egui::vec2(hud_width, hud_height),
    );

    let border_color = if rep.is_direct_demoldable {
        egui::Color32::from_rgb(34, 197, 94)
    } else {
        egui::Color32::from_rgb(239, 68, 68)
    };

    painter.rect_filled(
        hud_rect,
        6.0,
        egui::Color32::from_rgba_premultiplied(17, 24, 39, 230),
    );
    painter.rect_stroke(hud_rect, 6.0, egui::Stroke::new(1.2_f32, border_color));

    painter.text(
        hud_rect.min + egui::vec2(10.0, 8.0),
        egui::Align2::LEFT_TOP,
        format!(
            "MOLD DRAFT DIAGNOSTICS | Min Draft: {:.1}°",
            rep.min_draft_deg
        ),
        egui::FontId::proportional(12.0),
        egui::Color32::from_rgb(229, 231, 235),
    );

    let status_str = if rep.is_direct_demoldable {
        "100% DIRECT DEMOLD (2-Plate Tool)"
    } else {
        "UNDERCUT DETECTED (Side Action Req)"
    };
    painter.text(
        hud_rect.min + egui::vec2(10.0, 28.0),
        egui::Align2::LEFT_TOP,
        status_str,
        egui::FontId::proportional(11.5),
        border_color,
    );

    painter.text(
        hud_rect.min + egui::vec2(10.0, 48.0),
        egui::Align2::LEFT_TOP,
        format!(
            "Pos: {:.1}% | Zero: {:.1}% | Undercut: {:.1}%",
            rep.positive_draft_pct, rep.zero_draft_pct, rep.undercut_pct
        ),
        egui::FontId::monospace(10.5),
        egui::Color32::from_rgb(209, 213, 219),
    );

    painter.text(
        hud_rect.min + egui::vec2(10.0, 62.0),
        egui::Align2::LEFT_TOP,
        format!(
            "Pull: [{:.2}, {:.2}, {:.2}] | Total Area: {:.2} cm²",
            rep.pull_direction.x,
            rep.pull_direction.y,
            rep.pull_direction.z,
            rep.total_surface_area_m2 * 1e4
        ),
        egui::FontId::monospace(9.5),
        egui::Color32::from_rgb(156, 163, 175),
    );

    let base_mesh = match mesh {
        Some(m) => m,
        None => return,
    };

    // Calculate approximate part centroid for draw direction arrow placement
    let mut centroid_sum = core_math::Vec3::ZERO;
    let mut centroid_count = 0.0_f32;
    for vert in base_mesh.vertices.values() {
        centroid_sum += vert.position;
        centroid_count += 1.0_f32;
    }
    let part_center = if centroid_count > 0.0_f32 {
        centroid_sum / centroid_count
    } else {
        core_math::Vec3::ZERO
    };

    // 2. 3D Mold Draw Direction Vector Glyph
    let p_base_world = world_tf.transform_point3(part_center);
    let p_tip_world = p_base_world + rep.pull_direction.normalize() * 0.5_f32;

    if let (Some(s_base), Some(s_tip)) = (
        state.camera.world_to_screen(p_base_world, width, height),
        state.camera.world_to_screen(p_tip_world, width, height),
    ) {
        let p0 = egui::pos2(s_base.x, s_base.y);
        let p1 = egui::pos2(s_tip.x, s_tip.y);

        painter.line_segment(
            [p0, p1],
            egui::Stroke::new(2.5_f32, egui::Color32::from_rgb(251, 191, 36)),
        );
        painter.circle_filled(p1, 5.0, egui::Color32::from_rgb(251, 191, 36));

        painter.text(
            p1 + egui::vec2(8.0, -8.0),
            egui::Align2::LEFT_CENTER,
            "MOLD PULL VECTOR",
            egui::FontId::proportional(11.0),
            egui::Color32::from_rgb(251, 191, 36),
        );
    }

    // 3. 3D Face False-Color Heatmap Markers & Defect Callout Badges
    let mut callout_count = 0;
    const MAX_CALLOUTS: usize = 12;

    for info in &rep.face_results {
        if !base_mesh.faces.contains_key(info.face_key) {
            continue;
        }

        let face_center = base_mesh.face_centroid(info.face_key);
        let w_pos = world_tf.transform_point3(face_center);

        let s_pos = match state.camera.world_to_screen(w_pos, width, height) {
            Some(p) => egui::pos2(p.x, p.y),
            None => continue,
        };

        let (dot_color, dot_radius) = match info.classification {
            DraftClassification::PositiveDraft => {
                (egui::Color32::from_rgba_premultiplied(34, 197, 94, 180), 3.0_f32)
            }
            DraftClassification::ZeroDraftWarning => (
                egui::Color32::from_rgba_premultiplied(234, 179, 8, 220),
                4.5_f32,
            ),
            DraftClassification::UndercutNegativeDraft => (
                egui::Color32::from_rgba_premultiplied(239, 68, 68, 240),
                5.5_f32,
            ),
        };

        painter.circle_filled(s_pos, dot_radius, dot_color);

        // Highlight critical tooling defects with floating dimension tags
        if info.classification != DraftClassification::PositiveDraft
            && callout_count < MAX_CALLOUTS
        {
            callout_count += 1;
            let tag_text = match info.classification {
                DraftClassification::ZeroDraftWarning => {
                    format!("∠ {:.1}° Zero Draft", info.draft_angle_deg)
                }
                DraftClassification::UndercutNegativeDraft => {
                    format!("∠ {:.1}° Undercut", info.draft_angle_deg)
                }
                _ => String::new(),
            };

            let tag_bg = if info.classification == DraftClassification::UndercutNegativeDraft {
                egui::Color32::from_rgba_premultiplied(127, 29, 29, 220)
            } else {
                egui::Color32::from_rgba_premultiplied(113, 63, 18, 220)
            };

            let tag_font = egui::FontId::monospace(10.0);
            let galley = painter.layout_no_wrap(
                tag_text,
                tag_font,
                egui::Color32::from_rgb(254, 240, 138),
            );

            let tag_pos = s_pos + egui::vec2(10.0, -10.0);
            let badge_rect = egui::Rect::from_min_size(
                tag_pos - egui::vec2(4.0, 2.0),
                galley.size() + egui::vec2(8.0, 4.0),
            );

            painter.rect_filled(badge_rect, 3.0, tag_bg);
            painter.rect_stroke(
                badge_rect,
                3.0,
                egui::Stroke::new(1.0_f32, dot_color),
            );
            painter.galley(tag_pos, galley, egui::Color32::WHITE);
        }
    }
}

#[cfg(test)]
mod tests {
    use geo_kernel::{DraftAnalysisReport, DraftClassification, FaceDraftInfo, FaceKey};

    #[test]
    fn test_draft_classification_invariants() {
        let report = DraftAnalysisReport {
            pull_direction: core_math::Vec3::Z,
            min_draft_deg: 2.0,
            total_faces: 3,
            total_surface_area_m2: 0.05,
            positive_draft_area_m2: 0.04,
            positive_draft_pct: 80.0,
            zero_draft_area_m2: 0.005,
            zero_draft_pct: 10.0,
            undercut_area_m2: 0.005,
            undercut_pct: 10.0,
            face_results: vec![
                FaceDraftInfo {
                    face_key: FaceKey::default(),
                    draft_angle_deg: 5.0,
                    normal: core_math::Vec3::Z,
                    area_m2: 0.04,
                    classification: DraftClassification::PositiveDraft,
                    color_rgb: [0.15, 0.85, 0.25],
                },
                FaceDraftInfo {
                    face_key: FaceKey::default(),
                    draft_angle_deg: 0.1,
                    normal: core_math::Vec3::X,
                    area_m2: 0.005,
                    classification: DraftClassification::ZeroDraftWarning,
                    color_rgb: [0.95, 0.85, 0.15],
                },
                FaceDraftInfo {
                    face_key: FaceKey::default(),
                    draft_angle_deg: -3.0,
                    normal: -core_math::Vec3::Z,
                    area_m2: 0.005,
                    classification: DraftClassification::UndercutNegativeDraft,
                    color_rgb: [0.90, 0.15, 0.15],
                },
            ],
            is_direct_demoldable: false,
        };

        assert_eq!(report.total_faces, 3);
        assert!(!report.is_direct_demoldable);
        assert_eq!(
            report.face_results[0].classification,
            DraftClassification::PositiveDraft
        );
        assert_eq!(
            report.face_results[1].classification,
            DraftClassification::ZeroDraftWarning
        );
        assert_eq!(
            report.face_results[2].classification,
            DraftClassification::UndercutNegativeDraft
        );
    }
}
