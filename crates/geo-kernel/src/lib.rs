//! # geo-kernel
//!
//! Core 3D geometry engine providing a 2-manifold BMesh Half-Edge mesh representation,
//! non-destructive parametric modifiers, digital sculpting brushes, precision spline curves,
//! procedural primitives, and CAD/3D printing interchange.
//!
//! ## Key Modules
//! - [`mesh`]: 2-manifold Half-Edge BMesh data structure maintaining boundary loops, twin pointers, and Euler invariants.
//! - [`modifiers`]: 3ds Max-style non-destructive modifier stack (Subdivision, Catmull-Clark, Solidify, Bevel, Array, Cloth, Particles, Decimate).
//! - [`operators`]: High-level topological operators (Extrude, Inset, Bevel, Knife, Loop Cut, Connect, Rip, Symmetrize).
//! - [`sculpt`]: Multi-brush digital sculpting engine with spatial falloffs and normal displacement.
//! - [`spline`]: Cubic Bézier curves with exact de Casteljau evaluation, arc-length parameterization, and pipe sweeping.
//! - [`io`]: CAD, 3D printing, and interchange exporters (STL ASCII/Binary, PLY ASCII/Binary, glTF 2.0, OBJ).

pub mod analysis;
pub mod assembly;
pub mod bmesh_skeleton;
pub mod boolean;
pub mod mass_properties_exact;
pub mod bone_dynamics;
pub mod rigging_parallel;
pub mod mesh_invariants;
pub mod tnp;
pub mod cad_audit;
pub mod cad_features;
pub mod cam;
pub mod corner_table;
pub mod cage_deform;
pub mod csg_brush;
pub mod spline_cage;
pub mod voxel_grid;
pub mod teddy_inflate;
pub mod photo_match;
pub mod decimate;
pub mod design_table;
pub mod diagnostics;
pub mod differential;
pub mod drafting;
pub mod face_sets;
pub mod fea;
pub mod fiber_mesh;
pub mod fluid_sph;
pub mod gaussian_splat;
pub mod gradient_mask;
pub mod generative;
pub mod groom;
pub mod half_face;
pub mod io;
pub mod kernel_bridge;
pub mod kitbash;
pub mod line_art;
pub mod lsystem;
pub mod mechanical;
pub mod metaball;
pub mod ocean_sim;
pub mod mesh;
pub mod mesh_bvh;
pub use mesh_bvh::MeshBvh;
pub mod meshlet;
pub mod modifiers;
pub mod mold;
pub mod multires;
pub mod multires_compact;
pub mod openvdb;
pub mod operators;
pub mod path_deform;
pub mod pivot_ops;
pub mod plugin;
pub mod primitives;
pub mod quadriflow;
pub mod retopo_guides;
pub mod radial_edge;
pub mod raycast;
pub mod render_turntable;
pub mod alpha_stamp;
pub mod brush_curve;
pub mod brush_dynamics;
pub mod cavity_mask;
pub mod cloth_sculpt;
pub mod crease_tools;
pub mod curvature_brush;
pub mod deform_ops;
pub mod dynamesher;
pub mod ambient_occlusion;
pub mod array_mesh;
pub mod attribute_transfer;
pub mod auto_smooth;
pub mod clip_brush;
pub mod deferred_normals;
pub mod boundary_ops;
pub mod brush_preset;
pub mod crease_edit;
pub mod edge_flow;
pub mod edge_loop_select;
pub mod eulerian_fluid;
pub mod edge_subdivide;
pub mod face_inset;
pub mod geodesic_mask;
pub mod grab_brush;
pub mod height_map;
pub mod mask_ops;
pub mod mesh_align;
pub mod mesh_analytics;
pub mod mesh_bisect;
pub mod mesh_decal;
pub mod mesh_slice;
pub mod mesh_project;
pub mod mesh_project_detail;
pub mod mesh_warp;
pub mod mesh_repair;
pub mod mesh_shrinkwrap;
pub mod mesh_simplify;
pub mod mesh_solidify;
pub mod mesh_weld;
pub mod mirror_weld;
pub mod nonlinear_deform;
pub mod panel_loops;
pub mod polygroup_ops;
pub mod polygroup_filter;
pub mod polypaint_generators;
pub mod polypaint_tools;
pub mod geometry_payload;
pub mod render_delegate;
pub mod high_poly_pipeline;
pub mod mandelbulb;
pub mod imm_library;
pub mod insert_mesh;
pub mod loose_parts;
pub mod mask_extract;
pub mod mask_blur_sharpen;
pub mod mesh_poke;
pub mod morph_target;
pub mod noise_displace;
pub mod noise_maker;
pub mod polypaint;
pub mod pose_brush;
pub mod pose_space_deform;
pub mod proximity_weld;
pub mod ridge_sharpen;
pub mod sculpt_history;
pub mod smooth_region;
pub mod snake_hook;
pub mod stroke_mirror;
pub mod symmetrize;
pub mod sculpt_layer_ops;
pub mod stroke_jitter;
pub mod stroke_path;
pub mod surface_jitter;
pub mod stencil_mask;
pub mod polypaint_projection;
pub mod smoothing_groups;
pub mod spatial_hash;
pub mod surface_dynamics;
pub mod topo_smooth;
pub mod triangles_to_quads;
pub mod trim_brush;
pub mod uv_island_mask;
pub mod uv_seam_tools;
pub mod uv_smooth;
pub mod vertex_ao_mask;
pub mod volume_displace;
pub mod voxel_remesh;
pub mod wall_thickness;
pub mod sculpt;
pub mod sculpt_advanced;
pub mod sculpt_surface_brushes;
pub mod sculpt_dyntopo;
pub mod sculpt_layers;
pub mod sdf;
pub mod selection_queries;
pub mod sheet_metal;
pub mod sketch;
pub mod slicer;
pub mod rational_nurbs;
pub mod spline;
pub mod stroke;
pub mod subd_nurbs;
pub mod subdivision;
pub mod texture_bake;
pub mod texture_paint;
pub mod triangulation;
pub mod trimmed_nurbs;
pub mod uv;
pub mod uv_atlas;
pub mod validation;
pub mod xpbd_cloth;
pub mod zremesh_guides;

