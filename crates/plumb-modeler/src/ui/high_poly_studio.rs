//! High-Poly & SubD Pipeline Studio Window for `plumb-modeler` (v1.80.0).
//!
//! Bridges blockout primitives -> fused watertight high-res surface -> clean quad
//! retopology + shrinkwrap projection -> SubD + weighted normals.

use std::cell::RefCell;
use std::sync::Arc;

use app::state::AppState;
use core_math::{Transform, Vec3};
use geo_kernel::geometry_payload::{GeometryHandle, GeometryPayload, SoaMesh};
use geo_kernel::high_poly_pipeline::{
    fuse_primitives_remesh_polish, retopo_and_project, FuseRemeshConfig, RetopoProjectConfig,
};
use geo_kernel::mandelbulb::{
    generate_mandelbulb_mesh, MandelbulbDisplaceModifier, MandelbulbParams,
};
use geo_kernel::meshlet::{MeshletDagConfig, MeshletDagCutEvaluator, MeshletViewParams};
use geo_kernel::modifiers::generate::{
    AutoSmoothMode, AutoSmoothModifier, BevelModifier, MicroDetailModifier, MicroDetailPattern,
    SubdivideModifier,
};
use graph_engine::{NodeData, SceneNode};

struct HighPolyStudioState {
    open: bool,
    fuse_config: FuseRemeshConfig,
    retopo_config: RetopoProjectConfig,
    crease_angle_deg: f32,
    subdiv_levels: u32,
    bevel_width: f32,
    micro_pattern: MicroDetailPattern,
    micro_freq: f32,
    micro_amp: f32,
    micro_octaves: u32,
    target_error_px: f32,
    mandelbulb_params: MandelbulbParams,
    mandelbulb_disp_strength: f32,
}

impl Default for HighPolyStudioState {
    fn default() -> Self {
        Self {
            open: false,
            fuse_config: FuseRemeshConfig::default(),
            retopo_config: RetopoProjectConfig::default(),
            crease_angle_deg: 35.0,
            subdiv_levels: 2,
            bevel_width: 0.04,
            micro_pattern: MicroDetailPattern::FbmNoise,
            micro_freq: 6.0,
            micro_amp: 0.03,
            micro_octaves: 4,
            target_error_px: 1.0,
            mandelbulb_params: MandelbulbParams::default(),
            mandelbulb_disp_strength: 0.08,
        }
    }
}

thread_local! {
    static HIGH_POLY_STUDIO: RefCell<HighPolyStudioState> = RefCell::new(HighPolyStudioState::default());
}

pub fn open_high_poly_studio() {
    HIGH_POLY_STUDIO.with(|c| c.borrow_mut().open = true);
}

pub fn toggle_high_poly_studio() {
    HIGH_POLY_STUDIO.with(|c| {
        let mut s = c.borrow_mut();
        s.open = !s.open;
    });
}

pub fn is_high_poly_studio_open() -> bool {
    HIGH_POLY_STUDIO.with(|c| c.borrow().open)
}

/// Fuses all visible mesh nodes (with their world transforms baked) via Voxel Remesh + Polish.
pub fn run_fuse_visible_primitives(state: &mut AppState, config: &FuseRemeshConfig) {
    let mut parts = Vec::new();
    for node in state.scene.nodes.values() {
        if !node.visible {
            continue;
        }
        if let NodeData::Mesh { base_mesh, .. } = &node.data {
            let mut m = base_mesh.clone();
            let mat = node.world_matrix;
            for v in m.vertices.values_mut() {
                v.position = mat.transform_point3(v.position);
            }
            m.update_normals();
            parts.push(m);
        }
    }
    if parts.is_empty() {
        state.set_status_message("No visible mesh primitives to fuse");
        return;
    }
    match fuse_primitives_remesh_polish(&parts, config) {
        Ok(fused) => {
            let id = state
                .scene
                .add_node(SceneNode::new_mesh("Fused_HighPoly", Transform::IDENTITY, fused));
            state.selected_node = Some(id);
            state.sync_gpu_meshes();
            state.set_status_message("Fused visible primitives via Voxel Remesh + Polish");
        }
        Err(err) => state.set_status_message(format!("Fuse failed: {err}")),
    }
}

