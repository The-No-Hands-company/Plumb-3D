pub mod sculpt_alpha_hud;
pub mod sculpt_analytics_hud;
pub mod sculpt_bake_hud;
pub mod sculpt_bisect_hud;
pub mod sculpt_cage_hud;
pub mod sculpt_cloth_hud;
pub mod sculpt_deform_hud;
pub mod sculpt_dock;
pub mod sculpt_extract_hud;
pub mod sculpt_facesets_overlay;
pub mod sculpt_fiber_hud;
pub mod sculpt_imm_hud;
pub mod sculpt_inset_jitter_hud;
pub mod sculpt_layers_hud;
pub mod sculpt_mask_ops_hud;
pub mod sculpt_morph_hud;
pub mod sculpt_multires_hud;
pub mod sculpt_panel_paint_hud;
pub mod sculpt_perf_hud;
pub mod sculpt_poke_mask_hud;
pub mod sculpt_polish_hud;
pub mod sculpt_polygroups_ao_hud;
pub mod sculpt_polypaint_hud;
pub mod sculpt_pose_overlay;
pub mod sculpt_presets_hud;
pub mod sculpt_radial_hud;
pub mod sculpt_repair_hud;
pub mod sculpt_retopo_hud;
pub mod sculpt_slice_array_hud;
pub mod sculpt_solidify_deform_hud;
pub mod sculpt_stencil_hud;
pub mod sculpt_stencil_overlay;
pub mod sculpt_stroke_hud;
pub mod sculpt_symmetry_hud;
pub mod sculpt_tiles;
pub mod sculpt_topology_hud;
pub mod sculpt_uv_transfer_hud;
pub mod sculpt_warp_hud;

use app::state::AppState;
use app::types::InteractionMode;

/// Renders all Sculptor-specific viewport overlays, HUDs, and tool strips.
pub fn draw_sculptor_overlays(state: &mut AppState) {
    app::live_pathtracer::step_live_viewport_pathtracer(state);
    if state.welcome_hub.show_dialog {
        return;
    }
    app::live_pathtracer::render_live_pathtracer_overlay(state);
    if state.interaction_mode == InteractionMode::Sculpt {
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
        sculpt_bisect_hud::render(state);
        sculpt_slice_array_hud::render(state);
        sculpt_solidify_deform_hud::render(state);
        sculpt_panel_paint_hud::render(state);
        sculpt_poke_mask_hud::render(state);
        sculpt_uv_transfer_hud::render(state);
        sculpt_polygroups_ao_hud::render(state);
        sculpt_inset_jitter_hud::render(state);
        sculpt_cage_hud::render(state);
        sculpt_fiber_hud::render(state);
        sculpt_warp_hud::render(state);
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
    app::ui::overlays::tools::render(state);
    app::ui::overlays::hud::render_navigation_gizmo(state);
}
