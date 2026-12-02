use crate::state::AppState;
use crate::types::*;

/// Returns the compact single-line status bar hint for standalone Modeler.
pub fn modeler_status_hint(state: &AppState) -> &'static str {
    modeler_status_hint_from_flags(
        state.show_csg_panel,
        state.sdf_studio.is_open,
        state.voxel_studio.is_open,
        state.interaction_mode,
    )
}

pub fn modeler_status_hint_from_flags(
    csg_open: bool,
    sdf_open: bool,
    voxel_open: bool,
    mode: InteractionMode,
) -> &'static str {
    if csg_open {
        "CSG: Drag Center to Move | Drag Cyan Corner to Resize | Ctrl+Z: Undo"
    } else if sdf_open {
        "SDF: Drag Center to Move | Drag Cyan Corner to Resize | Ctrl+Z: Undo"
    } else if voxel_open {
        "VOXELS: Drag to Place/Paint/Fill | Shift: Erase | Sym X / 3x3 | Ctrl+Z: Undo"
    } else {
        match mode {
            InteractionMode::Edit => {
                "1/2/3: Vert/Edge/Face | E: Extrude | I: Inset | Ctrl+B: Bevel | O: Soft | Tab: Done"
            }
            InteractionMode::CurveEdit => {
                "CURVE: P: Pen | Click: Knot/Handle | Fillet/Chamfer/Lathe/Skin Cage | Tab: Done"
            }
            InteractionMode::Sketch => {
                "SKETCH: Click Workplane to Draw | H/V/Coinc/Solve | Depth + Extrude | Tab: Done"
            }
            _ => {
                "MMB: Orbit | W/E/R: Move/Rot/Scale | Alt+G/R/S: Reset | Tab: Edit Shape | F3: Search"
            }
        }
    }
}