/// Retopologizes the selected mesh into clean quads and shrinkwrap-projects onto the source.
pub fn run_retopo_and_project_selected(state: &mut AppState, config: &RetopoProjectConfig) {
    let Some(sel_id) = state.selected_node else {
        state.set_status_message("Select a mesh first");
        return;
    };
    let source = state.scene.nodes.get(sel_id).and_then(|n| {
        if let NodeData::Mesh { base_mesh, .. } = &n.data {
            Some(base_mesh.clone())
        } else {
            None
        }
    });
    let Some(src_mesh) = source else {
        return;
    };
    match retopo_and_project(&src_mesh, config) {
        Ok(projected) => {
            let id = state
                .scene
                .add_node(SceneNode::new_mesh("Retopo_Projected", Transform::IDENTITY, projected));
            state.selected_node = Some(id);
            state.sync_gpu_meshes();
            state.set_status_message("Auto-Retopo + Shrinkwrap Project complete");
        }
        Err(err) => state.set_status_message(format!("Retopo failed: {err}")),
    }
}

/// Applies crease weight to currently selected edges (or auto-creases by dihedral angle).
pub fn apply_edge_crease_or_auto(state: &mut AppState, weight: Option<f32>, angle_deg: f32) {
    let Some(sel_id) = state.selected_node else {
        return;
    };
    let mut updated = false;
    if let Some(node) = state.scene.nodes.get_mut(sel_id) {
        if let NodeData::Mesh {
            base_mesh,
            modifier_stack,
            ..
        } = &mut node.data
        {
            if let Some(w) = weight {
                let w = w.clamp(0.0, 1.0);
                for &ek in &state.selected_edges {
                    if let Some(edge) = base_mesh.edges.get_mut(ek) {
                        edge.crease_weight = w;
                    }
                }
                updated = true;
            } else {
                base_mesh.auto_crease_by_angle(angle_deg);
                updated = true;
            }
            modifier_stack.mark_dirty();
        }
    }
    if updated {
        state.sync_gpu_meshes();
        state.set_status_message("Updated edge crease weights");
    }
}

/// Adds a non-destructive `AutoSmoothModifier` to the selected mesh's modifier stack.
pub fn add_weighted_normals_modifier(state: &mut AppState, mode: AutoSmoothMode) {
    let Some(sel_id) = state.selected_node else {
        return;
    };
    if let Some(node) = state.scene.nodes.get_mut(sel_id) {
        if let NodeData::Mesh { modifier_stack, .. } = &mut node.data {
            modifier_stack.add_modifier(Box::new(AutoSmoothModifier::new(mode)));
            state.sync_gpu_meshes();
            state.set_status_message("Added Weighted Normals modifier");
        }
    }
}

/// Virtualizes the selected mesh into a Nanite-style hierarchical `MeshletDag` payload.
pub fn virtualize_selected_to_meshlet_dag(state: &mut AppState) {
    let Some(sel_id) = state.selected_node else {
        state.set_status_message("Select a mesh first");
        return;
    };
    let Some(node) = state.scene.nodes.get_mut(sel_id) else {
        return;
    };
    let soa = match &mut node.data {
        NodeData::Mesh {
            base_mesh,
            modifier_stack,
            ..
        } => {
            let evaluated = modifier_stack.evaluate(base_mesh).unwrap_or(base_mesh);
            SoaMesh::from_half_edge(evaluated)
        }
        _ => return,
    };
    let dag = soa.build_meshlet_dag(MeshletDagConfig::default());
    let cluster_count = dag.nodes.len();
    let level_count = dag.levels.len();
    node.shared_geometry = Some(GeometryHandle::new(GeometryPayload::Meshlet(Arc::new(dag))));
    state.set_status_message(format!(
        "Virtualized mesh into Meshlet DAG ({cluster_count} clusters across {level_count} LOD levels)"
    ));
}

