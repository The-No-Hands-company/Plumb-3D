use crate::types::*;
use core_math::{Transform, Vec3};
use geo_kernel::{
    BrushDynamics, BrushFalloff, BrushPresetCatalog, CutPoint, EdgeKey, FaceKey, FaceSetRegistry,
    FfdCage, LazyMouse, ClothSculptSettings, Mesh, MirrorAxis, NgonMethod, NoiseDisplaceSettings,
    PolyPaintSettings, PoseBrush, Primitives, QuadMethod, SculptHistory, SculptMorphTargetStack,
    StrokeMirrorSettings, RadialSymmetry, SculptLayerStack, SculptSettings, StrokeJitterSettings,
    StrokeMode, SymmetrizeDirection, VertexKey,
};
use graph_engine::{
    AnimationManager, ConstraintStack, HistoryManager, NodeId, SceneGraph, SceneNode,
};
use render_viewport::{
    DofSettings, GizmoAxis, GpuMesh, SsrSettings, TonemappingMode, TransformGizmo, ViewportCamera,
    ViewportRenderer, ViewportShadingMode,
};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Instant;
use winit::window::Window;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SketchFeatureOp {
    Extrude,
    Revolve,
    Sweep { path_node_id: NodeId },
    Loft { other_sketch_id: NodeId },
}

#[derive(Debug, Clone, Copy)]
pub struct SketchSolidLink {
    pub sketch_id: NodeId,
    pub depth: f32,
    pub op: SketchFeatureOp,
}

#[derive(Debug, Clone)]
pub struct NumericTransformState {
    pub mode: render_viewport::GizmoMode,
    pub axis: Option<usize>,
    pub buffer: String,
}

#[derive(Debug, Clone, Default)]
pub struct MeasureToolState {
    pub active: bool,
    pub p0: Option<Vec3>,
    pub p1: Option<Vec3>,
}

#[derive(Debug, Clone, Default)]
pub struct SectionCutState {
    pub enabled: bool,
    pub axis: usize,
    pub offset: f32,
    pub cap_fill: bool,
    pub original_meshes: HashMap<NodeId, geo_kernel::Mesh>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModalEditKind {
    Bevel,
    Inset,
    Solidify,
    LoopCut,
    EdgeSlide,
}

#[derive(Debug, Clone)]
pub struct ModalEditState {
    pub kind: ModalEditKind,
    pub node_id: NodeId,
    pub old_mesh: geo_kernel::Mesh,
    pub amount: f32,
    pub segments: usize,
}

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
    pub gpu_texture_bind_groups: HashMap<String, wgpu::BindGroup>,
    // 3D Gaussian Radiance Splatting
    pub gaussian_pipeline: Option<render_viewport::GaussianPipeline>,
    pub active_gaussian_cloud: Option<render_viewport::GpuGaussianCloud>,
    pub show_gaussian_splats: bool,
    pub gaussian_splat_scale: f32,
    pub gaussian_opacity_scale: f32,
    pub gaussian_depth_sort: bool,
    // GPU-Driven Meshlet Cluster Pipeline & Virtualized Geometry
    pub meshlet_pipeline: Option<render_viewport::MeshletPipeline>,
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
    pub sculpt_morph_hud_active: bool,
    pub pose_brush: PoseBrush,
    pub sculpt_pose_active: bool,
    pub sculpt_ffd_cage: Option<FfdCage>,
    pub brush_dynamics: BrushDynamics,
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
    pub show_subd_cage: bool,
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
    pub physics_sub_tab: crate::ui::inspector::PhysicsSubTab,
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
        self.gpu_mesh_cache.clear();
    }
}

