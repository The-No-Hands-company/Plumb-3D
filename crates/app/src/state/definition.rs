use crate::types::*;
use core_math::{Transform, Vec3};
use geo_kernel::{
    BrushDynamics, BrushFalloff, BrushPresetCatalog, CutPoint, EdgeKey, FaceKey, FaceSetRegistry,
    FfdCage, LazyMouse, ClothSculptSettings, Mesh, MirrorAxis, NgonMethod, NoiseDisplaceSettings,
    PolyPaintSettings, PoseBrush, QuadMethod, SculptHistory, SculptMorphTargetStack,
    StrokeMirrorSettings, RadialSymmetry, SculptLayerStack, SculptSettings, StrokeJitterSettings,
    StrokeMode, SymmetrizeDirection, VertexKey,
};
use graph_engine::{
    AnimationManager, ConstraintStack, HistoryManager, NodeId, SceneGraph,
};
use render_viewport::{
    DofSettings, GizmoAxis, GpuMesh, HairViewportSettings, IblProbeSettings, SsaoSettings,
    SsrSettings, TonemappingMode, TransformGizmo, ViewportBloomSettings, ViewportCamera,
    ViewportRenderer, ViewportShadingMode,
};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Instant;
use winit::window::Window;

use super::types::*;

pub struct AppState {
    pub depth_view: wgpu::TextureView,
    pub depth_texture: wgpu::Texture,
    pub surface: wgpu::Surface<'static>,
    pub surface_config: wgpu::SurfaceConfiguration,
    pub queue: Arc<wgpu::Queue>,
    pub device: Arc<wgpu::Device>,

    // Viewport Renderer & Camera
    pub renderer: ViewportRenderer,
    pub camera: ViewportCamera,
    pub active_camera_node: Option<NodeId>,
    pub lock_camera_to_view: bool,
    pub gpu_mesh_cache: HashMap<NodeId, GpuMesh>,
    pub gpu_texture_bind_groups: HashMap<u64, wgpu::BindGroup>,
    pub custom_matcap_bind_group: Option<wgpu::BindGroup>,
    // 3D Gaussian Radiance Splatting
    pub gaussian_pipeline: Option<render_viewport::GaussianPipeline>,
    pub active_gaussian_cloud: Option<render_viewport::GpuGaussianCloud>,
    pub show_gaussian_splats: bool,
    pub gaussian_splat_scale: f32,
    pub gaussian_opacity_scale: f32,
    pub gaussian_depth_sort: bool,
    // GPU-Driven Meshlet Cluster Pipeline & Virtualized Geometry
    pub meshlet_pipeline: Option<render_viewport::MeshletPipeline>,
    pub hybrid_sdf_pass: Option<render_viewport::HybridSdfPass>,
    pub rendered_blit_pass: Option<render_viewport::RenderedBlitPass>,
    pub gpu_pathtracer_pass: Option<crate::render::gpu_pt_pass::GpuPathTracerPass>,
    pub pathtracer_delegate: render_pathtracer::PathTracerDelegate,
    pub cpu_pathtracer_worker: crate::render::cpu_pt_worker::CpuPathTracerWorker,
    pub frame_scratchpad: crate::render::scratchpad::RenderFrameScratchpad,
    pub live_rendered_samples: u32,
    pub live_rendered_backend: &'static str,
    pub meshlet_cache: HashMap<NodeId, render_viewport::GpuMeshletMesh>,
    pub meshlet_dag_cache: HashMap<NodeId, geo_kernel::MeshletDag>,
    pub enable_meshlet_pipeline: bool,
    pub meshlet_frustum_culling: bool,
    pub meshlet_cone_culling: bool,
    pub meshlet_visualize_clusters: bool,
    pub meshlet_color_mode: u32,
    pub meshlet_target_error_px: f32,
    pub meshlet_max_levels: usize,
    pub meshlet_telemetry: render_viewport::MeshletTelemetry,
    // 3D Transform Gizmo
    pub gizmo: TransformGizmo,
    pub transform_orientation: TransformOrientation,
    pub hovered_gizmo_axis: Option<GizmoAxis>,
    pub active_gizmo_axis: Option<GizmoAxis>,
    pub drag_start_transform: Option<Transform>,
    // Scene & Selection
    pub scene: SceneGraph,
    pub selected_node: Option<NodeId>,
    pub selected_nodes: HashSet<NodeId>,
    pub previous_selected_node: Option<NodeId>,
    pub selected_vertices: HashSet<VertexKey>,
    pub selected_edges: HashSet<EdgeKey>,
    pub selected_faces: HashSet<FaceKey>,
    pub interaction_mode: InteractionMode,
    pub sub_element_level: SubElementLevel,
    pub shift_pressed: bool,
    pub ctrl_pressed: bool,
    pub alt_pressed: bool,

    // Proportional Editing (Soft Selection)
    pub proportional_editing: bool,
    pub proportional_radius: f32,

    // Selection Tools (Box 'B', Lasso 'Alt+B', Circle/Paint 'C')
    pub is_box_selecting: bool,
    pub box_select_start: Option<(f32, f32)>,
    pub box_select_current: Option<(f32, f32)>,
    pub selection_tool_mode: SelectionToolMode,
    pub lasso_points: Vec<(f32, f32)>,
    pub circle_select_radius: f32,

