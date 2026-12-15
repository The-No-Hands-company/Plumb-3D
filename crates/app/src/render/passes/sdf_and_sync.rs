//! GPU render passes (3D scene, actor glyphs, edit-mode overlay, gizmo, egui UI).

use core_math::Vec3;
use graph_engine::{NodeData, NodeId};
use crate::render_frame;
use crate::state::AppState;
use crate::types::InteractionMode;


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
        // Fast path: patch cached_render_mesh directly from CornerTable without HalfEdge re-triangulation
        if let (Some(ct), Some(gpu_mesh)) = (
            self.corner_table_sculpts.get(&node_id),
            self.gpu_mesh_cache.get(&node_id),
        ) {
            if let Some(node) = self.scene.nodes.get_mut(node_id) {
                if let NodeData::Mesh {
                    cached_render_mesh: Some(rm),
                    ..
                } = &mut node.data
                {
                    if rm.vertices.len() == ct.positions.len() {
                        let (scan_start, scan_end) = self
                            .corner_table_dirty_ranges
                            .remove(&node_id)
                            .map(|(mn, mx)| (mn.min(rm.vertices.len().saturating_sub(1)), mx.min(rm.vertices.len().saturating_sub(1))))
                            .unwrap_or((0, rm.vertices.len().saturating_sub(1)));
                        if scan_start <= scan_end {
                            let mut min_d = usize::MAX;
                            let mut max_d = 0usize;
                            for i in scan_start..=scan_end {
                                let v = &mut rm.vertices[i];
                                let p = ct.positions[i];
                                let n = ct.normals[i];
                                let np = [p.x, p.y, p.z];
                                let nn = [n.x, n.y, n.z];
                                let base_c = ct.colors.get(i).copied().unwrap_or([1.0, 1.0, 1.0, 1.0]);
                                let mask = ct.masks.get(i).copied().unwrap_or(0.0);
                                let shade = 1.0 - mask * 0.65;
                                let nc = [
                                    base_c[0] * shade,
                                    base_c[1] * shade,
                                    base_c[2] * shade,
                                    base_c[3],
                                ];
                                if v.position != np || v.normal != nn || v.color != nc {
                                    v.position = np;
                                    v.normal = nn;
                                    v.color = nc;
                                    min_d = min_d.min(i);
                                    max_d = max_d.max(i);
                                }
                            }
                            if min_d <= max_d {
                                let _ = self.renderer.update_mesh_vertex_slice(
                                    gpu_mesh,
                                    min_d,
                                    &rm.vertices[min_d..=max_d],
                                );
                            }
                        }
                        return;
                    }
                }
            }
        }
        let prev_verts: Option<Vec<geo_kernel::GpuVertex>> = self
            .scene
            .nodes
            .get(node_id)
            .and_then(|node| match &node.data {
                NodeData::Mesh {
                    cached_render_mesh: Some(rm),
                    ..
                } => Some(rm.vertices.clone()),
                _ => None,
            });
        let updated = if let (Some(gpu_mesh), Some(render_mesh)) = (
            self.gpu_mesh_cache.get(&node_id),
            self.scene.evaluate_mesh_with_weights(node_id, None),
        ) {
            if let Some(prev) = prev_verts.filter(|p| p.len() == render_mesh.vertices.len()) {
                let mut min_d = usize::MAX;
                let mut max_d = 0usize;
                for (i, (a, b)) in prev.iter().zip(render_mesh.vertices.iter()).enumerate() {
                    if a.position != b.position || a.normal != b.normal || a.color != b.color {
                        min_d = min_d.min(i);
                        max_d = max_d.max(i);
                    }
                }
                if min_d <= max_d {
                    self.renderer.update_mesh_vertex_slice(
                        gpu_mesh,
                        min_d,
                        &render_mesh.vertices[min_d..=max_d],
                    )
                } else {
                    true
                }
            } else {
                self.renderer
                    .update_mesh_vertices(gpu_mesh, &render_mesh.vertices)
            }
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

pub(super) fn build_sdf_uniform(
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