/// Creates a zero-copy shared instance of the selected node.
pub fn instantiate_selected_shared(state: &mut AppState) {
    let Some(sel_id) = state.selected_node else {
        state.set_status_message("Select a mesh first");
        return;
    };
    if let Some(new_id) = state
        .scene
        .instantiate_shared(sel_id, "Shared_Instance", Vec3::new(2.5, 0.0, 0.0))
    {
        state.selected_node = Some(new_id);
        state.sync_gpu_meshes();
        state.set_status_message("Created zero-copy shared GeometryHandle instance");
    }
}

/// Spawns a 3D Mandelbulb fractal mesh with orbit-trap vertex colors.
pub fn spawn_mandelbulb_fractal(state: &mut AppState, params: &MandelbulbParams) {
    let mesh = generate_mandelbulb_mesh(params);
    let id = state
        .scene
        .add_node(SceneNode::new_mesh("Mandelbulb_Fractal", Transform::IDENTITY, mesh));
    state.selected_node = Some(id);
    state.sync_gpu_meshes();
    state.set_status_message(format!(
        "Generated Mandelbulb (power {:.1}, {} iters, res {})",
        params.power, params.iterations, params.resolution
    ));
}

/// Spawns a live GPU-raymarched Mandelbulb SDF node (rendered via `HybridSdfPass` at infinite res).
pub fn spawn_live_gpu_mandelbulb(state: &mut AppState, radius: f32) {
    let sdf = geo_kernel::sdf::SdfNode::Primitive(geo_kernel::sdf::SdfPrimitive::Mandelbulb {
        power: 8.0,
        iterations: 8,
        bailout: 2.0,
        radius: radius.max(0.1),
        color: [0.45, 0.72, 0.92],
    });
    let handle = GeometryHandle::new(GeometryPayload::Sdf(Arc::new(sdf)));
    let id = state.scene.add_node(SceneNode::new_shared_instance(
        "GPU_Mandelbulb_SDF",
        Transform::IDENTITY,
        handle,
    ));
    state.selected_node = Some(id);
    state.sync_gpu_meshes();
    state.set_status_message("Spawned Live GPU-Raymarched Mandelbulb (HybridSdfPass)");
}

