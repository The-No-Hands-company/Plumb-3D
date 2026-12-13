pub mod assembly_mate_overlay;
pub mod viewport_overlays_panel;
pub mod bmesh_blockout;
pub mod cam_toolpath_overlay;
pub mod camera_gate;
pub mod csg_panel;
pub mod curvature_comb_overlay;
pub mod cutter_overlay;
pub mod drafting_sheet_overlay;
pub mod fea_overlay;
pub mod grease_pencil_overlay;
pub mod hud;
pub mod measure_overlay;
pub mod mesh_features;
pub mod modal_edit_overlay;
pub mod motion_path;
pub mod modals;
pub mod mold_draft_overlay;
pub mod operator_panel;
pub mod pie_menu_overlay;
pub mod planar_draw;
pub mod push_pull_overlay;
pub mod sdf_studio_panel;
pub mod selection_overlay;
pub mod sheet_metal_overlay;
pub mod sketch_overlay;
pub mod sketch_photo_panel;
pub mod tool_strip;
pub mod tool_strip_edit;
pub mod tool_strip_object;
pub mod voxel_panel;
pub mod tools;
pub mod walkthrough;
pub mod walkthrough_actions;
pub mod walkthrough_crate;
pub mod walkthrough_graveyard;

use crate::state::AppState;

/// Default top-left position for floating studio panels inside the current viewport rect,
/// offsetting past the left Tool Strip when visible and clamping for narrow viewports.
pub fn studio_panel_default_pos(vp: egui::Rect, show_left_toolbar: bool) -> egui::Pos2 {
    let x_offset = if show_left_toolbar { 132.0 } else { 14.0 };
    egui::pos2(
        (vp.min.x + x_offset).min((vp.max.x - 240.0).max(vp.min.x + 8.0)),
        vp.min.y + 12.0,
    )
}

pub fn draw_overlays(state: &mut AppState) {
    crate::live_pathtracer::step_live_viewport_pathtracer(state);
    // The welcome hub is modal: viewport annotations would otherwise paint on top of it,
    // because egui draws free painters after all windows of the same order.
    if state.welcome_hub.show_dialog {
        return;
    }
    crate::live_pathtracer::render_live_pathtracer_overlay(state);
    if state.app_profile != crate::types::AppProfile::Sculptor {
        camera_gate::render(state);
        measure_overlay::render(state);
        modal_edit_overlay::render(state);
        bmesh_blockout::draw_bmesh_blockout_panel(state);
        cutter_overlay::render(state);
        cam_toolpath_overlay::render(state);
        mold_draft_overlay::render(state);
        assembly_mate_overlay::render(state);
        sheet_metal_overlay::render(state);
        drafting_sheet_overlay::render(state);
        fea_overlay::render(state);
        selection_overlay::render_selection_overlay(state);
    }
    tools::render(state);
    if state.app_profile != crate::types::AppProfile::Sculptor {
        csg_panel::render(state);
        sdf_studio_panel::render(state);
        voxel_panel::render(state);
        sketch_photo_panel::render(state);
        planar_draw::render(state);
        modals::render(state);
        push_pull_overlay::render(state);
        operator_panel::render(state);
        sketch_overlay::render(state);
        curvature_comb_overlay::render(state);
        mesh_features::render(state);
        motion_path::render(state);
        grease_pencil_overlay::handle_freehand_draw(state);
        grease_pencil_overlay::render(state);
        hud::render(state);
        walkthrough::render(state);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_studio_panel_default_pos_respects_outliner_and_narrow_viewport() {
        let vp_with_outliner = egui::Rect::from_min_max(egui::pos2(220.0, 64.0), egui::pos2(1280.0, 800.0));
        assert_eq!(
            studio_panel_default_pos(vp_with_outliner, true),
            egui::pos2(352.0, 76.0)
        );
        assert_eq!(
            studio_panel_default_pos(vp_with_outliner, false),
            egui::pos2(234.0, 76.0)
        );

        let narrow_vp = egui::Rect::from_min_max(egui::pos2(200.0, 64.0), egui::pos2(320.0, 500.0));
        let pos = studio_panel_default_pos(narrow_vp, true);
        assert!(pos.x >= narrow_vp.min.x + 8.0 && pos.x < narrow_vp.max.x);
    }
}