/// Draws the dynamic, context-sensitive Viewport Action Hints badge (HUD overlay).
pub fn draw_viewport_hints(state: &mut AppState) {
    let any_modal = state.inset_modal_active
        || state.extrude_modal_active
        || state.bevel_modal_active
        || state.knife_active
        || state.loop_cut_active
        || state.edge_crease_modal_active
        || state.vertex_crease_modal_active
        || state.planar_draw_active;
    // In standalone Modeler, idle hints live inside the bottom status bar to avoid stacked bars.
    if state.app_profile == AppProfile::Modeler && !any_modal {
        return;
    }

    let ctx = state.egui_ctx.clone();

    // Determine the active operational context and appropriate hint text
    let (icon, main_hint, sub_hint) = if state.inset_modal_active {
        (
            "INSET",
            "Drag: Inset Factor  |  Type: Exact Thickness  |  I: Individual Faces",
            "Enter / LMB: Confirm  |  Esc / RMB: Cancel",
        )
    } else if state.extrude_modal_active {
        (
            "EXTRUDE",
            "Drag: Extrude Distance  |  Type: Value (m)  |  X/Y/Z: Constrain Axis",
            "Enter / LMB: Confirm  |  Esc / RMB: Cancel",
        )
    } else if state.bevel_modal_active {
        (
            "BEVEL",
            "Drag: Bevel Width  |  Wheel: Segments count  |  Type: Exact Width",
            "Enter / LMB: Confirm  |  Esc / RMB: Cancel",
        )
    } else if state.knife_active {
        (
            "KNIFE",
            "LMB: Snap / Add Cut Point along Edge or Face",
            "Enter: Finalize Cut  |  Esc: Cancel Tool",
        )
    } else if state.loop_cut_active {
        (
            "LOOP CUT",
            "Move: Target Edge Ring  |  Wheel: Number of Cuts  |  LMB: Slide Loop",
            "Enter / LMB: Confirm  |  Esc / RMB: Cancel",
        )
    } else if state.edge_crease_modal_active {
        (
            "EDGE CREASE",
            "Drag: Adjust Crease Weight (0.0 Sub-D Soft -> 1.0 Sharp Edge)",
            "Enter / LMB: Confirm  |  Esc / RMB: Cancel",
        )
    } else if state.vertex_crease_modal_active {
        (
            "VERTEX CREASE",
            "Drag: Adjust Semi-Sharp Corner Weight (OpenSubdiv)",
            "Enter / LMB: Confirm  |  Esc / RMB: Cancel",
        )
    } else if state.planar_draw_active {
        (
            "DRAW SPLIT",
            "LMB: Place 3+ Loop Points on Face  |  Undo Pt: Step Back",
            "Close & Split: Auto-Split Face for Push-Pull (Shift+E)  |  Ctrl+Z: Undo",
        )
    } else if state.interaction_mode == InteractionMode::Sculpt {
        (
            "SCULPT",
            "LMB: Brush Stroke  |  Ctrl+LMB: Invert (+/-)  |  Shift+LMB: Smooth  |  Alt+LMB: Mask",
            "D/C/B/I/F/S/P/G/K/M: Brushes  |  [ / ]: Radius  |  - / +: Strength  |  X: Symmetry  |  LMB Background: Orbit",
        )
    } else if state.interaction_mode == InteractionMode::CurveEdit {
        (
            "CURVE",
            "LMB: Select Knot / Tangent Handle  |  W/E/R: Transform Handle",
            "P: Curve Pen Tool  |  Tab: Return to Object Mode",
        )
    } else if state.interaction_mode == InteractionMode::Edit {
        let level_str = match state.sub_element_level {
            SubElementLevel::Vertex => "1: Vertices  |  W: Move  R: Scale  |  Tab: Done (Object Mode)",
            SubElementLevel::Edge => "2: Edges  |  Ctrl+B: Bevel  Ctrl+R: Loop Cut  |  Tab: Done",
            SubElementLevel::Face => "3: Faces  |  E: Extrude  I: Inset  |  Tab: Done (Object Mode)",
        };
        (
            "EDIT",
            "LMB: Pick  |  Shift+LMB: Multi  |  E: Extrude  |  I: Inset  |  Ctrl+B: Bevel  |  Ctrl+R: Loop Cut",
            level_str,
        )
    } else {
        (
            "OBJECT",
            "LMB: Select  |  MMB: Orbit  |  Shift+MMB: Pan  |  W: Move  E: Rotate  R: Scale",
            "Tab: Edit Shape  |  + Add (Left Strip)  |  F3: Search  |  F1: Manual",
        )
    };

    let vp = state.egui_ctx.available_rect();

    egui::Area::new(egui::Id::new("viewport_action_hints_area"))
        .pivot(egui::Align2::CENTER_BOTTOM)
        .fixed_pos(egui::pos2(vp.center().x, vp.max.y - 10.0))
        .show(&ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(16, 20, 28, 225))
                .stroke(egui::Stroke::new(
                    1.0_f32,
                    egui::Color32::from_rgba_premultiplied(226, 179, 87, 140),
                ))
                .rounding(egui::Rounding::same(6.0_f32))
                .inner_margin(egui::Margin::symmetric(14.0, 6.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(icon)
                                .size(11.0)
                                .strong()
                                .color(egui::Color32::from_rgb(226, 179, 87)),
                        );
                        ui.separator();
                        ui.label(
                            egui::RichText::new(main_hint)
                                .size(11.0)
                                .color(egui::Color32::from_rgb(230, 238, 250)),
                        );
                        ui.separator();
                        ui.label(
                            egui::RichText::new(sub_hint)
                                .size(10.5)
                                .color(egui::Color32::from_rgb(160, 180, 210)),
                        );
                    });
                });
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_modeler_status_hints_cover_all_studios_and_modes() {
        assert!(modeler_status_hint_from_flags(true, false, false, InteractionMode::Object).contains("CSG:"));
        assert!(modeler_status_hint_from_flags(false, true, false, InteractionMode::Object).contains("SDF:"));
        assert!(modeler_status_hint_from_flags(false, false, true, InteractionMode::Object).contains("VOXELS:"));
        assert!(modeler_status_hint_from_flags(false, false, false, InteractionMode::Edit).contains("Bevel"));
        assert!(modeler_status_hint_from_flags(false, false, false, InteractionMode::CurveEdit).contains("CURVE:"));
        assert!(modeler_status_hint_from_flags(false, false, false, InteractionMode::Sketch).contains("SKETCH:"));
        assert!(modeler_status_hint_from_flags(false, false, false, InteractionMode::Object).contains("Alt+G/R/S"));
    }
}