/// Draws the floating High-Poly & SubD Pipeline Studio window when open.
pub fn draw_high_poly_studio_window(state: &mut AppState) {
    let open = is_high_poly_studio_open();
    if !open {
        return;
    }

    let ctx = state.egui_ctx.clone();
    let tokens = app::ui::theme::ThemeTokens::from_preset(state.current_theme);
    let mut keep_open = true;

    egui::Window::new("High-Poly & SubD Pipeline")
        .open(&mut keep_open)
        .default_width(340.0)
        .resizable(true)
        .frame(tokens.floating_frame(&ctx, egui::Margin::same(8.0)))
        .show(&ctx, |ui| {
            HIGH_POLY_STUDIO.with(|cell| {
                let mut s = cell.borrow_mut();

                ui.heading("1. Fuse Blockout Primitives");
                ui.add(
                    egui::Slider::new(&mut s.fuse_config.voxel_size, 0.02..=0.5)
                        .text("Voxel Size"),
                );
                ui.add(
                    egui::Slider::new(&mut s.fuse_config.polish_iterations, 0..=12)
                        .text("Polish Passes"),
                );
                ui.checkbox(&mut s.fuse_config.weighted_normals, "Weighted Normals");
                if ui.button("Fuse Visible -> Remesh -> Polish").clicked() {
                    run_fuse_visible_primitives(state, &s.fuse_config);
                }

                ui.separator();
                ui.heading("2. Hard-Surface SubD & Creases");
                ui.add(egui::Slider::new(&mut s.subdiv_levels, 1..=4).text("SubD Levels"));
                ui.add(egui::Slider::new(&mut s.bevel_width, 0.005..=0.25).text("Bevel Width"));
                ui.horizontal(|ui| {
                    if ui.button("+ Bevel").clicked() {
                        if let Some(id) = state.selected_node {
                            if let Some(node) = state.scene.nodes.get_mut(id) {
                                if let NodeData::Mesh { modifier_stack, .. } = &mut node.data {
                                    modifier_stack.add_modifier(Box::new(BevelModifier::new(
                                        s.bevel_width,
                                    )));
                                    state.sync_gpu_meshes();
                                }
                            }
                        }
                    }
                    if ui.button("+ SubD").clicked() {
                        if let Some(id) = state.selected_node {
                            if let Some(node) = state.scene.nodes.get_mut(id) {
                                if let NodeData::Mesh { modifier_stack, .. } = &mut node.data {
                                    modifier_stack
                                        .add_modifier(Box::new(SubdivideModifier::new(s.subdiv_levels)));
                                    state.sync_gpu_meshes();
                                }
                            }
                        }
                    }
                    if ui.button("+ Weighted Normals").clicked() {
                        add_weighted_normals_modifier(state, AutoSmoothMode::AreaWeighted);
                    }
                });

                ui.add(
                    egui::Slider::new(&mut s.crease_angle_deg, 10.0..=80.0)
                        .text("Auto-Crease °"),
                );
                ui.horizontal(|ui| {
                    if ui.button("Auto-Crease Angle").clicked() {
                        apply_edge_crease_or_auto(state, None, s.crease_angle_deg);
                    }
                    if ui.button("Crease Sel (1.0)").clicked() {
                        apply_edge_crease_or_auto(state, Some(1.0), s.crease_angle_deg);
                    }
                    if ui.button("Clear Sel").clicked() {
                        apply_edge_crease_or_auto(state, Some(0.0), s.crease_angle_deg);
                    }
                });

                ui.separator();
                ui.heading("3. Auto-Retopo & Project");
                ui.add(
                    egui::Slider::new(&mut s.retopo_config.target_quads, 100..=10_000)
                        .text("Target Quads"),
                );
                ui.add(
                    egui::Slider::new(&mut s.retopo_config.subdiv_iterations, 0..=3)
                        .text("Project SubD"),
                );
                if ui.button("Auto-Retopo (QuadriFlow) + Shrinkwrap").clicked() {
                    run_retopo_and_project_selected(state, &s.retopo_config);
                }

                ui.separator();
                ui.heading("4. Micro-Detail & Billion-Poly Virtualization");
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut s.micro_pattern, MicroDetailPattern::FbmNoise, "FBM");
                    ui.selectable_value(&mut s.micro_pattern, MicroDetailPattern::RidgedScars, "Ridged");
                    ui.selectable_value(&mut s.micro_pattern, MicroDetailPattern::CellularVoronoi, "Voronoi");
                    ui.selectable_value(&mut s.micro_pattern, MicroDetailPattern::SciFiPanels, "Panels");
                });
                ui.add(egui::Slider::new(&mut s.micro_freq, 0.5..=30.0).text("Detail Freq"));
                ui.add(egui::Slider::new(&mut s.micro_amp, 0.001..=0.25).text("Detail Amp"));
                ui.add(egui::Slider::new(&mut s.micro_octaves, 1..=8).text("Octaves"));
                if ui.button("+ Micro-Detail Displace (SoA)").clicked() {
                    if let Some(id) = state.selected_node {
                        if let Some(node) = state.scene.nodes.get_mut(id) {
                            if let NodeData::Mesh { modifier_stack, .. } = &mut node.data {
                                modifier_stack.add_modifier(Box::new(MicroDetailModifier::new(
                                    s.micro_pattern,
                                    s.micro_freq,
                                    s.micro_amp,
                                    s.micro_octaves,
                                )));
                                state.sync_gpu_meshes();
                            }
                        }
                    }
                }

                ui.add(egui::Slider::new(&mut s.target_error_px, 0.25..=4.0).text("LOD Error (px)"));
                ui.horizontal(|ui| {
                    if ui.button("Virtualize Meshlet DAG").clicked() {
                        virtualize_selected_to_meshlet_dag(state);
                    }
                    if ui.button("Instantiate Shared").clicked() {
                        instantiate_selected_shared(state);
                    }
                });
                if ui
                    .button("Bake High-Poly -> Low-Poly Maps (Normal/AO/Curvature)...")
                    .clicked()
                {
                    if state.bake_state.high_poly_node.is_none() {
                        state.bake_state.high_poly_node = state.selected_node;
                    }
                    state.bake_state.show_dialog = true;
                }
                if let Some(sel_id) = state.selected_node {
                    if let Some(node) = state.scene.nodes.get(sel_id) {
                        if let Some(handle) = &node.shared_geometry {
                            if let GeometryPayload::Meshlet(dag) = handle.payload() {
                                let view = MeshletViewParams {
                                    eye_pos: state.camera.eye_position(),
                                    fov_y_rad: state.camera.fov_y,
                                    viewport_height_px: 1080.0,
                                    target_error_px: s.target_error_px,
                                };
                                let cut = MeshletDagCutEvaluator::evaluate_cut(dag, &view);
                                ui.label(format!(
                                    "DAG: {} clusters ({} LODs) | Active Cut: {} clusters ({} tris)",
                                    dag.nodes.len(),
                                    dag.levels.len(),
                                    cut.selected_node_ids.len(),
                                    cut.active_triangles
                                ));
                            }
                        }
                    }
                }

                ui.separator();
                ui.heading("5. 3D Mandelbulb Fractal Lab");
                ui.add(
                    egui::Slider::new(&mut s.mandelbulb_params.power, 2.0..=16.0)
                        .text("Power (n)"),
                );
                ui.add(
                    egui::Slider::new(&mut s.mandelbulb_params.iterations, 2..=16)
                        .text("Iterations"),
                );
                ui.add(
                    egui::Slider::new(&mut s.mandelbulb_params.scale, 0.3..=5.0)
                        .text("Scale"),
                );
                ui.add(
                    egui::Slider::new(&mut s.mandelbulb_params.resolution, 24..=96)
                        .text("Bake Res"),
                );
                ui.add(
                    egui::Slider::new(&mut s.mandelbulb_disp_strength, -0.3..=0.3)
                        .text("Displace Amp"),
                );
                ui.horizontal(|ui| {
                    if ui.button("Spawn Mandelbulb Mesh").clicked() {
                        spawn_mandelbulb_fractal(state, &s.mandelbulb_params);
                    }
                    if ui.button("Spawn Live GPU SDF").clicked() {
                        spawn_live_gpu_mandelbulb(state, s.mandelbulb_params.scale);
                    }
                });
                if ui.button("+ Mandelbulb Displace (SoA)").clicked() {
                    if let Some(id) = state.selected_node {
                        if let Some(node) = state.scene.nodes.get_mut(id) {
                            if let NodeData::Mesh { modifier_stack, .. } = &mut node.data {
                                modifier_stack.add_modifier(Box::new(
                                    MandelbulbDisplaceModifier::new(
                                        s.mandelbulb_params.power,
                                        s.mandelbulb_params.iterations,
                                        s.mandelbulb_params.scale,
                                        s.mandelbulb_disp_strength,
                                    ),
                                ));
                                state.sync_gpu_meshes();
                            }
                        }
                    }
                }
            });
        });

    if !keep_open {
        HIGH_POLY_STUDIO.with(|c| c.borrow_mut().open = false);
    }
}
