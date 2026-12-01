pub mod assembly_mate_overlay;
pub mod cam_toolpath_overlay;
pub mod camera_gate;
pub mod curvature_comb_overlay;
pub mod cutter_overlay;
pub mod drafting_sheet_overlay;
pub mod fea_overlay;
pub mod hud;
pub mod mesh_features;
pub mod modals;
pub mod mold_draft_overlay;
pub mod operator_panel;
pub mod pie_menu_overlay;
pub mod push_pull_overlay;
pub mod sculpt_dock;
pub mod sculpt_facesets_overlay;
pub mod sculpt_alpha_hud;
pub mod sculpt_analytics_hud;
pub mod sculpt_cloth_hud;
pub mod sculpt_layers_hud;
pub mod sculpt_polish_hud;
pub mod sculpt_presets_hud;
pub mod sculpt_bake_hud;
pub mod sculpt_stroke_hud;
pub mod sculpt_stencil_hud;
pub mod sculpt_imm_hud;
pub mod sculpt_extract_hud;
pub mod sculpt_retopo_hud;
pub mod sculpt_perf_hud;
pub mod sculpt_repair_hud;
pub mod sculpt_topology_hud;
pub mod sculpt_deform_hud;
pub mod sculpt_mask_ops_hud;
pub mod sculpt_symmetry_hud;
pub mod sculpt_morph_hud;
pub mod sculpt_multires_hud;
pub mod sculpt_polypaint_hud;
pub mod sculpt_pose_overlay;
pub mod sculpt_radial_hud;
pub mod sculpt_stencil_overlay;
pub mod sculpt_tiles;
pub mod selection_overlay;
pub mod sheet_metal_overlay;
pub mod sketch_overlay;
pub mod tool_strip;
pub mod tools;
pub mod walkthrough;
pub mod walkthrough_actions;
pub mod walkthrough_crate;

use crate::state::AppState;

pub fn draw_overlays(state: &mut AppState) {
    crate::live_pathtracer::step_live_viewport_pathtracer(state);
    // The welcome hub is modal: viewport annotations would otherwise paint on top of it,
    // because egui draws free painters after all windows of the same order.
    if state.welcome_hub.show_dialog {
        return;
    }
    crate::live_pathtracer::render_live_pathtracer_overlay(state);
    camera_gate::render(state);
    cutter_overlay::render(state);
    cam_toolpath_overlay::render(state);
    mold_draft_overlay::render(state);
    assembly_mate_overlay::render(state);
    sheet_metal_overlay::render(state);
    drafting_sheet_overlay::render(state);
    fea_overlay::render(state);
    selection_overlay::render_selection_overlay(state);
    if state.interaction_mode == crate::types::InteractionMode::Sculpt {
        sculpt_tiles::render(state);
        sculpt_dock::render(state);
        sculpt_multires_hud::render(state);
        sculpt_mask_ops_hud::render(state);
        sculpt_morph_hud::render(state);
        sculpt_polypaint_hud::render(state);
        sculpt_alpha_hud::render(state);
        sculpt_analytics_hud::render(state);
        sculpt_cloth_hud::render(state);
        sculpt_layers_hud::render(state);
        sculpt_polish_hud::render(state);
        sculpt_presets_hud::render(state);
        sculpt_bake_hud::render(state);
        sculpt_stroke_hud::render(state);
        sculpt_stencil_hud::render(state);
        sculpt_imm_hud::render(state);
        sculpt_extract_hud::render(state);
        sculpt_retopo_hud::render(state);
        sculpt_perf_hud::render(state);
        sculpt_repair_hud::render(state);
        sculpt_topology_hud::render(state);
        sculpt_deform_hud::render(state);
        sculpt_symmetry_hud::render(state);
        sculpt_pose_overlay::render(state);
        sculpt_radial_hud::render(state);
        sculpt_stencil_overlay::render(state);
        sculpt_facesets_overlay::render(state);
    }
    tools::render(state);
    modals::render(state);
    push_pull_overlay::render(state);
    operator_panel::render(state);
    sketch_overlay::render(state);
    curvature_comb_overlay::render(state);
    mesh_features::render(state);
    hud::render(state);
    walkthrough::render(state);
}