pub use analysis::MeshAnalysisReport;
pub use assembly::{
    analyze_assembly_mobility, check_mesh_clash, triangle_triangle_intersection, AssemblyBody,
    AssemblyMobilityReport, AssemblySolver, BodyKinematicStatus, ClashResult, ClashType,
    CollisionMesh, ExplodedStep, ExplodedTrailLine, ExplodedView, KinematicMate, MateAlignment,
    MateConnector, MateType, MobilityClassification,
};
pub use boolean::BooleanOp;
pub use cad_audit::{
    audit_cad_model, audit_mesh_topology, compute_mass_properties, run_kernel_benchmarks,
    CadAuditConfig, CadAuditReport, CadBenchmarkReport, CadCertificationGrade, CadMassProperties,
    CadTopologyAudit, MaterialDensity, SubsystemBenchmarkMetric,
};
pub use cam::{
    generate_3d_surfacing_toolpath, generate_adaptive_roughing_toolpath,
    generate_drilling_toolpath, generate_facing_toolpath, CamOpSettings, CamOperationType,
    CncMotionType, CncTool, CncToolType, CncToolpath, CncToolpathPoint, GCodeConfig, GCodeDialect,
    GCodePostProcessor,
};
pub use corner_table::{
    CornerBrushType, CornerSculptBrush, CornerTable, CORNER_TABLE_AUTO_TIER_FACES,
};
pub use csg_brush::{CsgBrush, CsgBrushShape, CsgBrushTree, CsgOp};
pub use spline_cage::{SplineCage, SplineEdge, SplineLoop};
pub use voxel_grid::VoxelGrid;
pub use teddy_inflate::inflate_2d_silhouette;
pub use photo_match::{intersect_lines_2d, solve_two_vanishing_point_camera, PhotoMatchResult};
pub use decimate::{decimate_mesh, DecimateModifier, SymmQuadric};
pub use design_table::{
    BinaryOp, DesignConfiguration, DesignTable, Expr, ExpressionError, Lexer, LexerError, Parser,
    Token, UnaryOp, UnitType, VariableDefinition, VariableEnvironment,
};
pub use diagnostics::{
    ContinuityClass, CurvatureColorMap, CurvatureNeedle, SeamContinuityReport,
    SurfaceCurvatureSample,
};
pub use differential::{
    CotangentWeights, GeodesicDistanceResult, GeodesicHeatSolver, HarmonicFieldSolver,
    MeanCurvatureFlow, SparseSymMatrix,
};
pub use drafting::{
    CenterMark, DiameterDimension, DrawingSheet, DrawingView, FeatureControlFrame,
    GdtCharacteristic, HlrEdgeSegment, HlrEngine, HlrLineStyle, LinearDimension, MaterialCondition,
    ProjectionStandard, SheetFormat, TitleBlock, ViewCamera, ViewType,
};
pub use face_sets::{FaceSet, FaceSetRegistry, PALETTE};
pub use fea::{
    AppliedLoad, FeaConfig, FeaMaterial, FeaReport, FeaSolver, MaterialPreset, SupportConstraint,
    SupportType, Tet4Element, TetMesh,
};
pub use fluid_sph::{FluidParticle, SphFluidSimulator, SphSettings};
pub use gaussian_splat::{GaussianCloud, GaussianSplat};
pub use generative::{
    FilterNeighbor, GenerativeReconstructor, LatticeConfig, LatticeType, OptimizationStepRecord,
    SimpOptimizer, SpatialSensitivityFilter, TopologyOptimizationConfig,
    TopologyOptimizationReport,
};
pub use groom::{
    eval_hair_color_gradient, eval_kajiya_kay_bsdf, GroomBrush, GroomSettings, GroomSystem,
    HairBsdfParams, HairGuide, HairStrand,
};
pub use half_face::{
    CellHandle, FaceHandle, HalfEdgeHandle, HalfFaceBuilder, HalfFaceHandle, HalfFaceMesh,
    IfsAdjacencyCache, IndexedFaceSet, SeedDistribution, VertexHandle, VolumetricBoundaryExtractor,
    VolumetricCell, VolumetricHalfEdge, VolumetricHalfFace, VolumetricVertex,
    VoronoiFractureConfig, VoronoiFractureEngine,
};
pub use io::{export_scene_meshes_to_3mf, PlmbMetadata, PlmbVersion, PLMB_MAGIC};
pub use kernel_bridge::{
    BridgeAuditReport, BridgeContainer, BridgeOptions, KernelRepresentation,
    UniversalGeometryBridge,
};
pub use kitbash::{Kitbash, KitbashHardwareType};
pub use lsystem::{LSystem, LSystemPreset};
pub use mechanical::{
    AnsiChainSize, FastenerBuilder, FastenerParams, FastenerType, GearParams, GearType,
    InvoluteGearBuilder, MetricThreadSize, SprocketBuilder, SprocketParams, ThreadMode,
};
pub use mesh::{
    Edge, EdgeKey, Face, FaceKey, HalfEdge, HalfEdgeKey, Mesh, MeshError, MeshManifoldReport,
    Vertex, VertexGroup, VertexKey,
};
pub use meshlet::{
    FrustumPlanes, Meshlet, MeshletBuilder, MeshletClusterMesh, MeshletConfig, MeshletCuller,
    MeshletDag, MeshletDagBuilder, MeshletDagConfig, MeshletDagCut, MeshletDagCutEvaluator,
    MeshletDagLevel, MeshletDagNode, MeshletStats, MeshletViewParams,
};
pub use modifiers::{
    ArrayMode, ArrayModifier, BevelModifier, BooleanModifier, ClothModifier, ClothParticle,
    CurveModifier, DeformAxis, DisplaceModifier, LatticeModifier, MirrorAxis, MirrorModifier,
    Modifier, ModifierStack, MorphTarget, MorpherModifier, Particle, ParticleRenderShape,
    ParticleSystemModifier, RadialAxis, RemeshModifier, ScrewModifier, ShrinkwrapMethod,
    ShrinkwrapModifier, SimpleDeformMethod, SimpleDeformModifier, SkinBone, SkinEnvelopeModifier,
    SkinModifier, SmoothModifier, SolidifyModifier, SubdivideModifier, TaperModifier,
    TransformModifier, TriangulateModifier, VdbBooleanModifier, WeightedNormalMode,
    WeightedNormalModifier, WeldModifier, WireframeModifier,
};
pub use mold::{
    analyze_draft_angles, extract_parting_lines, generate_mold_plates, DraftAnalysisReport,
    DraftClassification, FaceDraftInfo, MoldSplitResult, MoldToolingConfig, PartingLineReport,
    PartingLoop, PlasticShrinkageMaterial,
};
pub use multires::{MultiresLevel, MultiresMesh};
pub use multires_compact::{CompactMultiresLevel, CompactMultiresStack};
pub use openvdb::{
    create_level_set_box, create_level_set_capsule, create_level_set_sphere,
    create_level_set_torus, mesh_to_level_set, vdb_close_gaps, vdb_crop_plane, vdb_csg_boolean,
    vdb_dilate, vdb_erode, vdb_hollow_shell, vdb_open_despike, vdb_smooth_filter,
    vdb_symmetrize_axis, vdb_symmetrize_x, LevelSetConfig, NanoGridBuffer, NanoGridHeader,
    NanoPackedBrick, VdbBooleanOp, VdbGrid, VdbGridType, VdbLeafBrick, VolumeGenerators,
    VolumetricSample, BRICK_DIM, BRICK_SIZE, NANOVDB_MAGIC, NANOVDB_VERSION_MAJOR,
    NANOVDB_VERSION_MINOR,
};
pub use operators::{
    bevel::BevelProfile, CableGenerator, CoonsPatchType, CurvatureTensor, CutPoint,
    FieldRemeshSettings, FilletContinuity, FilletMode, NgonMethod, QuadMethod,
    RollingBallFilletSettings, ShellDirection, ShellSettings, SymmetrizeDirection, WeldStyle,
};
pub use plugin::{
    PluginError, PluginRegistry, PlumbMeshBuffer, PlumbPlugin, PlumbPluginDescriptor,
    PlumbPluginHeader, PlumbPluginType, PLUMB_PLUGIN_API_VERSION, PLUMB_PLUGIN_MAGIC,
};
pub use primitives::{CapFillType, Primitives};
pub use quadriflow::{CrossField4RoSy, QuadriflowSettings};
pub use retopo_guides::{
    compute_target_quad_count, retopologize_with_guides, GuideRetopoSettings, RetopoGuideCurve,
    RetopoTargetDensity,
};
pub use radial_edge::{
    RadialEdge, RadialEdgeAudit, RadialEdgeBuilder, RadialEdgeHandle, RadialEdgeMesh,
    RadialEdgeUse, RadialEdgeUseHandle, RadialFace, RadialFaceHandle, RadialLoop, RadialLoopHandle,
    RadialVertex, RadialVertexHandle, WingedEdge, WingedEdgeMesh, WingedFace, WingedVertex,
};
pub use raycast::RaycastHit;
pub use brush_curve::BrushCurve;
pub use gradient_mask::{
    blend_mask, HeightGradientSettings, LinearGradientSettings, MaskBlend,
    RadialGradientSettings, ViewAngleMaskSettings,
};
pub use pivot_ops::{PivotMode, PivotReport};
pub use stroke_path::{PathSample, StrokePath};
pub use render_turntable::TurntableSettings;
pub use path_deform::PathDeformSettings;
pub use cage_deform::CageBinding;
pub use mesh_bisect::{BisectResult, BisectSettings};
pub use proximity_weld::{ProximityWeldSettings, WeldResult};
pub use smoothing_groups::SmoothingGroups;
pub use edge_flow::EdgeFlowSettings;
pub use mesh_decal::{DecalResult, DecalSettings};
pub use fiber_mesh::FiberMeshSettings;
pub use mesh_warp::{MeshWarpSettings, WarpPoint};
pub use uv_atlas::{AtlasPackSettings, AtlasResult, IslandPlacement, UvIsland, UvRect};
pub use pose_space_deform::{DrivePose, JointPose, PsdSolver, VertexDelta};
pub use imm_library::{IMMLibrary, IMMSettings, IMMShape};
pub use array_mesh::{ArrayMeshMode, ArrayMeshResult, ArrayMeshSettings};
pub use mesh_shrinkwrap::{ShrinkwrapResult, ShrinkwrapSettings};
pub use mesh_slice::{SliceResult, SliceSettings};
pub use mesh_solidify::{SolidifyResult, SolidifySettings};
pub use mirror_weld::{MirrorWeldResult, MirrorWeldSettings};
pub use nonlinear_deform::{NonlinearDeformKind, NonlinearDeformSettings};
pub use panel_loops::{PanelLoopResult, PanelLoopSettings};
pub use mask_blur_sharpen::{MaskFilterOp, MaskFilterSettings};
pub use mesh_poke::{PokeResult, PokeSettings};
pub use wall_thickness::{WallThicknessReport, WallThicknessSettings};
pub use attribute_transfer::{AttributeTransferResult, AttributeTransferSettings};
pub use edge_subdivide::FlatSubdivideResult;
pub use uv_smooth::UvSmoothSettings;
pub use mesh_align::{MeshAlignMode, MeshAlignResult};
pub use polygroup_ops::{PolygroupMode, PolygroupResult};
pub use vertex_ao_mask::{VertexAoResult, VertexAoSettings};
pub use face_inset::{FaceInsetResult, FaceInsetSettings};
pub use polygroup_filter::PolygroupFilterResult;
pub use surface_jitter::SurfaceJitterSettings;
pub use polypaint_generators::PolypaintCurvatureSettings;
pub use ridge_sharpen::{RidgeSharpenResult, RidgeSharpenSettings};
pub use stencil_mask::{StencilImage, StencilProjection, StencilSettings};
pub use volume_displace::{VolumeDisplaceSettings, VolumeNoiseType};
pub use zremesh_guides::{GuideMode, GuideNetwork, GuideStroke};
pub use polypaint_projection::{PaintProjection, PolyPaintProjectionSettings, ProjectionImage};
pub use brush_dynamics::{
    AccumulateMode, BrushDynamics, BrushJitter, BrushSpacing, StrokeFade, VelocityDynamics,
};
pub use dynamesher::DynaMeshSettings;
pub use texture_bake::{BakeChannel, BakeSettings};
pub use insert_mesh::InsertMeshSettings;
pub use loose_parts::merge_meshes;
pub use triangles_to_quads::QuadTopologyReport;
pub use morph_target::{SculptMorphTarget, SculptMorphTargetStack};
pub use noise_displace::{NoiseDisplaceSettings, NoiseType};
pub use noise_maker::{NoiseMakerSettings, NoiseMakerType};
pub use polypaint::{PolyPaintMode, PolyPaintSettings};
pub use pose_brush::{FfdCage, PoseBrush};
pub use sculpt_history::SculptHistory;
pub use alpha_stamp::AlphaStamp;
pub use cloth_sculpt::ClothSculptSettings;
pub use boundary_ops::find_boundary_loops;
pub use deferred_normals::DeferredNormalsQueue;
pub use mesh_repair::MeshRepairReport;
pub use spatial_hash::SpatialHash;
pub use brush_preset::{BrushPreset, BrushPresetCatalog};
pub use edge_loop_select::{select_edge_loop, select_edge_ring};
pub use height_map::HeightMapData;
pub use stroke_jitter::{
    apply_stroke_jitter, lazy_mouse_smooth, stroke_spacing_resample, StrokeJitterSettings,
};
pub use geodesic_mask::geodesic_distances;
pub use mesh_analytics::{analyze_mesh, MeshAnalyticsReport};
pub use stroke_mirror::StrokeMirrorSettings;
pub use sculpt::{BrushAlphaTexture, BrushFalloff, LazyMouse, SculptBrush, SculptSettings};
pub use sculpt_dyntopo::{DyntopoDetailMode, DyntopoMode, DyntopoSettings, DyntopoStats};
pub use sculpt_layers::{SculptLayer, SculptLayerBlendMode, SculptLayerStack};
pub use sdf::{
    smooth_difference, smooth_max, smooth_min, DualContouringConfig, DualContouringExtractor,
    HermitePoint, QefSolver, SdfBooleanOp, SdfDomainOp, SdfNode, SdfPrimitive,
};
pub use sheet_metal::{
    BaseFlangeSettings, BendDirection, BendReliefType, EdgeFlangeSettings, FlatBendLine,
    FlatPattern, SheetBend, SheetMetalBuilder, SheetMetalParams,
};
pub use sketch::{
    extract_dimension_callouts, extrude_sketch, import_dxf_into_sketch, import_svg_into_sketch,
    loft_sketches, revolve_sketch, sketch_to_splines, solve_sketch, sweep_sketch_along_points, ConstraintId, ConstraintType, DimensionCallout,
    DimensionType, Sketch, SketchArc, SketchCircle, SketchConstraint, SketchEntity,
    SketchEntityId, SketchLine, SketchPoint, SketchPointId, SolverConfig, SolverStatus, Workplane,
};
pub use slicer::{InfillPattern, SlicedLayer, SlicerSettings, ToolpathSegment};
pub use spline::{BezierPoint, HandleType, ProfileShape, Spline};
pub use stroke::{Axis3D, RadialSymmetry, StrokeMode, VdmPreset, VdmStamp};
pub use subd_nurbs::{convert_mesh_to_nurbs_patches, export_subd_nurbs_step, BicubicNurbsPatch};
pub use subdivision::CatmullClarkModifier;
pub use texture_paint::{PaintBlendMode, PaintChannel, PaintTexture, TexturePaintBrush};
pub use triangulation::{GpuVertex, RenderMesh, ShadingMode, SubMeshRange};
pub use trimmed_nurbs::{SurfaceIntersectionPoint, TrimmedNurbsPatch};
pub use bone_dynamics::{
    BoneDynamicsController, BoneDynamicsSettings, BoneSpringState, DampingMode,
    simulate_bone_spring,
};
pub use metaball::{MetaElement, MetaElementKind, MetaballField};
pub use ocean_sim::{
    generate_ocean_mesh, simulate_ocean_step, GerstnerWave, OceanSettings, OceanState,
    OceanVertex,
};
pub use render_delegate::{
    RenderAovKind, RenderCameraSnapshot, RenderEngineKind, RenderFrameOutput,
    RenderLightKind, RenderLightSnapshot, RenderPrimitiveSnapshot, RenderSceneSnapshot,
};
pub use uv::ProjectionAxis;
pub use xpbd_cloth::{
    SphereCollider, XpbdBendingConstraint, XpbdClothSimulator, XpbdDistanceConstraint, XpbdParticle,
};

#[cfg(test)]
mod tests;