impl AppState {
    pub fn new(window: Arc<Window>) -> Self {
        let size = window.inner_size();
        let width = size.width.max(1);
        let height = size.height.max(1);

        let instance = wgpu::Instance::default();
        // SAFETY: `window` is a valid `winit::window::Window` handle held via `Arc<Window>`
        // inside `AppState`, so the underlying native window handle remains valid while `surface` is used.
        let surface = unsafe {
            let target = wgpu::SurfaceTargetUnsafe::from_window(&window).unwrap();
            instance.create_surface_unsafe(target).unwrap()
        };

        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
        }))
        .expect("Failed to find suitable GPU adapter");

        let (raw_device, raw_queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("DCC Device"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                memory_hints: Default::default(),
            },
            None,
        ))
        .expect("Failed to create GPU device");

        let device = Arc::new(raw_device);
        let queue = Arc::new(raw_queue);

        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(surface_caps.formats[0]);

        let surface_config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width,
            height,
            present_mode: wgpu::PresentMode::AutoVsync,
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &surface_config);

        let (depth_texture, depth_view) = Self::create_depth_texture(&device, &surface_config);

        let renderer = ViewportRenderer::new(device.clone(), queue.clone(), surface_format);

        let mut camera = ViewportCamera::new();
        camera.aspect = width as f32 / height as f32;

        let egui_ctx = egui::Context::default();
        crate::ui::apply_dcc_theme(&egui_ctx);
        let viewport_id = egui_ctx.viewport_id();
        let egui_state =
            egui_winit::State::new(egui_ctx.clone(), viewport_id, &window, None, None, None);
        let egui_renderer = egui_wgpu::Renderer::new(&device, surface_format, None, 1, false);

        let mut scene = SceneGraph::new();
        let cube_mesh = Primitives::create_cube(2.0);
        let first_vertex = cube_mesh.vertices.keys().next();
        let first_edge = cube_mesh.edges.keys().next();
        let first_face = cube_mesh.faces.keys().next();
        let default_cube = scene.add_node(SceneNode::new_mesh(
            "DefaultCube",
            Transform::IDENTITY,
            cube_mesh,
        ));

        let mut object_colors = HashMap::new();
        object_colors.insert(default_cube, [0.72, 0.73, 0.75]);
        let mut object_materials = HashMap::new();
        object_materials.insert(default_cube, [0.0, 0.5, 0.0, 0.0]);

        let mut selected_vertices = HashSet::new();
        if let Some(vk) = first_vertex {
            selected_vertices.insert(vk);
        }
        let mut selected_edges = HashSet::new();
        if let Some(ek) = first_edge {
            selected_edges.insert(ek);
        }
        let mut selected_faces = HashSet::new();
        if let Some(fk) = first_face {
            selected_faces.insert(fk);
        }

        let gaussian_pipeline = Some(renderer.create_gaussian_pipeline(surface_format));
        let meshlet_pipeline = Some(renderer.create_meshlet_pipeline(surface_format));

        let mut app_state = Self {
            window,
            device,
            queue,
            surface,
            surface_config,
            depth_texture,
            depth_view,
            renderer,
            camera,
            active_camera_node: None,
            lock_camera_to_view: false,
            gpu_mesh_cache: HashMap::new(),
            gpu_texture_bind_groups: HashMap::new(),
            gaussian_pipeline,
            active_gaussian_cloud: None,
            show_gaussian_splats: true,
            gaussian_splat_scale: 1.0,
            gaussian_opacity_scale: 1.0,
            gaussian_depth_sort: true,
            meshlet_pipeline,
            meshlet_cache: HashMap::new(),
            meshlet_dag_cache: HashMap::new(),
            enable_meshlet_pipeline: false,
            meshlet_frustum_culling: true,
            meshlet_cone_culling: true,
            meshlet_visualize_clusters: false,
            meshlet_color_mode: 0,
            meshlet_target_error_px: 1.0,
            meshlet_max_levels: 5,
            meshlet_telemetry: render_viewport::MeshletTelemetry::default(),
            gizmo: TransformGizmo::new(),
            transform_orientation: TransformOrientation::Global,
            hovered_gizmo_axis: None,
            active_gizmo_axis: None,
            drag_start_transform: None,
            scene,
            selected_node: Some(default_cube),
            selected_nodes: [default_cube].into_iter().collect(),
            previous_selected_node: None,
            selected_vertices,
            selected_edges,
            selected_faces,
            interaction_mode: InteractionMode::Object,
            sub_element_level: SubElementLevel::Face,
            shift_pressed: false,
            ctrl_pressed: false,
            alt_pressed: false,
            proportional_editing: false,
            proportional_radius: 1.5,
            is_box_selecting: false,
            box_select_start: None,
            box_select_current: None,
            selection_tool_mode: SelectionToolMode::Box,
            lasso_points: Vec::new(),
            circle_select_radius: 25.0,
            snap_enabled: false,
            snap_target: SnapTarget::Grid,
            snap_to_grid: false,
            grid_snap_size: 0.5,
            snap_angle: false,
            angle_snap_degrees: 15.0,
            snap_distance_threshold: 0.4,
            live_surface_snap: false,
            live_surface_offset: 0.001,
            last_snap_hit: None,
            knife_active: false,
            knife_points: Vec::new(),
            knife_hovered_hit: None,
            loop_cut_active: false,
            loop_cut_sliding: false,
            loop_cut_hovered_edge: None,
            loop_cut_factor: 0.5,
            loop_cut_num_cuts: 1,
            loop_cut_mouse_start_x: 0.0,
            extrude_modal_active: false,
            extrude_modal_start_mouse: (0.0, 0.0),
            extrude_modal_distance: 0.0,
            extrude_modal_faces: Vec::new(),
            extrude_modal_axis_constraint: None,
            push_pull_tool: false,
            push_pull_modal_active: false,
            push_pull_modal_start_mouse: (0.0, 0.0),
            push_pull_modal_distance: 0.0,
            push_pull_modal_face: None,
            pie_menu_active: false,
            pie_menu_center: (0.0, 0.0),
            pie_menu_hovered_slice: None,
            bevel_modal_active: false,
            bevel_modal_start_mouse: (0.0, 0.0),
            bevel_modal_width: 0.15,
            bevel_modal_segments: 1,
            bevel_modal_edges: Vec::new(),
            bevel_modal_faces: Vec::new(),
            inset_modal_active: false,
            inset_modal_start_mouse: (0.0, 0.0),
            inset_modal_factor: 0.8,
            inset_modal_thickness: 0.2,
            inset_modal_initial_radius: 1.0,
            inset_modal_individual: false,
            inset_modal_depth: 0.0,
            inset_modal_faces: Vec::new(),
            modal_numeric_buffer: String::new(),
            last_operator: None,
            show_last_operator_panel: true,
            edge_crease_modal_active: false,
            edge_crease_modal_weight: 0.0,
            edge_crease_modal_start_mouse: (0.0, 0.0),
            edge_crease_modal_edges: Vec::new(),
            edge_crease_modal_original_weights: Vec::new(),
            vertex_crease_modal_active: false,
            vertex_crease_modal_weight: 0.0,
            vertex_crease_modal_start_mouse: (0.0, 0.0),
            vertex_crease_modal_vertices: Vec::new(),
            vertex_crease_modal_original_weights: Vec::new(),
            show_uv_editor: false,
            smart_uv_angle_threshold: 66.0,
            smart_uv_margin: 0.02,
            uv_show_distortion: false,
            uv_seam_cut_mode: false,
            uv_pin_mode: false,
            uv_live_relax: false,
            cutter_modal: None,
            kitbash_modal: None,
            show_outliner: true,
            show_inspector: true,
            show_left_toolbar: true,
            show_status_bar: true,
            outliner_side: PanelSide::Left,
            inspector_side: PanelSide::Right,
            show_history_window: false,
            outliner_tab: 0,
            show_context_menu: false,
            context_menu_pos: None,
            show_help_dialog: false,
            help_dialog_tab: 0,
            selected_tutorial: 0,
            help_search_query: String::new(),
            geo_node_graph: geo_nodes::GeoNodeGraph::default(),
            node_canvas_state: crate::ui::node_editor::NodeCanvasState::default(),
            show_node_editor: false,
            docking_state: crate::ui::docking::AppDockState::default(),
            script_console_state: crate::scripting::ScriptConsoleState::default(),
            show_script_console: false,
            sculpt_settings: SculptSettings::default(),
            is_sculpting: false,
            sculpt_stroke_start_mesh: None,
            last_sculpt_hit: None,
            sculpt_symmetry_x: true,
            sculpt_symmetry_y: false,
            sculpt_symmetry_z: false,
            dyntopo: geo_kernel::DyntopoSettings {
                enabled: false,
                ..Default::default()
            },
            sculpt_layers: SculptLayerStack::new(),
            face_sets: FaceSetRegistry::new(),
            radial_symmetry: RadialSymmetry::default(),
            stroke_mode: StrokeMode::default(),
            sculpt_voxel_size: 0.1,
            sculpt_retopo_quads: 2000,
            sculpt_decimate_ratio: 0.5,
            sculpt_multires_level: 1,
            sculpt_multires_levels: Vec::new(),
            sculpt_radial_hud_active: false,
            sculpt_radial_hud_pos: (0.0, 0.0),
            sculpt_lazy_mouse: LazyMouse {
                enabled: true,
                radius: 0.15,
                elasticity: 0.20,
                current_pos: None,
            },
            last_sculpt_dab_world: None,
            sculpt_stencil_enabled: false,
            sculpt_stencil_alpha: geo_kernel::BrushAlphaTexture::Leather,
            sculpt_stencil_pos: (400.0, 300.0),
            sculpt_stencil_scale: 220.0,
            sculpt_stencil_angle: 0.0,
            sculpt_stencil_opacity: 0.40,
            sculpt_show_facesets: false,
            morph_targets: SculptMorphTargetStack::new(),
            sculpt_morph_hud_active: false,
            pose_brush: PoseBrush::default(),
            sculpt_pose_active: false,
            sculpt_ffd_cage: None,
            brush_dynamics: BrushDynamics::default(),
            polypaint_active: false,
            polypaint_settings: PolyPaintSettings::default(),
            sculpt_mask_ops_hud_active: false,
            sculpt_history: SculptHistory::new(32),
            sculpt_deform_hud_active: false,
            noise_displace_settings: NoiseDisplaceSettings::default(),
            sculpt_symmetry_hud_active: false,
            stroke_mirror: StrokeMirrorSettings::default(),
            sculpt_alpha_hud_active: false,
            alpha_stamp_kind: "Circle".to_string(),
            alpha_stamp_size: 64,
            alpha_stamp_strength: 0.3,
            sculpt_cloth_hud_active: false,
            cloth_settings: ClothSculptSettings::default(),
            sculpt_analytics_hud_active: false,
            geodesic_max_dist: 3.0,
            geodesic_strength: 1.0,
            geodesic_ring: 2,
            topo_smooth_iterations: 3,
            sculpt_topology_hud_active: false,
            voxel_remesh_resolution: 32,
            sculpt_polish_hud_active: false,
            weld_threshold: 0.001,
            stroke_jitter: StrokeJitterSettings::default(),
            lazy_mouse_lag: 0.5,
            sculpt_presets_hud_active: false,
            brush_presets: BrushPresetCatalog::default(),
            height_map_resolution: 64,
            height_map_amplitude: 1.0,
            crease_threshold: 0.5,
            sculpt_layers_hud_active: false,
            uv_mask_u0: 0.0,
            uv_mask_v0: 0.0,
            uv_mask_u1: 1.0,
            uv_mask_v1: 1.0,
            uv_mask_strength: 1.0,
            sculpt_bake_hud_active: false,
            sculpt_imm_hud_active: false,
            turntable_frame_count: 36,
            turntable_width: 512,
            turntable_elevation_deg: 15.0,
            path_deform_strength: 1.0,
            path_deform_twist_deg: 0.0,
            path_deform_scale_to_path: false,
            imm_shape_idx: 0,
            imm_scale: 1.0,
            imm_subdivisions: 8,
            sculpt_stencil_hud_active: false,
            stencil_projection_idx: 0,
            stencil_blend_idx: 0,
            stencil_strength: 1.0,
            stencil_invert: false,
            uv_seam_angle: 60.0,
            paint_proj_idx: 0,
            paint_proj_strength: 1.0,
            paint_proj_mask_threshold: 1.0,
            sculpt_fiber_hud_active: false,
            fiber_length: 0.4,
            fiber_width: 0.02,
            fiber_taper: 0.8,
            fiber_segments: 6,
            fiber_gravity: 0.1,
            fiber_curl: 0.05,
            fiber_density: 1.0,
            volume_noise_idx: 0,
            volume_displace_freq: 2.0,
            volume_displace_amp: 0.15,
            volume_displace_octaves: 4,
            volume_displace_strength: 1.0,
            guide_influence_radius: 0.5,
            guide_mode_idx: 0,
            guide_weight: 1.0,
            sculpt_warp_hud_active: false,
            warp_strength: 1.0,
            warp_radius: 0.5,
            warp_mask_threshold: 1.0,
            atlas_padding: 0.01,
            atlas_allow_rotation: true,
            atlas_resolution: 1024,
            psd_strength: 1.0,
            psd_radius_deg: 30.0,
            psd_drive_pose_count: 0,
            sculpt_cage_hud_active: false,
            cage_deform_strength: 1.0,
            decal_scale: 0.2,
            decal_depth: 0.002,
            decal_segments: 8,
            edge_flow_strength: 1.0,
            edge_flow_relax_iters: 3,
            sculpt_bisect_hud_active: false,
            bisect_fill_cap: true,
            bisect_keep_positive: true,
            smooth_group_angle: 60.0,
            proximity_weld_threshold: 0.0001,
            weld_preserve_seams: true,
            sculpt_slice_array_hud_active: false,
            slice_split_groups: true,
            array_mode_idx: 0,
            array_count: 4,
            array_offset_x: 1.5,
            array_radial_radius: 2.0,
            array_scale_step: 1.0,
            ridge_sharpen_strength: 0.35,
            ridge_angle_threshold_deg: 30.0,
            sculpt_solidify_deform_hud_active: false,
            solidify_thickness: 0.1,
            solidify_bias: 0.0,
            solidify_fill_rim: true,
            nonlinear_deform_kind_idx: 0,
            nonlinear_deform_axis_idx: 1,
            nonlinear_deform_amount: 45.0,
            shrinkwrap_strength: 1.0,
            shrinkwrap_offset: 0.0,
            sculpt_panel_paint_hud_active: false,
            panel_loop_thickness: 0.08,
            panel_loop_bevel_inset: 0.12,
            polypaint_curv_contrast: 2.5,
            mirror_weld_axis_idx: 0,
            mirror_weld_keep_pos: true,
            sculpt_poke_mask_hud_active: false,
            poke_offset: 0.0,
            mask_filter_iters: 2,
            mask_filter_strength: 0.65,
            wall_min_threshold: 0.25,
            sculpt_uv_transfer_hud_active: false,
            uv_smooth_iters: 4,
            uv_smooth_strength: 0.5,
            uv_smooth_pin_borders: true,
            transfer_polypaint: true,
            transfer_mask: true,
            sculpt_polygroups_ao_hud_active: false,
            vertex_ao_samples: 12,
            vertex_ao_max_dist: 2.0,
            vertex_ao_to_mask: true,
            vertex_ao_to_paint: true,
            sculpt_inset_jitter_hud_active: false,
            face_inset_ratio: 0.2,
            face_inset_depth: 0.0,
            surface_jitter_amp: 0.04,
            surface_jitter_freq: 6.0,
            polygroup_filter_id: 0,
            sculpt_stroke_hud_active: false,
            stroke_path_spacing: 0.1,
            stroke_path_warp: true,
            gradient_blend_idx: 0,
            gradient_invert: false,
            gradient_radius: 1.0,
            gradient_exponent: 1.0,
            pivot_mode_idx: 0,
            dynamesher_resolution: 128,
            dynamesher_strength: 0.8,
            brush_curve_preset_idx: 0,
            bake_channel_idx: 0,
            bake_width: 1024,
            bake_ao_rays: 16,
            clip_plane_d: 0.0,
            clip_brush_radius: 1.0,
            clip_brush_strength: 1.0,
            ao_ray_count: 16,
            ao_strength: 0.8,
            project_search_radius: 0.5,
            project_strength: 1.0,
            sculpt_retopo_hud_active: false,
            tris_to_quads_max_angle: 25.0,
            tris_to_quads_crease_threshold: 0.5,
            edge_flip_target_valence: 6,
            loose_part_min_faces: 4,
            sculpt_extract_hud_active: false,
            extract_threshold: 0.5,
            extract_offset: 0.02,
            extract_shell_thickness: 0.05,
            noise_maker_scale: 3.0,
            noise_maker_strength: 0.04,
            noise_maker_octaves: 4,
            noise_maker_roughness: 0.5,
            noise_maker_seed: 42,
            insert_mesh_scale: 1.0,
            insert_mesh_twist: 0.0,
            insert_mesh_normal_offset: 0.0,
            sculpt_perf_hud_active: false,
            deferred_normals_enabled: true,
            deferred_normals_radius_scale: 1.5,
            spatial_hash_cell_size: 0.25,
            simplify_target_ratio: 0.5,
            lod_levels: Vec::new(),
            sculpt_repair_hud_active: false,
            normal_smooth_iterations: 3,
            repair_min_area: 1e-6,
            dynamics_strength: 0.5,
            dynamics_radius: 1.0,
            object_colors,
            object_materials,
            active_material_slot: 0,
            history: HistoryManager::new(),
            show_grid: true,
            show_wireframe: true,
            show_subd_cage: true,
            show_curvature_combs: false,
            curvature_comb_scale: 0.5,
            curvature_comb_density: 12,
            optimal_display: true,
            flat_shading: false,
            viewport_shading: ViewportShadingMode::Studio,
            viewport_lighting: render_viewport::ViewportLightingMode::Auto,
            show_viewport_hud: true,
            show_face_normals: false,
            show_vertex_normals: false,
            normal_display_length: 0.25,
            exposure: 1.0,
            tonemapping: TonemappingMode::Aces,
            show_cavity: true,
            cavity_intensity: 0.5,
            ssr: SsrSettings::default(),
            ui_drawer: |_| {},
            key_handler: |_, _| false,
            vdb_sculpt_enabled: false,
            vdb_voxel_size: 0.10,
            vdb_sculpt_grids: HashMap::new(),
            vdb_dirty: false,
            last_vdb_extract_time: Instant::now(),
            sketch_solid_links: HashMap::new(),
            modal_edit: None,
            numeric_transform: None,
            scene_unit: geo_kernel::UnitType::M,
            measure_tool: MeasureToolState::default(),
            section_cut: SectionCutState::default(),
            dof: DofSettings::default(),
            live_pathtracer_buffer: None,
            live_pathtracer_scene: None,
            live_pathtracer_camera: None,
            live_pathtracer_last_eye_target: (Vec3::ZERO, Vec3::ZERO),
            live_pathtracer_max_samples: 64,
            live_pathtracer_tex_handle: None,
            last_mouse_pos: None,
            last_click_instant: None,
            last_click_pos: None,
            mouse_drag_distance: 0.0,
            is_orbiting: false,
            is_panning: false,
            extrude_distance: 0.75,
            bevel_offset: 0.2,
            bevel_inset: 0.2,
            loop_cut_ratio: 0.5,
            inset_factor: 0.8,
            inset_individual: false,
            bisect_plane_axis: 1,
            bisect_clear_positive: false,
            bisect_clear_negative: false,
            bisect_fill_cut: true,
            triangulate_quad_method: QuadMethod::Beauty,
            triangulate_ngon_method: NgonMethod::EarClipping,
            triangulate_min_vertices: 4,
            vertex_bevel_offset: 0.2,
            wireframe_thickness: 0.05,
            edge_slide_factor: 0.2,
            auto_smooth_angle_degrees: 30.0,
            x_mirror_editing: false,
            symmetrize_axis: MirrorAxis::X,
            symmetrize_direction: SymmetrizeDirection::PositiveToNegative,
            spin_angle_degrees: 360.0,
            spin_steps: 12,
            clean_min_edge_len: 0.001,
            clean_min_area: 1e-5,
            cap_holes_triangulate: false,
            grid_fill_span_count: 2,
            animation: AnimationManager::new(),
            timeline_expanded: false,
            timeline_mode: TimelineViewMode::default(),
            show_nla: false,
            audio_scrub_enabled: false,
            fcurve_show_tx: true,
            fcurve_show_ty: true,
            fcurve_show_tz: true,
            fcurve_show_sx: false,
            fcurve_show_sy: false,
            fcurve_show_sz: false,
            fcurve_show_rot: false,
            fcurve_val_min: -5.0,
            fcurve_val_max: 5.0,
            selected_curve_knot: None,
            selected_curve_handle: None,
            constraints: ConstraintStack::new(),
            physics: graph_engine::PhysicsWorld::new(),
            physics_sub_tab: crate::ui::inspector::PhysicsSubTab::default(),
            fluid_viscosity: 0.15,
            fluid_rest_density: 1000.0,
            fluid_grid_step: 0.2,
            active_fluid_sim: None,
            active_cloth_sim: None,
            cloth_compliance: 0.001,
            cloth_wind: core_math::vec3(0.0, 0.0, 0.0),
            cloth_turbulence: 1.0,
            cloth_pin_group: None,
            cable_slack: 0.35,
            cable_radius: 0.04,
            quadriflow_target_quads: 1500,
            quadriflow_sharp: true,
            quadriflow_crease_deg: 42.0,
            field_remesh_edge_len: 0.25,
            field_remesh_curvature_influence: 0.85,
            groom_brush: geo_kernel::GroomBrush::Comb,
            groom_radius: 0.5,
            groom_strength: 0.6,
            vdb_density: 0.8,
            vdb_cloud_radius: 1.5,
            vdb_iso_level: 0.25,
            motion_stick: core_math::vec2(0.0, 0.0),
            motion_sprint: false,
            vertex_group_weight: 1.0,
            new_vg_name: "Group.001".to_string(),
            active_vertex_group: None,
            weight_brush_radius: 0.8,
            weight_brush_strength: 0.5,
            weight_brush_target: 1.0,
            weight_brush_falloff: BrushFalloff::Smooth,
            is_weight_painting: false,
            weight_paint_tool: WeightPaintTool::Brush,
            weight_gradient_start: None,
            weight_gradient_end: None,
            weight_gradient_start_w: 1.0,
            weight_gradient_end_w: 0.0,
            weight_paint_stroke_start_mesh: None,
            vertex_paint_color: [1.0, 0.2, 0.2, 1.0],
            vertex_paint_radius: 0.8,
            vertex_paint_strength: 0.5,
            vertex_paint_falloff: BrushFalloff::Smooth,
            is_vertex_painting: false,
            texture_paint_brush: geo_kernel::TexturePaintBrush::default(),
            is_texture_painting: false,
            paint_textures: HashMap::new(),
            measure_mode: false,
            measure_points: Vec::new(),
            workplane: core_math::Workplane::default(),
            cam_toolpath: None,
            show_cam_toolpath: true,
            draft_report: None,
            show_draft_heatmap: false,
            draft_node_id: None,
            active_mates: Vec::new(),
            show_mate_connectors: true,
            exploded_trails: Vec::new(),
            show_exploded_trails: true,
            flat_pattern: None,
            show_flat_pattern: true,
            active_drawing_sheet: None,
            show_drawing_sheet: true,
            fea_report: None,
            show_fea_heatmap: true,
            fea_node_id: None,
            curve_pen_active: false,
            curve_pen_points: Vec::new(),
            curve_pen_is_closed: false,
            curve_pen_drag_origin: None,
            sketch_active: false,
            sketch_tool: SketchTool::Select,
            sketch_in_progress_point: None,
            sketch_extrude_depth: 25.0,
            editing_dimension: None,
            shrink_fatten_offset: 0.1,
            relax_iterations: 3,
            relax_factor: 0.3,
            show_align_dialog: false,
            align_pos_x: true,
            align_pos_y: true,
            align_pos_z: true,
            align_pos_mode: AlignPosMode::Center,
            align_rot_x: false,
            align_rot_y: false,
            align_rot_z: false,
            align_scale_x: false,
            align_scale_y: false,
            align_scale_z: false,
            outliner_filter: String::new(),
            inspector_tab: InspectorTab::default(),
            production_render: crate::ui::render_dialog::ProductionRenderState::default(),
            bake_state: crate::ui::bake_dialog::BakeDialogState::default(),
            print_inspector: crate::ui::print_inspector::PrintInspectorState::default(),
            app_profile: AppProfile::CompleteSuite,
            show_pro_inspector_tabs: true,
            show_csg_panel: false,
            csg_tree: geo_kernel::CsgBrushTree::new(),
            csg_target_node: None,
            csg_selected_brush: None,
            csg_dragging_brush: None,
            csg_resizing_brush: false,
            planar_draw_active: false,
            planar_draw_face: None,
            planar_draw_points: Vec::new(),
            sdf_studio: crate::ui::overlays::sdf_studio_panel::SdfStudioState::default(),
            voxel_studio: crate::ui::overlays::voxel_panel::VoxelStudioState::default(),
            sketch_photo: crate::ui::overlays::sketch_photo_panel::SketchPhotoStudioState::default(),
            current_theme: crate::ui::theme::ThemePreset::PlumbSlate,
            studio_domain: crate::ui::workspaces::StudioDomain::HardSurfaceCad,
            current_workspace: crate::ui::workspaces::WorkspaceTemplate::HardSurface,
            custom_workspaces: Vec::new(),
            workspace_store: crate::ui::workspace_storage::WorkspaceStore::default(),
            command_palette: crate::ui::command_palette::CommandPaletteState::default(),
            welcome_hub: crate::ui::welcome_hub::WelcomeHubState::default(),
            preferences: crate::ui::preferences::PreferencesState::default(),
            walkthrough: crate::ui::overlays::walkthrough::WalkthroughState::default(),
            collab_session: graph_engine::CollabSession::new("LeadArtist"),
            show_collab_dialog: false,
            collab_chat_input: String::new(),
            xr_session: render_viewport::SpatialModelingSession::new(),
            motion_matching: graph_engine::MotionMatchingController::default(),
            egui_ctx,
            egui_state,
            egui_renderer,
            project_file_path: None,
            autosave: crate::autosave::AutosaveManager::default(),
            status_toast: None,
            last_frame_time: Instant::now(),
            fps: 60.0,
        };

        crate::ui::workspaces::apply_workspace(
            &mut app_state,
            crate::ui::workspaces::WorkspaceTemplate::HardSurface,
        );
        app_state.sync_gpu_meshes();
        app_state
    }

    pub fn set_status_message(&mut self, msg: impl Into<String>) {
        self.status_toast = Some((msg.into(), Instant::now()));
    }

    pub fn set_theme(&mut self, theme: crate::ui::theme::ThemePreset) {
        self.current_theme = theme;
        crate::ui::theme::apply_theme(&self.egui_ctx, theme);
    }

    pub fn unit_scale(&self) -> f32 {
        match self.scene_unit {
            geo_kernel::UnitType::Mm => 1000.0,
            geo_kernel::UnitType::Cm => 100.0,
            geo_kernel::UnitType::In => 39.3701,
            _ => 1.0,
        }
    }

    pub fn unit_suffix(&self) -> &'static str {
        match self.scene_unit {
            geo_kernel::UnitType::Mm => "mm",
            geo_kernel::UnitType::Cm => "cm",
            geo_kernel::UnitType::In => "in",
            _ => "m",
        }
    }

    /// Re-solves linked CAD sketches and regenerates downstream extruded solids.
    pub fn sync_sketch_solids(&mut self) {
        self.sketch_solid_links.retain(|solid_id, link| {
            self.scene.nodes.get(*solid_id).is_some()
                && self.scene.nodes.get(link.sketch_id).is_some()
        });
        let links: Vec<(NodeId, SketchSolidLink)> = self
            .sketch_solid_links
            .iter()
            .map(|(&k, &v)| (k, v))
            .collect();
        let mut any_updated = false;
        for (solid_id, link) in links {
            let regenerated = self.scene.nodes.get(link.sketch_id).and_then(|n| {
                if let graph_engine::NodeData::Sketch { sketch, .. } = &n.data {
                    let mut solved = sketch.clone();
                    let _ = geo_kernel::solve_sketch(&mut solved, geo_kernel::SolverConfig::default());
                    match link.op {
                        SketchFeatureOp::Extrude => geo_kernel::extrude_sketch(&solved, link.depth).ok(),
                        SketchFeatureOp::Revolve => geo_kernel::revolve_sketch(
                            &solved,
                            core_math::Vec2::ZERO,
                            core_math::Vec2::Y,
                            link.depth.to_radians().clamp(0.1, std::f32::consts::TAU),
                            32,
                        )
                        .ok(),
                        SketchFeatureOp::Sweep { path_node_id } => {
                            let path_pts: Option<Vec<core_math::Vec3>> =
                                self.scene.nodes.get(path_node_id).and_then(|pn| {
                                    if let graph_engine::NodeData::Curve { spline, .. } = &pn.data {
                                        Some(if spline.points.len() >= 2 {
                                            spline.sample(12)
                                        } else {
                                            spline.points.iter().map(|bp| bp.position).collect()
                                        })
                                    } else {
                                        None
                                    }
                                });
                            path_pts.and_then(|pts| geo_kernel::sweep_sketch_along_points(&solved, &pts).ok())
                        }
                        SketchFeatureOp::Loft { other_sketch_id } => {
                            let other = self.scene.nodes.get(other_sketch_id).and_then(|on| {
                                if let graph_engine::NodeData::Sketch { sketch: sk2, .. } = &on.data {
                                    let mut s2 = sk2.clone();
                                    let _ = geo_kernel::solve_sketch(&mut s2, geo_kernel::SolverConfig::default());
                                    Some(s2)
                                } else {
                                    None
                                }
                            });
                            other.and_then(|s2| geo_kernel::loft_sketches(&solved, &s2).ok())
                        }
                    }
                } else {
                    None
                }
            });
            if let Some(new_mesh) = regenerated {
                if let Some(solid_node) = self.scene.nodes.get_mut(solid_id) {
                    if let graph_engine::NodeData::Mesh {
                        base_mesh,
                        cached_render_mesh,
                        ..
                    } = &mut solid_node.data
                    {
                        *base_mesh = new_mesh;
                        *cached_render_mesh = None;
                        self.scene.mark_dirty(solid_id);
                        any_updated = true;
                    }
                }
            }
        }
        if any_updated {
            self.sync_gpu_meshes();
        }
    }

    /// Starts a live modal viewport edit (Bevel / Inset / Solidify) on the active mesh.
    pub fn start_modal_edit(&mut self, kind: ModalEditKind) {
        let Some(sel_id) = self.selected_node else {
            return;
        };
        let old_mesh = match self.scene.nodes.get(sel_id).map(|n| &n.data) {
            Some(graph_engine::NodeData::Mesh { base_mesh, .. }) => base_mesh.clone(),
            _ => return,
        };
        let default_amount = match kind {
            ModalEditKind::Bevel => 0.08,
            ModalEditKind::Inset => 0.12,
            ModalEditKind::Solidify => 0.15,
            ModalEditKind::LoopCut => 0.5,
            ModalEditKind::EdgeSlide => 0.0,
        };
        self.modal_edit = Some(ModalEditState {
            kind,
            node_id: sel_id,
            old_mesh,
            amount: default_amount,
            segments: 2,
        });
    }

    /// Pushes Design Table variable values to linked Sketch constraints, Extrude depths, and ModifierStack parameters.
    pub fn apply_design_table_variables(&mut self, vars: &[(String, f32)]) -> usize {
        if vars.is_empty() {
            return 0;
        }
        let lookup: HashMap<String, f32> = vars
            .iter()
            .filter(|(_, v)| v.is_finite() && *v > 0.0)
            .map(|(k, v)| (k.to_lowercase(), *v))
            .collect();
        let mut updated = 0usize;

        if let Some(&depth_val) = lookup
            .get("extrudedepth")
            .or_else(|| lookup.get("depth"))
            .or_else(|| lookup.get("height"))
        {
            for link in self.sketch_solid_links.values_mut() {
                link.depth = depth_val.max(0.01);
                updated += 1;
            }
        }

        let bevel_val = lookup
            .get("bevel")
            .or_else(|| lookup.get("fillet"))
            .or_else(|| lookup.get("chamfer"))
            .copied();
        let thick_val = lookup
            .get("thickness")
            .or_else(|| lookup.get("wall"))
            .copied();
        let length_val = lookup.get("length").copied();
        let width_val = lookup.get("width").copied();
        let rad_val = lookup
            .get("radius")
            .copied()
            .or_else(|| lookup.get("diameter").map(|d| d * 0.5));

        let node_ids: Vec<NodeId> = self.scene.nodes.keys().collect();
        for id in node_ids {
            if let Some(node) = self.scene.nodes.get_mut(id) {
                match &mut node.data {
                    graph_engine::NodeData::Mesh {
                        modifier_stack,
                        cached_render_mesh,
                        ..
                    } => {
                        let mut mod_changed = false;
                        for m in modifier_stack.modifiers_mut() {
                            if let (Some(bw), Some(bev)) = (bevel_val, m.as_bevel_mut()) {
                                bev.width = bw.clamp(0.001, 5.0);
                                mod_changed = true;
                                updated += 1;
                            }
                            if let (Some(tw), Some(sol)) = (thick_val, m.as_solidify_mut()) {
                                sol.thickness = tw;
                                mod_changed = true;
                                updated += 1;
                            }
                        }
                        if mod_changed {
                            *cached_render_mesh = None;
                            self.scene.mark_dirty(id);
                        }
                    }
                    graph_engine::NodeData::Sketch {
                        sketch,
                        cached_render_mesh,
                    } => {
                        let mut sk_changed = false;
                        for c in &mut sketch.constraints {
                            match &mut c.kind {
                                geo_kernel::ConstraintType::Distance { distance, .. }
                                | geo_kernel::ConstraintType::HorizontalDistance { distance, .. } => {
                                    if let Some(lv) = length_val.or(width_val).or(rad_val) {
                                        *distance = lv;
                                        sk_changed = true;
                                        updated += 1;
                                    }
                                }
                                geo_kernel::ConstraintType::VerticalDistance { distance, .. } => {
                                    if let Some(wv) = width_val {
                                        *distance = wv;
                                        sk_changed = true;
                                        updated += 1;
                                    }
                                }
                                geo_kernel::ConstraintType::Angle { angle_rad, .. } => {
                                    if let Some(av) = lookup.get("angle").copied() {
                                        *angle_rad = av.to_radians();
                                        sk_changed = true;
                                        updated += 1;
                                    }
                                }
                                _ => {}
                            }
                        }
                        if sk_changed {
                            let _ = geo_kernel::solve_sketch(
                                sketch,
                                geo_kernel::SolverConfig::default(),
                            );
                            *cached_render_mesh = None;
                            self.scene.mark_dirty(id);
                        }
                    }
                    _ => {}
                }
            }
        }

        if updated > 0 {
            self.sync_sketch_solids();
            self.sync_gpu_meshes();
        }
        updated
    }
}
