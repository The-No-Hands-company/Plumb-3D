mod io_ops;
mod materials_and_groups;
mod modeling;
mod modifiers;
mod scene_ops;
mod selection;
pub mod spawning;
mod uv_ops;

pub use io_ops::{handoff_to_app, import_model_from_file, open_plmb_file};

use geo_kernel::{Mesh, MirrorAxis};
use graph_engine::{LightType, NodeId};

use crate::state::AppState;

#[derive(Default)]
pub struct UiActions {
    pub spawn_mesh: Option<(&'static str, Mesh)>,
    pub spawn_light: Option<(&'static str, LightType)>,
    pub spawn_camera: bool,
    pub spawn_joint: bool,
    pub spawn_curve: Option<usize>,
    pub add_child_joint: Option<(NodeId, f32)>,
    pub bind_armature_request: Option<(NodeId, NodeId)>,
    pub add_subdivide_to_selected: bool,
    pub add_catmull_clark_to_selected: bool,
    pub add_geometry_nodes_to_selected: bool,
    pub add_displace_to_selected: bool,
    pub add_taper_to_selected: bool,
    pub add_boolean_diff: bool,
    pub add_vdb_boolean_smooth_union: bool,
    pub add_decimate_to_selected: bool,
    pub add_weld_to_selected: bool,
    pub add_bevel_to_selected: bool,
    pub add_lattice_to_selected: bool,
    pub add_curve_mod_to_selected: bool,
    pub add_solidify_to_selected: bool,
    pub add_array_to_selected: bool,
    pub add_smooth_to_selected: bool,
    pub add_shrinkwrap_to_selected: bool,
    pub add_simple_deform_to_selected: bool,
    pub add_screw_to_selected: bool,
    pub add_triangulate_to_selected: bool,
    pub add_wireframe_to_selected: bool,
    pub add_skin_envelope_to_selected: bool,
    pub add_remesh_to_selected: bool,
    pub add_weighted_normal_to_selected: bool,
    pub add_morpher_to_selected: bool,
    pub add_cloth_to_selected: bool,
    pub add_particle_system_to_selected: bool,
    pub trigger_capture_morph_target: bool,
    pub trigger_join_meshes: bool,
    pub trigger_separate_faces: bool,
    pub trigger_inset: bool,
    pub trigger_flip_normals: bool,
    pub trigger_recalculate_normals: Option<bool>,
    pub trigger_bisect: bool,
    pub trigger_triangulate: bool,
    pub trigger_bevel_vertex: bool,
    pub trigger_merge_vertices: bool,
    pub trigger_slide_edges: bool,
    pub trigger_mark_sharp: bool,
    pub trigger_clear_sharp: bool,
    pub trigger_clear_crease: bool,
    pub trigger_auto_smooth: bool,
    pub trigger_separate_loose_parts: bool,
    pub trigger_separate_by_material: bool,
    pub trigger_symmetrize: bool,
    pub trigger_clean_degenerate: bool,
    pub trigger_spin: bool,
    pub trigger_cap_holes: bool,
    pub trigger_grid_fill: bool,
    pub trigger_bridge_edge_loops: bool,
    pub trigger_shortest_path: bool,
    pub trigger_convert_curve: bool,
    pub trigger_extract_curve: bool,
    pub trigger_fillet_curve: Option<f32>,
    pub trigger_fillet_selected_curve: Option<f32>,
    pub trigger_lathe_curve: Option<(u32, f32)>,
    pub trigger_trim_curves: Option<bool>,
    pub trigger_connect_tangent_arc: bool,
    pub trigger_fill_vertex_color: bool,
    pub trigger_invert_sculpt_mask: bool,
    pub trigger_clear_sculpt_mask: bool,
    pub trigger_smooth_sculpt_mask: bool,
    pub trigger_voxel_remesh: Option<f32>,
    pub trigger_quadriflow_retopo: Option<usize>,
    pub trigger_decimate_mesh: Option<f32>,
    pub trigger_record_morph_target: bool,
    pub trigger_apply_morph_blend: bool,
    // v2.6.0
    pub trigger_grow_mask: bool,
    pub trigger_shrink_mask: bool,
    pub trigger_blur_mask: bool,
    pub trigger_extract_mask_mesh: bool,
    pub trigger_mask_from_curvature: bool,
    pub trigger_polypaint_fill: bool,
    pub trigger_sculpt_undo: bool,
    // v2.7.0
    pub trigger_noise_displace: bool,
    pub trigger_auto_crease: bool,
    pub trigger_clear_creases: bool,
    pub trigger_symmetrize_x: bool,
    pub trigger_symmetrize_y: bool,
    pub trigger_symmetrize_z: bool,
    pub trigger_shrink_fatten: bool,
    pub trigger_relax_vertices: bool,
    pub trigger_rip_vertices: bool,
    pub trigger_un_bevel: bool,
    pub trigger_dissolve_faces: bool,
    pub trigger_add_material_slot: bool,
    pub trigger_remove_material_slot: bool,
    pub trigger_assign_material_slot: Option<u32>,
    pub trigger_select_material_faces: Option<u32>,
    pub trigger_deselect_material_faces: Option<u32>,
    pub trigger_mirror_vertex_group: Option<(String, String)>,
    pub trigger_normalize_vertex_groups: Option<Vec<String>>,
    pub trigger_apply_align: bool,
    pub trigger_group_nodes: bool,
    pub trigger_duplicate_node: bool,
    pub trigger_boolean_carve: bool,
    pub trigger_loft_curves: bool,
    pub spawn_group: bool,
    pub apply_modifier_idx: Option<(usize, String)>,
    pub duplicate_modifier_idx: Option<usize>,
    pub remove_modifier_idx: Option<usize>,
    pub reorder_modifier: Option<(usize, usize)>,
    pub collapse_modifiers: bool,
    pub add_mirror_to_selected: Option<MirrorAxis>,
    pub delete_selected: bool,
    pub trigger_frame_selected: bool,
    pub trigger_extrude: bool,
    pub trigger_bevel: bool,
    pub trigger_split_quad: bool,
    pub trigger_poke_face: bool,
    pub trigger_loop_cut: bool,
    pub trigger_connect_vertices: bool,
    pub trigger_bevel_edge: bool,
    pub trigger_split_edge: bool,
    pub trigger_dissolve_edge: bool,
    pub trigger_planar_uv: bool,
    pub trigger_box_uv: bool,
    pub trigger_cylindrical_uv: bool,
    pub trigger_spherical_uv: bool,
    pub trigger_unwrap_seams: bool,
    pub trigger_smart_uv_project: bool,
    pub trigger_pack_uv_islands: bool,
    pub trigger_pack_uv_udim: bool,
    pub trigger_rotate_uv_cw: bool,
    pub trigger_rotate_uv_ccw: bool,
    pub trigger_flip_uv_h: bool,
    pub trigger_flip_uv_v: bool,
    pub trigger_scale_uv: Option<f32>,
    pub trigger_relax_uvs: bool,
    pub trigger_mark_seam: bool,
    pub trigger_clear_seam: bool,
    pub trigger_clear_all_seams: bool,
    pub trigger_parent: bool,
    pub trigger_unparent: bool,
    pub trigger_select_all: bool,
    pub trigger_deselect_all: bool,
    pub trigger_invert_selection: bool,
    pub trigger_grow_selection: bool,
    pub trigger_shrink_selection: bool,
    pub trigger_edge_loop: bool,
    pub trigger_edge_ring: bool,
    pub trigger_undo: bool,
    pub trigger_redo: bool,
    pub export_plmb: bool,
    pub export_plmb_as: bool,
    pub trigger_open_plmb: bool,
    pub trigger_import_dialog: bool,
    pub export_obj: bool,
    pub export_gltf: bool,
    pub export_glb: bool,
    pub export_abc: bool,
    pub export_usda: bool,
    pub export_stl: bool,
    pub export_3mf: bool,
    pub export_ply: bool,
    pub export_step: bool,
    pub export_iges: bool,
    pub export_step_assembly: bool,
    pub export_iges_assembly: bool,
    pub export_subd_nurbs_step: bool,
    pub export_usd: bool,
    pub export_fbx: bool,
    pub import_fbx: bool,
    pub export_alembic: bool,
    pub export_gcode: bool,
    pub import_usd: bool,
    pub import_plmb_bytes: Option<Vec<u8>>,
    pub import_obj_text: Option<String>,
    pub import_gltf_text: Option<String>,
    pub import_stl_bytes: Option<Vec<u8>>,
    pub import_ply_bytes: Option<Vec<u8>>,
    pub trigger_load_custom_matcap: bool,
}

pub fn execute_ui_actions(state: &mut AppState, mut actions: UiActions) {
    if actions.trigger_load_custom_matcap {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("MatCap Image", &["png", "jpg", "jpeg", "webp"])
            .pick_file()
        {
            if let Ok(img) = image::open(&path) {
                let rgba = img.to_rgba8();
                let (_mc_tex, mc_view) = state.renderer.create_texture_from_rgba(
                    rgba.width(),
                    rgba.height(),
                    &rgba,
                    "Custom MatCap",
                );
                let (_nt, norm_view) = state.renderer.create_texture_from_rgba(
                    1,
                    1,
                    &[128, 128, 255, 255],
                    "Flat Normal",
                );
                let (_rt, rm_view) = state.renderer.create_texture_from_rgba(
                    1,
                    1,
                    &[255, 255, 255, 255],
                    "White RM",
                );
                let bg = state.renderer.create_pbr_texture_bind_group(
                    &mc_view,
                    &norm_view,
                    &rm_view,
                );
                state.custom_matcap_bind_group = Some(bg);
                state.viewport_shading = render_viewport::ViewportShadingMode::MatCapCustom;
                state.set_status_message(format!("Loaded custom MatCap: {}", path.display()));
            } else {
                state.set_status_message("Failed to decode MatCap image");
            }
        }
    }
    spawning::handle_spawning(state, &mut actions);
    modifiers::handle_modifiers(state, &mut actions);
    modeling::handle_modeling(state, &mut actions);
    materials_and_groups::handle_materials_and_groups(state, &mut actions);
    uv_ops::handle_uv_ops(state, &mut actions);
    io_ops::handle_io_ops(state, &mut actions);
    selection::handle_selection(state, &mut actions);
    scene_ops::handle_scene_ops(state, &mut actions);
}
