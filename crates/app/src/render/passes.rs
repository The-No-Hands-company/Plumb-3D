//! GPU render passes (3D scene, actor glyphs, edit-mode overlay, gizmo, egui UI).

use core_math::{Mat4, Vec3};
use egui_wgpu::ScreenDescriptor;
use graph_engine::{NodeData, NodeId};
use crate::render_frame;
use crate::state::AppState;
use crate::types::{InteractionMode, SubElementLevel};

pub(super) type CurveGlyphData = (
    Mat4,
    Vec<Vec3>,
    Vec<(Vec3, Vec3, Vec3)>,
    bool,
    bool,
);

pub(super) struct FrameRenderBatch {
    pub output: wgpu::SurfaceTexture,
    pub view: wgpu::TextureView,
    pub scratch: super::scratchpad::RenderFrameScratchpad,
    pub gizmo_pos: Option<Vec3>,
}

pub(super) fn execute_passes(state: &mut AppState, batch: FrameRenderBatch) {
    let FrameRenderBatch {
        output,
        view,
        scratch,
        gizmo_pos,
    } = batch;

    // 1. Viewport 3D Geometry Pass
    if state.enable_meshlet_pipeline {
        if let Some(pipeline) = &state.meshlet_pipeline {
            let mut tel = render_viewport::MeshletTelemetry::default();
            for &(m_id, m_mat, m_col, m_pbr) in &scratch.meshlets_to_render {
                if let Some(meshlet) = state.meshlet_cache.get(&m_id) {
                    let active_meshlet = if let Some(dag) = state.meshlet_dag_cache.get(&m_id) {
                        let view_params = geo_kernel::MeshletViewParams {
                            eye_pos: state.camera.eye_position(),
                            fov_y_rad: state.camera.fov_y,
                            viewport_height_px: state.surface_config.height as f32,
                            target_error_px: state.meshlet_target_error_px,
                        };
                        let cut =
                            geo_kernel::MeshletDagCutEvaluator::evaluate_cut(dag, &view_params);
                        if let Some(node) = state.scene.nodes.get(m_id) {
                            if let NodeData::Mesh { base_mesh, .. } = &node.data {
                                let render_mesh =
                                    base_mesh.to_render_mesh(geo_kernel::ShadingMode::Flat);
                                Some(render_viewport::GpuMeshletMesh::from_dag_cut(
                                    &state.renderer.device,
                                    &render_mesh,
                                    dag,
                                    &cut,
                                ))
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    } else {
                        None
                    };

                    let meshlet_ref = active_meshlet.as_ref().unwrap_or(meshlet);
                    let color_mode = if state.meshlet_color_mode > 0 {
                        state.meshlet_color_mode
                    } else if state.meshlet_visualize_clusters {
                        1
                    } else {
                        0
                    };

                    let sub_tel = state.renderer.render_meshlets(
                        &view,
                        &state.depth_view,
                        &state.camera,
                        pipeline,
                        meshlet_ref,
                        m_mat,
                        m_col,
                        m_pbr,
                        state.meshlet_frustum_culling,
                        state.meshlet_cone_culling,
                        color_mode,
                    );
                    tel.total_clusters += sub_tel.total_clusters;
                    tel.visible_clusters += sub_tel.visible_clusters;
                    tel.frustum_culled += sub_tel.frustum_culled;
                    tel.cone_culled += sub_tel.cone_culled;
                    tel.active_triangles += sub_tel.active_triangles;
                    tel.base_triangles += sub_tel.base_triangles;
                    tel.active_dag_levels = tel.active_dag_levels.max(sub_tel.active_dag_levels);
                }
            }
            if tel.total_clusters > 0 {
                let culled = tel.total_clusters.saturating_sub(tel.visible_clusters);
                tel.culling_rate = (culled as f32 / tel.total_clusters as f32) * 100.0;
            }
            if tel.base_triangles > 0 {
                let saved = tel.base_triangles.saturating_sub(tel.active_triangles);
                tel.triangle_reduction_rate = (saved as f32 / tel.base_triangles as f32) * 100.0;
            }
            state.meshlet_telemetry = tel;
        }
    }

    // 2. Scene Actor Glyphs Pass (Lights, Cameras, Bones, Curves)
    if let Some(sdf_pass) = &state.hybrid_sdf_pass {
        let view_proj = state.camera.projection_matrix() * state.camera.view_matrix();
        let cam_pos = state.camera.eye_position();
        for node in state.scene.nodes.values() {
            if !node.visible {
                continue;
            }
            if let Some(handle) = &node.shared_geometry {
                if let geo_kernel::geometry_payload::GeometryPayload::Sdf(sdf_node) =
                    handle.payload()
                {
                    let center = node.world_matrix.transform_point3(Vec3::ZERO);
                    let scale = node.local_transform.scale.max_element().max(0.05);
                    let uniform = build_sdf_uniform(
                        sdf_node,
                        view_proj,
                        cam_pos,
                        center,
                        scale,
                    );
                    sdf_pass.render_sdf(
                        &state.renderer.device,
                        &state.renderer.queue,
                        &view,
                        &state.depth_view,
                        &uniform,
                    );
                }
            }
        }
    }

    // 2b. Live Progressive Path-Traced Viewport (`ViewportShadingMode::Rendered`)
    if state.viewport_shading == render_viewport::ViewportShadingMode::Rendered {
        crate::render::snapshot::run_progressive_viewport_pass(state, &view);
    }

    state.renderer.render_actor_glyphs(
        &view,
        &state.depth_view,
        &scratch.light_glyphs,
        &scratch.camera_glyphs,
        &scratch.joint_glyphs,
        &scratch.curve_glyphs,
    );

    // 3. Sub-Element Selection Overlay Pass (Edit Mode)
    if state.interaction_mode == InteractionMode::Edit {
        if let Some(sel_id) = state.selected_node {
            if let Some(node) = state.scene.nodes.get(sel_id) {
                if let NodeData::Mesh {
                    base_mesh,
                    modifier_stack,
                    ..
                } = &node.data
                {
                    let orig_mesh = base_mesh;
                    let on_cage_cc = state.on_cage_subd
                        && crate::input::picker::element::has_active_catmull_clark(modifier_stack);
                    let edit_mesh = crate::input::picker::element::effective_edit_mesh(
                        state.on_cage_subd,
                        orig_mesh,
                        modifier_stack,
                    );
                    let base_mesh = edit_mesh.as_ref();
                    let mut all_verts = Vec::new();
                    if state.sub_element_level == SubElementLevel::Vertex
                        && base_mesh.vertices.len() <= 15_000
                    {
                        all_verts.reserve(base_mesh.vertices.len());
                        for v in base_mesh.vertices.values() {
                            all_verts.push(node.world_matrix.transform_point3(v.position));
                        }
                    }

                    let sel_v_positions: Vec<Vec3> = state
                        .selected_vertices
                        .iter()
                        .take(10_000)
                        .filter_map(|&vk| {
                            base_mesh
                                .vertices
                                .get(vk)
                                .map(|v| node.world_matrix.transform_point3(v.position))
                        })
                        .collect();

                    let mut sel_edges_endpoints: Vec<(Vec3, Vec3)> =
                        Vec::with_capacity(state.selected_edges.len().min(15_000));
                    for &ek in state.selected_edges.iter().take(15_000) {
                        let Some(e) = base_mesh.edges.get(ek) else {
                            continue;
                        };
                        let h1 = &base_mesh.half_edges[e.half_edge];
                        let (Some(v0), Some(v1)) = (
                            base_mesh.vertices.get(h1.origin),
                            base_mesh.vertices.get(h1.target),
                        ) else {
                            continue;
                        };
                        let p0 = node.world_matrix.transform_point3(v0.position);
                        let p1 = node.world_matrix.transform_point3(v1.position);
                        if on_cage_cc {
                            if let Some(ep) = orig_mesh.catmull_clark_edge_point(ek) {
                                let ep_w = node.world_matrix.transform_point3(ep);
                                sel_edges_endpoints.push((p0, ep_w));
                                sel_edges_endpoints.push((ep_w, p1));
                                continue;
                            }
                        }
                        sel_edges_endpoints.push((p0, p1));
                    }

                    let mut sel_face_loops: Vec<Vec<Vec3>> =
                        Vec::with_capacity(state.selected_faces.len().min(10_000));
                    for &fk in state.selected_faces.iter().take(10_000) {
                        let v_keys = base_mesh.face_vertices(fk);
                        let n = v_keys.len();
                        if on_cage_cc && n >= 3 {
                            if let Some(fp) = orig_mesh.catmull_clark_face_point(fk) {
                                let fp_w = node.world_matrix.transform_point3(fp);
                                let mut sub_ok = true;
                                let mut edge_pts = Vec::with_capacity(n);
                                for i in 0..n {
                                    let a = v_keys[i];
                                    let b = v_keys[(i + 1) % n];
                                    if let Some(ep) = orig_mesh
                                        .find_edge(a, b)
                                        .and_then(|ek| orig_mesh.catmull_clark_edge_point(ek))
                                    {
                                        edge_pts.push(node.world_matrix.transform_point3(ep));
                                    } else {
                                        sub_ok = false;
                                        break;
                                    }
                                }
                                if sub_ok {
                                    for i in 0..n {
                                        if let Some(v) = base_mesh.vertices.get(v_keys[i]) {
                                            let p_w = node.world_matrix.transform_point3(v.position);
                                            let e_next = edge_pts[i];
                                            let e_prev = edge_pts[(i + n - 1) % n];
                                            sel_face_loops.push(vec![p_w, e_next, fp_w, e_prev]);
                                        }
                                    }
                                    continue;
                                }
                            }
                        }
                        let loop_pts: Vec<Vec3> = v_keys
                            .into_iter()
                            .filter_map(|vk| {
                                base_mesh
                                    .vertices
                                    .get(vk)
                                    .map(|v| node.world_matrix.transform_point3(v.position))
                            })
                            .collect();
                        sel_face_loops.push(loop_pts);
                    }

                    let creased_edges_endpoints: Vec<(Vec3, Vec3)> = base_mesh
                        .edges
                        .values()
                        .filter(|e| e.crease_weight > 0.0)
                        .filter_map(|e| {
                            let h1 = &base_mesh.half_edges[e.half_edge];
                            let p0 = base_mesh.vertices.get(h1.origin)?.position;
                            let p1 = base_mesh.vertices.get(h1.target)?.position;
                            Some((
                                node.world_matrix.transform_point3(p0),
                                node.world_matrix.transform_point3(p1),
                            ))
                        })
                        .collect();

                    let soft_selection = if state.proportional_editing {
                        gizmo_pos.map(|pos| (pos, state.proportional_radius))
                    } else {
                        None
                    };

                    state.renderer.render_sub_elements(
                        &view,
                        &state.depth_view,
                        &all_verts,
                        &sel_v_positions,
                        &sel_edges_endpoints,
                        &sel_face_loops,
                        &creased_edges_endpoints,
                        soft_selection,
                    );
                }
            }
        }
    } else if state.interaction_mode == InteractionMode::Object {
        if let Some(sel_id) = state.selected_node {
            if let Some(node) = state.scene.nodes.get(sel_id) {
                if let NodeData::Mesh { base_mesh, .. } = &node.data {
                    let mesh_edges: Vec<(Vec3, Vec3)> = if base_mesh.edges.len() <= 25_000 {
                        base_mesh
                            .edges
                            .values()
                            .filter_map(|e| {
                                let h1 = &base_mesh.half_edges[e.half_edge];
                                let p0 = base_mesh.vertices.get(h1.origin)?.position;
                                let p1 = base_mesh.vertices.get(h1.target)?.position;
                                Some((p0, p1))
                            })
                            .collect()
                    } else {
                        Vec::new()
                    };
                    let (b_min, b_max) = base_mesh.bounding_box();
                    state.renderer.render_object_selection_highlight(
                        &view,
                        &state.depth_view,
                        &mesh_edges,
                        node.world_matrix,
                        b_min,
                        b_max,
                        true,
                    );
                }
            }
        }
    }

    // 3b. Viewport Reference Image Planes (non-selectable, excluded from F12 renders)
    super::reference_planes::render_reference_planes_pass(state, &view);

    // 4. 3D Transform Gizmo Pass (Rendered at object or sub-element origin)
    if let Some(pos) = gizmo_pos {
        let gizmo_orient = state.get_gizmo_orientation();
        let active_axis = state.active_gizmo_axis.or(state.hovered_gizmo_axis);
        state.renderer.render_gizmo(
            &view,
            &state.depth_view,
            &state.camera,
            pos,
            gizmo_orient,
            state.gizmo.mode,
            active_axis,
        );
    }

    // 5. Egui GUI Overlay Pass
    let raw_input = state.egui_state.take_egui_input(&state.window);
    state.egui_ctx.begin_pass(raw_input);

    (state.ui_drawer)(state);

    let full_output = state.egui_ctx.end_pass();
    state
        .egui_state
        .handle_platform_output(&state.window, full_output.platform_output);

    let tris = state
        .egui_ctx
        .tessellate(full_output.shapes, state.egui_ctx.pixels_per_point());

    let screen_descriptor = ScreenDescriptor {
        size_in_pixels: [state.surface_config.width, state.surface_config.height],
        pixels_per_point: state.egui_ctx.pixels_per_point(),
    };

    for (id, delta) in &full_output.textures_delta.set {
        state
            .egui_renderer
            .update_texture(&state.device, &state.queue, *id, delta);
    }

    let mut encoder = state
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Egui Render Encoder"),
        });

    state.egui_renderer.update_buffers(
        &state.device,
        &state.queue,
        &mut encoder,
        &tris,
        &screen_descriptor,
    );

    {
        let mut pass = encoder
            .begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Egui Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                occlusion_query_set: None,
                timestamp_writes: None,
            })
            .forget_lifetime();

        state
            .egui_renderer
            .render(&mut pass, &tris, &screen_descriptor);
    }

    state.queue.submit(std::iter::once(encoder.finish()));
    output.present();

    for id in &full_output.textures_delta.free {
        state.egui_renderer.free_texture(id);
    }

    if state.animation.is_playing {
        state.window.request_redraw();
    }

    state.frame_scratchpad = scratch;
}