    // Snapping (Blender Shift+Tab / Grid, Vertex, Edge, Face) & Live Surface Retopo
    pub snap_enabled: bool,
    pub snap_target: SnapTarget,
    pub snap_to_grid: bool,
    pub grid_snap_size: f32,
    pub snap_angle: bool,
    pub angle_snap_degrees: f32,
    pub snap_distance_threshold: f32,
    pub live_surface_snap: bool,
    pub live_surface_offset: f32,
    pub last_snap_hit: Option<(Vec3, &'static str)>,

    // Interactive Knife Tool (Blender 'K' / Maya Multi-Cut)
    pub knife_active: bool,
    pub knife_points: Vec<(CutPoint, Vec3, FaceKey)>,
    pub knife_hovered_hit: Option<(CutPoint, Vec3, FaceKey)>,

    // Interactive Loop Cut Modal (Blender Ctrl+R / Maya Insert Edge Loop)
    pub loop_cut_active: bool,
    pub loop_cut_sliding: bool,
    pub loop_cut_hovered_edge: Option<EdgeKey>,
    pub loop_cut_factor: f32,
    pub loop_cut_num_cuts: usize,
    pub loop_cut_mouse_start_x: f64,

    // Interactive Extrude Modal (Blender 'E' / Maya Extrude)
    pub extrude_modal_active: bool,
    pub extrude_modal_start_mouse: (f64, f64),
    pub extrude_modal_distance: f32,
    pub extrude_modal_faces: Vec<FaceKey>,
    pub extrude_modal_axis_constraint: Option<GizmoAxis>,
    pub push_pull_tool: bool,
    pub push_pull_modal_active: bool,
    pub push_pull_modal_start_mouse: (f64, f64),
    pub push_pull_modal_distance: f32,
    pub push_pull_modal_face: Option<FaceKey>,
    pub pie_menu_active: bool,
    pub pie_menu_center: (f64, f64),
    pub pie_menu_hovered_slice: Option<usize>,

    // Interactive Bevel Modal (Blender Ctrl+B / Maya Bevel)
    pub bevel_modal_active: bool,
    pub bevel_modal_start_mouse: (f64, f64),
    pub bevel_modal_width: f32,
    pub bevel_modal_segments: usize,
    pub bevel_modal_edges: Vec<EdgeKey>,
    pub bevel_modal_faces: Vec<FaceKey>,

    // Interactive Inset Modal (Blender 'I' / Maya Inset)
    pub inset_modal_active: bool,
    pub inset_modal_start_mouse: (f64, f64),
    pub inset_modal_factor: f32,
    pub inset_modal_thickness: f32,
    pub inset_modal_initial_radius: f32,
    pub inset_modal_individual: bool,
    pub inset_modal_depth: f32,
    pub inset_modal_faces: Vec<FaceKey>,
    pub modal_numeric_buffer: String,
    pub last_operator: Option<LastOperatorInfo>,
    pub show_last_operator_panel: bool,

    // Interactive Edge Crease Modal (Blender Shift+E / Maya Crease)
    pub edge_crease_modal_active: bool,
    pub edge_crease_modal_weight: f32,
    pub edge_crease_modal_start_mouse: (f64, f64),
    pub edge_crease_modal_edges: Vec<EdgeKey>,
    pub edge_crease_modal_original_weights: Vec<(EdgeKey, f32)>,

    // Interactive Vertex Crease Modal (Blender Shift+V / OpenSubdiv Semi-Sharp Corners)
    pub vertex_crease_modal_active: bool,
    pub vertex_crease_modal_weight: f32,
    pub vertex_crease_modal_start_mouse: (f64, f64),
    pub vertex_crease_modal_vertices: Vec<VertexKey>,
    pub vertex_crease_modal_original_weights: Vec<(VertexKey, f32)>,

    // UV Editor Window & Tools (Blender / Maya Style), Cutter & Kitbash Modals
    pub show_uv_editor: bool,
    pub smart_uv_angle_threshold: f32,
    pub smart_uv_margin: f32,
    pub uv_show_distortion: bool,
    pub uv_seam_cut_mode: bool,
    pub uv_pin_mode: bool,
    pub uv_live_relax: bool,
    pub cutter_modal: Option<crate::modals::cutter::CutterModalState>,
    pub kitbash_modal: Option<crate::modals::kitbash::KitbashModalState>,

    // Viewport Shelves & Sidebars
    pub show_outliner: bool,
    pub show_inspector: bool,
    pub show_left_toolbar: bool,
    pub show_status_bar: bool,
    pub outliner_side: PanelSide,
    pub inspector_side: PanelSide,
    pub show_history_window: bool,
    pub outliner_tab: usize,

    // RMB Context Menu (Blender / Maya / Plasticity Style)
    pub show_context_menu: bool,
    pub context_menu_pos: Option<(f32, f32)>,

    // In-Software Help Manual & Shortcuts Reference (F1)
    pub show_help_dialog: bool,
    pub help_dialog_tab: usize,
    pub selected_tutorial: usize,
    pub help_search_query: String,
    // Visual Geometry Nodes (Blender Geo Nodes / Unreal Blueprints)
    pub geo_node_graph: geo_nodes::GeoNodeGraph,
    pub node_canvas_state: crate::ui::node_editor::NodeCanvasState,
    pub show_node_editor: bool,
    pub shader_node_graph: graph_engine::ShaderNodeGraph,
    pub shader_editor_state: crate::ui::shader_editor::ShaderEditorState,
    pub show_shader_editor: bool,
    pub compositor_graph: graph_engine::CompositorGraph,
    pub show_compositor: bool,
    pub docking_state: crate::ui::docking::AppDockState,
    // Embedded Rhai Scripting Engine & Console
    pub script_console_state: crate::scripting::ScriptConsoleState,
    pub show_script_console: bool,
    // PBR Texture Map Baker
    pub bake_state: crate::ui::bake_dialog::BakeDialogState,
    // 3D Printing & CAD Quality Inspector
    pub print_inspector: crate::ui::print_inspector::PrintInspectorState,
    // Sculpt Mode Settings & Stroke State
    pub sculpt_settings: SculptSettings,
    pub is_sculpting: bool,
    pub sculpt_stroke_start_mesh: Option<Mesh>,
    pub last_sculpt_hit: Option<(Vec3, Vec3)>,
    pub sculpt_symmetry_x: bool,
    pub sculpt_symmetry_y: bool,
    pub sculpt_symmetry_z: bool,
    pub dyntopo: geo_kernel::DyntopoSettings,
    pub sculpt_layers: SculptLayerStack,
    pub face_sets: FaceSetRegistry,
    pub radial_symmetry: RadialSymmetry,
    pub stroke_mode: StrokeMode,
    pub sculpt_voxel_size: f32,
    pub sculpt_retopo_quads: usize,
    pub sculpt_decimate_ratio: f32,
    pub sculpt_multires_level: usize,
    pub sculpt_multires_levels: Vec<Mesh>,
    pub sculpt_multires_base_levels: Vec<Mesh>,
    pub sculpt_radial_hud_active: bool,
    pub sculpt_radial_hud_pos: (f64, f64),
    pub sculpt_lazy_mouse: LazyMouse,
    pub last_sculpt_dab_world: Option<Vec3>,
    pub sculpt_stencil_enabled: bool,
    pub sculpt_stencil_alpha: geo_kernel::BrushAlphaTexture,
    pub sculpt_stencil_pos: (f32, f32),
    pub sculpt_stencil_scale: f32,
    pub sculpt_stencil_angle: f32,
    pub sculpt_stencil_opacity: f32,
    pub sculpt_show_facesets: bool,

    // v2.5.0: Morph Targets, Pose Brush, FFD Cage, Brush Dynamics
    pub morph_targets: SculptMorphTargetStack,
    pub shape_key_mode: crate::types::ShapeKeyMode,
    pub shape_key_rename: Option<(u64, String)>,
    pub sculpt_morph_hud_active: bool,
    pub pose_brush: PoseBrush,
    pub sculpt_pose_active: bool,
    pub sculpt_ffd_cage: Option<FfdCage>,
    pub brush_dynamics: BrushDynamics,
    pub active_vdm_preset: geo_kernel::VdmPreset,
    pub corner_table_sculpts: HashMap<NodeId, geo_kernel::CornerTable>,
    pub corner_table_dirty_ranges: HashMap<NodeId, (usize, usize)>,
    pub sculpt_multires_compact: geo_kernel::CompactMultiresStack,
    pub sculpt_bvh_cache: HashMap<NodeId, (usize, usize, geo_kernel::MeshBvh)>,
    pub sculpt_transpose_active: bool,
    pub stylus_pressure: f32,
    pub stylus_pressure_active: bool,
    // v2.6.0 — Polypaint, Mask Ops, Sculpt History
    pub polypaint_active: bool,
    pub polypaint_settings: PolyPaintSettings,
    pub sculpt_mask_ops_hud_active: bool,
    pub sculpt_history: SculptHistory,
    // v2.7.0 — Noise, Crease, Deform, Symmetrize
    pub sculpt_deform_hud_active: bool,
    pub noise_displace_settings: NoiseDisplaceSettings,
    // v2.8.0 — Stroke Mirror, Curvature Brushes, Mesh Project
    pub sculpt_symmetry_hud_active: bool,
    pub stroke_mirror: StrokeMirrorSettings,
    // v2.9.0 — Grab Brush, Alpha Stamp, Smooth Region
    pub sculpt_alpha_hud_active: bool,
    pub alpha_stamp_kind: String,
    pub alpha_stamp_size: u32,
    pub alpha_stamp_strength: f32,
    // v2.10.0 — Cloth Brush, Cavity Mask, Snake Hook
    pub sculpt_cloth_hud_active: bool,
    pub cloth_settings: ClothSculptSettings,
    // v2.11.0 — Geodesic Mask, Topo Smooth, Analytics
    pub sculpt_analytics_hud_active: bool,
    pub geodesic_max_dist: f32,
    pub geodesic_strength: f32,
    pub geodesic_ring: u32,
    pub topo_smooth_iterations: u32,
    // v2.12.0 — Voxel Remesh, Trim/Fill Brush, Edge Loop Select
    pub sculpt_topology_hud_active: bool,
    pub voxel_remesh_resolution: u32,
    // v2.13.0 — Mesh Weld, Polypaint Tools, Stroke Jitter
    pub sculpt_polish_hud_active: bool,
    pub weld_threshold: f32,
    pub stroke_jitter: StrokeJitterSettings,
    pub lazy_mouse_lag: f32,
    // v2.14.0 — Height Map, Brush Presets, Crease Weight Editor
    pub sculpt_presets_hud_active: bool,
    pub brush_presets: BrushPresetCatalog,
    pub height_map_resolution: usize,
    pub height_map_amplitude: f32,
    pub crease_threshold: f32,
    // v2.15.0 — Sculpt Layers HUD, UV Island Mask, Boundary Ops
    pub sculpt_layers_hud_active: bool,
    pub uv_mask_u0: f32,
    pub uv_mask_v0: f32,
    pub uv_mask_u1: f32,
    pub uv_mask_v1: f32,
    pub uv_mask_strength: f32,

    // v2.18.0 — Bake / Clip / Project HUD
    pub sculpt_bake_hud_active: bool,
    pub clip_plane_d: f32,
    pub clip_brush_radius: f32,
    pub clip_brush_strength: f32,
    pub ao_ray_count: u32,
    pub ao_strength: f32,
    pub project_search_radius: f32,
    pub project_strength: f32,

    // v2.24.0 — Turntable + Path Deform + IMM Library HUD
    pub sculpt_imm_hud_active: bool,
    pub turntable_frame_count: u32,
    pub turntable_width: u32,
    pub turntable_elevation_deg: f32,
    pub path_deform_strength: f32,
    pub path_deform_twist_deg: f32,
    pub path_deform_scale_to_path: bool,
    pub imm_shape_idx: usize,
    pub imm_scale: f32,
    pub imm_subdivisions: u32,

    // v2.23.0 — Stencil Mask + UV Seam Tools + Polypaint Projection HUD
    pub sculpt_stencil_hud_active: bool,
    pub stencil_projection_idx: usize,
    pub stencil_blend_idx: usize,
    pub stencil_strength: f32,
    pub stencil_invert: bool,
    pub uv_seam_angle: f32,
    pub paint_proj_idx: usize,
    pub paint_proj_strength: f32,
    pub paint_proj_mask_threshold: f32,

    // v2.25.0 — Fiber Mesh + Volume Displace + ZRemesh Guides HUD
    pub sculpt_fiber_hud_active: bool,
    pub fiber_length: f32,
    pub fiber_width: f32,
    pub fiber_taper: f32,
    pub fiber_segments: u32,
    pub fiber_gravity: f32,
    pub fiber_curl: f32,
    pub fiber_density: f32,
    pub volume_noise_idx: usize,
    pub volume_displace_freq: f32,
    pub volume_displace_amp: f32,
    pub volume_displace_octaves: u32,
    pub volume_displace_strength: f32,
    pub guide_influence_radius: f32,
    pub guide_mode_idx: usize,
    pub guide_weight: f32,

    // v2.26.0 — Mesh Warp, UV Atlas Packer, Pose Space Deformation
    pub sculpt_warp_hud_active: bool,
    pub warp_strength: f32,
    pub warp_radius: f32,
    pub warp_mask_threshold: f32,
    pub atlas_padding: f32,
    pub atlas_allow_rotation: bool,
    pub atlas_resolution: u32,
    pub psd_strength: f32,
    pub psd_radius_deg: f32,
    pub psd_drive_pose_count: usize,

    // v2.27.0 — Cage Deform, Mesh Decal, Edge Flow
    pub sculpt_cage_hud_active: bool,
    pub cage_deform_strength: f32,
    pub decal_scale: f32,
    pub decal_depth: f32,
    pub decal_segments: u32,
    pub edge_flow_strength: f32,
    pub edge_flow_relax_iters: u32,

    // v2.28.0 — Mesh Bisect, Smoothing Groups, Proximity Weld
    pub sculpt_bisect_hud_active: bool,
    pub bisect_fill_cap: bool,
    pub bisect_keep_positive: bool,
    pub smooth_group_angle: f32,
    pub proximity_weld_threshold: f32,
    pub weld_preserve_seams: bool,

    // v2.29.0 — Mesh Slice, ArrayMesh, Ridge Sharpen & Auto-Crease
    pub sculpt_slice_array_hud_active: bool,
    pub slice_split_groups: bool,
    pub array_mode_idx: usize,
    pub array_count: usize,
    pub array_offset_x: f32,
    pub array_radial_radius: f32,
    pub array_scale_step: f32,
    pub ridge_sharpen_strength: f32,
    pub ridge_angle_threshold_deg: f32,

    // v2.30.0 — Solidify Shell, Non-Linear Deformers, Shrinkwrap Conform
    pub sculpt_solidify_deform_hud_active: bool,
    pub solidify_thickness: f32,
    pub solidify_bias: f32,
    pub solidify_fill_rim: bool,
    pub nonlinear_deform_kind_idx: usize,
    pub nonlinear_deform_axis_idx: usize,
    pub nonlinear_deform_amount: f32,
    pub shrinkwrap_strength: f32,
    pub shrinkwrap_offset: f32,

    // v2.31.0 — Panel Loops, Polypaint Curvature Baker, Mirror & Weld
    pub sculpt_panel_paint_hud_active: bool,
    pub panel_loop_thickness: f32,
    pub panel_loop_bevel_inset: f32,
    pub polypaint_curv_contrast: f32,
    pub mirror_weld_axis_idx: usize,
    pub mirror_weld_keep_pos: bool,

    // v2.32.0 — Poke Faces, Mask Blur/Sharpen/Grow, Wall Thickness
    pub sculpt_poke_mask_hud_active: bool,
    pub poke_offset: f32,
    pub mask_filter_iters: usize,
    pub mask_filter_strength: f32,
    pub wall_min_threshold: f32,

    // v2.33.0 — UV Smooth, Attribute Transfer, Flat Hard-Surface Subdivide
    pub sculpt_uv_transfer_hud_active: bool,
    pub uv_smooth_iters: usize,
    pub uv_smooth_strength: f32,
    pub uv_smooth_pin_borders: bool,
    pub transfer_polypaint: bool,
    pub transfer_mask: bool,

    // v2.34.0 — Auto-Polygroups, Vertex AO Mask, Align & Ground-Snap
    pub sculpt_polygroups_ao_hud_active: bool,
    pub vertex_ao_samples: usize,
    pub vertex_ao_max_dist: f32,
    pub vertex_ao_to_mask: bool,
    pub vertex_ao_to_paint: bool,

    // v2.35.0 — Face Inset, Surface Jitter, Polygroup Delete/Isolate
    pub sculpt_inset_jitter_hud_active: bool,
    pub face_inset_ratio: f32,
    pub face_inset_depth: f32,
    pub surface_jitter_amp: f32,
    pub surface_jitter_freq: f32,
    pub polygroup_filter_id: u32,

    // v2.22.0 — Stroke Path + Gradient Mask + Pivot HUD
    pub sculpt_stroke_hud_active: bool,
    pub stroke_path_spacing: f32,
    pub stroke_path_warp: bool,
    pub gradient_blend_idx: usize,
    pub gradient_invert: bool,
    pub gradient_radius: f32,
    pub gradient_exponent: f32,
    pub pivot_mode_idx: usize,

    // v2.21.0 — Bake HUD (DynaMesh + Brush Curve + Texture Bake)
    pub dynamesher_resolution: u32,
    pub dynamesher_strength: f32,
    pub brush_curve_preset_idx: usize,
    pub bake_channel_idx: usize,
    pub bake_width: u32,
    pub bake_ao_rays: u32,

    // v2.20.0 — Retopo HUD (Loose Parts + Tris-to-Quads)
    pub sculpt_retopo_hud_active: bool,
    pub tris_to_quads_max_angle: f32,
    pub tris_to_quads_crease_threshold: f32,
    pub edge_flip_target_valence: u32,
    pub loose_part_min_faces: usize,

    // v2.19.0 — Extract, Noise Maker, Insert Mesh HUD
    pub sculpt_extract_hud_active: bool,
    pub extract_threshold: f32,
    pub extract_offset: f32,
    pub extract_shell_thickness: f32,
    pub noise_maker_scale: f32,
    pub noise_maker_strength: f32,
    pub noise_maker_octaves: u32,
    pub noise_maker_roughness: f32,
    pub noise_maker_seed: u32,
    pub insert_mesh_scale: f32,
    pub insert_mesh_twist: f32,
    pub insert_mesh_normal_offset: f32,

    // v2.17.0 — Perf & LOD HUD
    pub sculpt_perf_hud_active: bool,
    pub deferred_normals_enabled: bool,
    pub deferred_normals_radius_scale: f32,
    pub spatial_hash_cell_size: f32,
    pub simplify_target_ratio: f32,
    pub lod_levels: Vec<geo_kernel::Mesh>,

    // v2.16.0 — Repair & Dynamics HUD
    pub sculpt_repair_hud_active: bool,
    pub normal_smooth_iterations: u32,
    pub repair_min_area: f32,
    pub dynamics_strength: f32,
    pub dynamics_radius: f32,

    // Custom Object Colors (Albedo Tint)
    pub object_colors: HashMap<NodeId, [f32; 3]>,
    pub object_materials: HashMap<NodeId, [f32; 4]>,
    pub active_material_slot: usize,

    // History (Undo / Redo)
    pub history: HistoryManager,

    // Viewport Options & Live Path Tracer
    pub show_grid: bool,
    pub show_wireframe: bool,
    pub select_through: bool,
    pub show_mesh_diagnostics: bool,
    pub show_subd_cage: bool,
    pub on_cage_subd: bool,
    pub show_curvature_combs: bool,
    pub curvature_comb_scale: f32,
    pub curvature_comb_density: usize,
    pub optimal_display: bool,
    pub flat_shading: bool,
    pub viewport_shading: ViewportShadingMode,
    pub viewport_lighting: render_viewport::ViewportLightingMode,
    pub show_viewport_hud: bool,
    pub show_face_normals: bool,
    pub show_vertex_normals: bool,
    pub normal_display_length: f32,
    pub exposure: f32,
    pub tonemapping: TonemappingMode,
    pub show_cavity: bool,
    pub cavity_intensity: f32,
    pub ssr: SsrSettings,
    pub ssao: SsaoSettings,
    pub viewport_bloom: ViewportBloomSettings,
    pub ibl_probe: IblProbeSettings,
    pub hair_viewport: HairViewportSettings,
    /// Per-app UI frame callback; defaults to `crate::ui::draw_ui` and can be overridden by app crates.
    pub ui_drawer: fn(&mut AppState),
    /// Per-app keyboard shortcut hook invoked before shared selection/modeling shortcuts.
    pub key_handler: fn(&mut AppState, winit::keyboard::KeyCode) -> bool,
    /// When true, sculpt strokes mutate a sparse VDB level-set grid and re-extract the isosurface.
    pub vdb_sculpt_enabled: bool,
    /// World-space voxel size for Live VDB Volumetric Clay mode.
    pub vdb_voxel_size: f32,
    /// Cached sparse VDB level-set grids keyed by scene node ID.
    pub vdb_sculpt_grids: HashMap<NodeId, geo_kernel::openvdb::VdbGrid>,
    pub vdb_isosurface_caches: HashMap<NodeId, geo_kernel::openvdb::VdbIsosurfaceCache>,
    /// True when VDB voxels were modified during a stroke and await surface extraction.
    pub vdb_dirty: bool,
    /// Last timestamp when `VdbGrid::extract_isosurface` ran during an active stroke.
    pub last_vdb_extract_time: Instant,
    /// Associative links from extruded/revolved solid NodeId back to their source CAD Sketch NodeId.
    pub sketch_solid_links: HashMap<NodeId, SketchSolidLink>,
    /// Active modal viewport edit handle (Bevel / Inset / Solidify) with live preview.
    pub modal_edit: Option<ModalEditState>,
    /// Active precision numeric transform input (`G/R/S` + axis + digits).
    pub numeric_transform: Option<NumericTransformState>,
    /// Global CAD display & numeric input unit (`M`, `Cm`, `Mm`, `In`).
    pub scene_unit: geo_kernel::UnitType,
    /// 2-Point viewport measure / caliper tape state.
    pub measure_tool: MeasureToolState,
    /// Live CAD section-cut cross-section inspection state.
    pub section_cut: SectionCutState,
    pub dof: DofSettings,
    pub live_pathtracer_buffer: Option<render_pathtracer::RenderBuffer>,
    pub live_pathtracer_scene: Option<render_pathtracer::PathTracerScene>,
    pub live_pathtracer_camera: Option<render_pathtracer::PathtracerCamera>,
    pub live_pathtracer_last_eye_target: (Vec3, Vec3),
    pub live_pathtracer_max_samples: u32,
    pub live_pathtracer_tex_handle: Option<egui::TextureHandle>,

    // Mouse Interaction for Viewport
    pub last_mouse_pos: Option<(f64, f64)>,
    pub last_click_instant: Option<std::time::Instant>,
    pub last_click_pos: Option<(f64, f64)>,
    pub mouse_drag_distance: f32,
    pub is_orbiting: bool,
    pub is_panning: bool,

    // Direct modeling parameters
    pub extrude_distance: f32,
    pub bevel_offset: f32,
    pub bevel_inset: f32,
    pub loop_cut_ratio: f32,
    pub inset_factor: f32,
    pub inset_individual: bool,
    pub bisect_plane_axis: usize,
    pub bisect_clear_positive: bool,
    pub bisect_clear_negative: bool,
    pub bisect_fill_cut: bool,
    pub triangulate_quad_method: QuadMethod,
    pub triangulate_ngon_method: NgonMethod,
    pub triangulate_min_vertices: usize,
    pub vertex_bevel_offset: f32,
    pub wireframe_thickness: f32,
    pub edge_slide_factor: f32,
    pub auto_smooth_angle_degrees: f32,
    pub x_mirror_editing: bool,
    pub symmetrize_axis: MirrorAxis,
    pub symmetrize_direction: SymmetrizeDirection,
    pub spin_angle_degrees: f32,
    pub spin_steps: usize,
    pub clean_min_edge_len: f32,
    pub clean_min_area: f32,
    pub cap_holes_triangulate: bool,
    pub grid_fill_span_count: usize,

    // Animation & Keyframe Timeline (Maya / Blender Style)
    pub animation: AnimationManager,
    pub timeline_expanded: bool,
    pub timeline_mode: TimelineViewMode,
    pub show_nla: bool,
    pub audio_scrub_enabled: bool,
    pub fcurve_show_tx: bool,
    pub fcurve_show_ty: bool,
    pub fcurve_show_tz: bool,
    pub fcurve_show_sx: bool,
    pub fcurve_show_sy: bool,
    pub fcurve_show_sz: bool,
    pub fcurve_show_rot: bool,
    pub fcurve_val_min: f32,
    pub fcurve_val_max: f32,

    // Spline Curve Editing Mode (Maya / 3ds Max / Blender Style)
    pub selected_curve_knot: Option<usize>,
    pub selected_curve_handle: Option<CurveHandleSelection>,

    // Scene Constraints & Physics Dynamics (Maya / 3ds Max / Blender Style)
    pub constraints: ConstraintStack,
    pub physics: graph_engine::PhysicsWorld,
    pub physics_constraints: graph_engine::ConstraintRegistry,
    pub action_library: graph_engine::ActionLibrary,
    pub bone_dynamics: geo_kernel::BoneDynamicsController,
    pub light_groups: graph_engine::LightGroupRegistry,
    pub overlay_settings: render_viewport::OverlaySettings,
    pub ocean_settings: geo_kernel::OceanSettings,
    pub ocean_state: Option<geo_kernel::OceanState>,
    pub gp_registry: graph_engine::GpRegistry,
    pub gp_draw_mode: bool,
    pub gp_active_stroke: Option<graph_engine::GpStroke>,
    pub pose_library: graph_engine::PoseLibrary,
    pub pose_blend_factor: f32,
    pub pose_blend_target: String,
    pub physics_sub_tab: crate::ui::inspector::PhysicsSubTab,
    pub particle_system: graph_engine::ParticleSystem,
    pub color_management: render_pathtracer::ColorManagementSettings,
    pub scene_properties: graph_engine::SceneProperties,
    pub output_properties: graph_engine::OutputProperties,
    pub fluid_viscosity: f32,
    pub fluid_rest_density: f32,
    pub fluid_grid_step: f32,
    pub active_fluid_sim: Option<geo_kernel::SphFluidSimulator>,
    pub active_cloth_sim: Option<geo_kernel::XpbdClothSimulator>,
    pub cloth_compliance: f32,
    pub cloth_wind: core_math::Vec3,
    pub cloth_turbulence: f32,
    pub cloth_pin_group: Option<String>,
    pub cable_slack: f32,
    pub cable_radius: f32,
    pub quadriflow_target_quads: usize,
    pub quadriflow_sharp: bool,
    pub quadriflow_crease_deg: f32,
    pub field_remesh_edge_len: f32,
    pub field_remesh_curvature_influence: f32,
    pub groom_brush: geo_kernel::GroomBrush,
    pub groom_radius: f32,
    pub groom_strength: f32,
    pub vdb_density: f32,
    pub vdb_cloud_radius: f32,
    pub vdb_iso_level: f32,
    pub motion_stick: core_math::Vec2,
    pub motion_sprint: bool,

    // Vertex Group & Weight Painting Mode (Blender / Maya Style)
    pub vertex_group_weight: f32,
    pub new_vg_name: String,
    pub active_vertex_group: Option<String>,
    pub weight_brush_radius: f32,
    pub weight_brush_strength: f32,
    pub weight_brush_target: f32,
    pub weight_brush_falloff: BrushFalloff,
    pub is_weight_painting: bool,
    pub weight_paint_tool: WeightPaintTool,
    pub weight_gradient_start: Option<Vec3>,
    pub weight_gradient_end: Option<Vec3>,
    pub weight_gradient_start_w: f32,
    pub weight_gradient_end_w: f32,
    pub weight_paint_stroke_start_mesh: Option<Mesh>,

    // Vertex Color & Texture Painting Mode
    pub vertex_paint_color: [f32; 4],
    pub vertex_paint_radius: f32,
    pub vertex_paint_strength: f32,
    pub vertex_paint_falloff: BrushFalloff,
    pub is_vertex_painting: bool,
    pub texture_paint_brush: geo_kernel::TexturePaintBrush,
    pub is_texture_painting: bool,
    pub paint_textures: HashMap<NodeId, geo_kernel::PaintTexture>,

    // 3D Measurement Tool (Maya Distance / Blender Measure) & Face-Aligned Workplane
    pub measure_mode: bool,
    pub measure_points: Vec<Vec3>,
    pub workplane: core_math::Workplane,

    // CNC Machining & CAM Toolpath Visualizer
    pub cam_toolpath: Option<geo_kernel::CncToolpath>,
    pub show_cam_toolpath: bool,

    // Mold & Die Tooling Diagnostics & Viewport Heatmap
    pub draft_report: Option<geo_kernel::DraftAnalysisReport>,
    pub show_draft_heatmap: bool,
    pub draft_node_id: Option<graph_engine::NodeId>,

    // CAD Kinematic Assembly Mates & Exploded View Visualizer
    pub active_mates: Vec<(
        graph_engine::NodeId,
        graph_engine::NodeId,
        geo_kernel::KinematicMate,
    )>,
    pub show_mate_connectors: bool,
    pub exploded_trails: Vec<geo_kernel::ExplodedTrailLine>,
    pub show_exploded_trails: bool,

    // Sheet Metal CNC Flat Pattern Preview Visualizer
    pub flat_pattern: Option<geo_kernel::FlatPattern>,
    pub show_flat_pattern: bool,

    // 2D Technical Engineering Drawing Sheet Overlay
    pub active_drawing_sheet: Option<geo_kernel::DrawingSheet>,
    pub show_drawing_sheet: bool,

    // FEA Structural Stress & Von Mises False-Color Viewport Heatmap
    pub fea_report: Option<geo_kernel::FeaReport>,
    pub show_fea_heatmap: bool,
    pub fea_node_id: Option<graph_engine::NodeId>,

    // Interactive 3D Bézier Curve Pen Tool (Plasticity / Illustrator Pen)
    pub curve_pen_active: bool,
    pub curve_pen_points: Vec<geo_kernel::BezierPoint>,
    pub curve_pen_is_closed: bool,
    pub curve_pen_drag_origin: Option<Vec3>,
    // Surface-Snapped PolyBuild / Quad Draw Retopology Tool
    pub quad_draw_active: bool,
    pub quad_draw_points: Vec<Vec3>,
    // In-App 3D Grease Pencil Annotations
    pub grease_annotate_active: bool,
    pub grease_drawing: bool,
    pub grease_strokes: Vec<crate::types::GreaseAnnotationStroke>,
    pub grease_color: [u8; 4],
    pub grease_width: f32,
    // Interactive Viewport Turntable & Smooth Camera Bookmark Interpolation
    pub live_turntable_active: bool,
    pub live_turntable_speed: f32,
    pub camera_bookmark_target: Option<crate::types::CameraBookmark>,
    // Asset Library, Line Art, Motion Paths, Drivers & Light Linking
    pub asset_library: crate::ui::asset_library::AssetLibraryState,
    pub show_line_art: bool,
    pub show_motion_paths: bool,
    pub driver_registry: graph_engine::drivers::DriverRegistry,
    pub new_driver_draft: graph_engine::drivers::PropertyDriver,
    pub light_linking: graph_engine::light_linking::LightLinkingTable,

    // 2D Parametric CAD Constraint Sketcher
    pub sketch_active: bool,
    pub sketch_tool: SketchTool,
    pub sketch_in_progress_point: Option<core_math::Vec2>,
    pub sketch_extrude_depth: f32,
    pub editing_dimension: Option<(geo_kernel::ConstraintId, String)>,

    // Direct Edit Mode Operators
    pub shrink_fatten_offset: f32,
    pub relax_iterations: usize,
    pub relax_factor: f32,

    // Object Align Tool (Maya Align / 3ds Max Align Tool Alt+A)
    pub show_align_dialog: bool,
    pub align_pos_x: bool,
    pub align_pos_y: bool,
    pub align_pos_z: bool,
    pub align_pos_mode: AlignPosMode,
    pub align_rot_x: bool,
    pub align_rot_y: bool,
    pub align_rot_z: bool,
    pub align_scale_x: bool,
    pub align_scale_y: bool,
    pub align_scale_z: bool,

    // Outliner Search / Filtering
    pub outliner_filter: String,
    // Outliner inline rename
    pub outliner_renaming: Option<NodeId>,
    pub outliner_rename_buf: String,
    pub inspector_tab: InspectorTab,

    // Offline Production Path Tracer
    pub production_render: crate::ui::render_dialog::ProductionRenderState,

    // UI, Theming & UX Customization
    pub app_profile: AppProfile,
    pub show_pro_inspector_tabs: bool,
    pub show_csg_panel: bool,
    pub csg_tree: geo_kernel::CsgBrushTree,
    pub csg_target_node: Option<NodeId>,
    pub csg_selected_brush: Option<u64>,
    pub csg_dragging_brush: Option<u64>,
    pub csg_resizing_brush: bool,
    pub planar_draw_active: bool,
    pub planar_draw_face: Option<geo_kernel::FaceKey>,
    pub planar_draw_points: Vec<core_math::Vec3>,
    pub sdf_studio: crate::ui::overlays::sdf_studio_panel::SdfStudioState,
    pub voxel_studio: crate::ui::overlays::voxel_panel::VoxelStudioState,
    pub sketch_photo: crate::ui::overlays::sketch_photo_panel::SketchPhotoStudioState,
    pub current_theme: crate::ui::theme::ThemePreset,
    pub studio_domain: crate::ui::workspaces::StudioDomain,
    pub current_workspace: crate::ui::workspaces::WorkspaceTemplate,
    pub custom_workspaces: Vec<crate::ui::workspaces::CustomWorkspace>,
    pub workspace_store: crate::ui::workspace_storage::WorkspaceStore,
    pub command_palette: crate::ui::command_palette::CommandPaletteState,
    pub welcome_hub: crate::ui::welcome_hub::WelcomeHubState,
    pub preferences: crate::ui::preferences::PreferencesState,
    pub walkthrough: crate::ui::overlays::walkthrough::WalkthroughState,
    pub collab_session: graph_engine::CollabSession,
    pub show_collab_dialog: bool,
    pub collab_chat_input: String,
    pub xr_session: render_viewport::SpatialModelingSession,
    pub motion_matching: graph_engine::MotionMatchingController,
    pub egui_ctx: egui::Context,
    pub egui_state: egui_winit::State,
    pub egui_renderer: egui_wgpu::Renderer,
    pub project_file_path: Option<std::path::PathBuf>,
    pub autosave: crate::autosave::AutosaveManager,
    pub status_toast: Option<(String, Instant)>,

    // Viewport Reference Images, 3D Cursor, Pivot & Local View
    pub reference_images: Vec<crate::types::ReferenceImagePlane>,
    pub selected_reference_image: Option<u64>,
    pub next_reference_image_id: u64,
    pub reference_image_textures: HashMap<String, Arc<wgpu::BindGroup>>,
    pub isolated_hidden_nodes: Option<Vec<NodeId>>,
    pub cursor_3d: core_math::Vec3,
    pub transform_pivot_mode: crate::types::TransformPivotMode,
    /// Last clicked Edit-Mode element (pivot for `TransformPivotMode::ActiveElement`).
    pub active_sub_element: Option<crate::types::ActiveSubElement>,
    pub custom_orientations: Vec<crate::types::CustomOrientation>,
    pub active_custom_orientation: Option<usize>,
    pub quad_view: bool,
    pub camera_bookmarks: Vec<crate::types::CameraBookmark>,
    pub bmesh_blockout: crate::ui::overlays::bmesh_blockout::BMeshBlockoutState,

    // Timing
    pub last_frame_time: Instant,
    pub fps: f32,

    // Native Window handle MUST be dropped LAST so that WGPU surface/swapchain
    // teardown occurs while the native OS window and display connection are still valid.
    pub window: Arc<Window>,
}

impl Drop for AppState {
    fn drop(&mut self) {
        // Clear all GPU bind groups and mesh buffers before surface and device teardown
        self.gpu_texture_bind_groups.clear();
        self.reference_image_textures.clear();
        self.gpu_mesh_cache.clear();
    }
}