impl AppState {
    pub fn create_depth_texture(
        device: &wgpu::Device,
        config: &wgpu::SurfaceConfiguration,
    ) -> (wgpu::Texture, wgpu::TextureView) {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Depth Texture"),
            size: wgpu::Extent3d {
                width: config.width,
                height: config.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        (texture, view)
    }

    pub fn resize(&mut self, new_size: winit::dpi::PhysicalSize<u32>) {
        if new_size.width > 0 && new_size.height > 0 {
            self.surface_config.width = new_size.width;
            self.surface_config.height = new_size.height;
            self.surface.configure(&self.device, &self.surface_config);

            let (d_tex, d_view) = Self::create_depth_texture(&self.device, &self.surface_config);
            self.depth_view = d_view;
            self.depth_texture = d_tex;

            self.camera.aspect = new_size.width as f32 / new_size.height as f32;
        }
    }

    /// Streams updated vertex positions/normals for a sculpted mesh node in-place
    /// without reallocating GPU buffers, falling back to `sync_gpu_meshes` when
    /// modifiers are present or the vertex count changed.
    pub fn sync_sculpt_gpu_mesh(&mut self, node_id: NodeId) {
        let can_stream = self
            .scene
            .nodes
            .get(node_id)
            .is_some_and(|node| match &node.data {
                NodeData::Mesh { modifier_stack, .. } => modifier_stack.modifiers().is_empty(),
                _ => false,
            });
        if !can_stream {
            self.sync_gpu_meshes();
            return;
        }
        let updated = if let (Some(gpu_mesh), Some(render_mesh)) = (
            self.gpu_mesh_cache.get(&node_id),
            self.scene.evaluate_mesh_with_weights(node_id, None),
        ) {
            self.renderer
                .update_mesh_vertices(gpu_mesh, &render_mesh.vertices)
        } else {
            false
        };
        if !updated {
            self.sync_gpu_meshes();
        }
    }

    pub fn sync_gpu_meshes(&mut self) {
        self.scene.update_transforms();
        self.scene.sync_skeletons();
        self.scene.sync_curves();
        self.scene.sync_booleans();
        self.scene.sync_shrinkwraps();
        let node_ids: Vec<NodeId> = self.scene.nodes.keys().collect();

        for node_id in node_ids {
            let needs_upload = {
                if let Some(node) = self.scene.nodes.get(node_id) {
                    match &node.data {
                        NodeData::Mesh {
                            cached_render_mesh, ..
                        }
                        | NodeData::Curve {
                            cached_render_mesh, ..
                        } => {
                            cached_render_mesh.is_none()
                                || !self.gpu_mesh_cache.contains_key(&node_id)
                        }
                        _ => false,
                    }
                } else {
                    false
                }
            };

            let weight_group = if self.interaction_mode == InteractionMode::WeightPaint
                && Some(node_id) == self.selected_node
            {
                self.active_vertex_group.as_deref()
            } else {
                None
            };

            if needs_upload {
                if let Some(render_mesh) =
                    self.scene.evaluate_mesh_with_weights(node_id, weight_group)
                {
                    let gpu_mesh = self.renderer.upload_mesh(render_mesh);
                    self.gpu_mesh_cache.insert(node_id, gpu_mesh);
                } else {
                    self.gpu_mesh_cache.remove(&node_id);
                }
            }

            // Sync shared_geometry (SoaMesh / MeshletDag) for zero-copy instances & Nanite LODs
            if let Some(handle) = self
                .scene
                .nodes
                .get(node_id)
                .and_then(|n| n.shared_geometry.clone())
            {
                match handle.payload() {
                    geo_kernel::geometry_payload::GeometryPayload::Soa(soa)
                        if !self.gpu_mesh_cache.contains_key(&node_id) =>
                    {
                        let rm = soa.to_render_mesh();
                        let gpu_mesh = self.renderer.upload_mesh(&rm);
                        self.gpu_mesh_cache.insert(node_id, gpu_mesh);
                    }
                    geo_kernel::geometry_payload::GeometryPayload::Meshlet(dag)
                        if !self.meshlet_dag_cache.contains_key(&node_id) =>
                    {
                        self.meshlet_dag_cache.insert(node_id, (**dag).clone());
                        if let Some(render_mesh) =
                            self.scene.evaluate_mesh_with_weights(node_id, None)
                        {
                            let cluster_mesh = geo_kernel::MeshletBuilder::build_from_triangles(
                                &render_mesh
                                    .vertices
                                    .iter()
                                    .map(|v| Vec3::from_array(v.position))
                                    .collect::<Vec<_>>(),
                                &render_mesh
                                    .indices
                                    .as_chunks::<3>()
                                    .0
                                    .iter()
                                    .map(|&[a, b, c]| [a, b, c])
                                    .collect::<Vec<_>>(),
                                geo_kernel::MeshletConfig::default(),
                            );
                            let gpu_meshlet = render_viewport::GpuMeshletMesh::new(
                                &self.renderer.device,
                                render_mesh,
                                &cluster_mesh,
                            );
                            self.meshlet_cache.insert(node_id, gpu_meshlet);
                        }
                    }
                    _ => {}
                }
            }
        }
        self.gpu_mesh_cache
            .retain(|id, _| self.scene.nodes.contains_key(*id));
    }

    pub fn render(&mut self) {
        render_frame(self);
    }
}

fn build_sdf_uniform(
    sdf_node: &geo_kernel::sdf::SdfNode,
    view_proj: core_math::Mat4,
    cam_pos: Vec3,
    center: Vec3,
    node_scale: f32,
) -> render_viewport::SdfViewportUniform {
    use geo_kernel::sdf::{SdfNode, SdfPrimitive};
    use render_viewport::{SdfRaymarchKind, SdfViewportUniform};

    let (kind, radius, color, power, iterations, bailout) = match sdf_node {
        SdfNode::Primitive(SdfPrimitive::Mandelbulb {
            power,
            iterations,
            bailout,
            radius,
            color,
        }) => (
            SdfRaymarchKind::Mandelbulb,
            *radius * node_scale,
            *color,
            *power,
            *iterations,
            *bailout,
        ),
        SdfNode::Primitive(SdfPrimitive::BoxExact { half_extents }) => (
            SdfRaymarchKind::RoundedBox,
            half_extents.max_element() * node_scale,
            [0.72, 0.74, 0.78],
            8.0,
            8,
            2.0,
        ),
        SdfNode::Primitive(SdfPrimitive::Torus {
            major_radius,
            minor_radius,
        }) => (
            SdfRaymarchKind::Torus,
            (*major_radius + *minor_radius) * node_scale,
            [0.72, 0.74, 0.78],
            8.0,
            8,
            2.0,
        ),
        SdfNode::Primitive(SdfPrimitive::Sphere { radius }) => (
            SdfRaymarchKind::Sphere,
            *radius * node_scale,
            [0.72, 0.74, 0.78],
            8.0,
            8,
            2.0,
        ),
        _ => (
            SdfRaymarchKind::Mandelbulb,
            1.5 * node_scale,
            [0.45, 0.72, 0.92],
            8.0,
            8,
            2.0,
        ),
    };

    SdfViewportUniform::new(view_proj, cam_pos, center, radius, color, kind)
        .with_fractal_params(power, iterations, bailout)
}
