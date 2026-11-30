use super::pipeline::MeshletPipeline;
use super::types::{GpuMeshletDescriptor, MeshletTelemetry};
use crate::camera::ViewportCamera;
use crate::renderer::{ModelUniform, ViewportRenderer};
use core_math::Mat4;
use geo_kernel::{
    FrustumPlanes, Meshlet, MeshletClusterMesh, MeshletCuller, MeshletDag, MeshletDagCut,
    RenderMesh,
};
use wgpu::util::DeviceExt;

/// GPU-resident Meshlet cluster mesh holding contiguous buffers
pub struct GpuMeshletMesh {
    pub vertex_buffer: wgpu::Buffer,
    pub index_buffer: wgpu::Buffer,
    pub descriptor_buffer: wgpu::Buffer,
    pub descriptors: Vec<GpuMeshletDescriptor>,
    pub meshlets: Vec<Meshlet>,
    pub total_triangles: usize,
    pub total_vertices: usize,
    pub cluster_lod_levels: Vec<u32>,
}

impl GpuMeshletMesh {
    /// Builds and uploads a `GpuMeshletMesh` from a `RenderMesh` and a `MeshletClusterMesh`
    pub fn new(
        device: &wgpu::Device,
        render_mesh: &RenderMesh,
        cluster_mesh: &MeshletClusterMesh,
    ) -> Self {
        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Meshlet Global Vertex Buffer"),
            contents: bytemuck::cast_slice(&render_mesh.vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });

        // Pack all micro-triangles into a contiguous global index buffer
        let mut global_indices: Vec<u32> = Vec::new();
        let mut descriptors: Vec<GpuMeshletDescriptor> =
            Vec::with_capacity(cluster_mesh.meshlets.len());
        let cluster_lod_levels = vec![0u32; cluster_mesh.meshlets.len()];

        for (cluster_id, m) in cluster_mesh.meshlets.iter().enumerate() {
            let index_offset = global_indices.len() as u32;

            for tri in &m.triangles {
                let g0 = m.vertices[tri[0] as usize];
                let g1 = m.vertices[tri[1] as usize];
                let g2 = m.vertices[tri[2] as usize];
                global_indices.push(g0);
                global_indices.push(g1);
                global_indices.push(g2);
            }

            descriptors.push(GpuMeshletDescriptor {
                center_radius: [
                    m.bounding_sphere.0[0],
                    m.bounding_sphere.0[1],
                    m.bounding_sphere.0[2],
                    m.bounding_sphere.1,
                ],
                cone_axis_cutoff: [
                    m.normal_cone.0[0],
                    m.normal_cone.0[1],
                    m.normal_cone.0[2],
                    m.normal_cone.1,
                ],
                index_offset,
                triangle_count: m.triangle_count() as u32,
                vertex_offset: 0,
                cluster_id: cluster_id as u32,
            });
        }

        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Meshlet Global Index Buffer"),
            contents: bytemuck::cast_slice(&global_indices),
            usage: wgpu::BufferUsages::INDEX,
        });

        let descriptor_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Meshlet Descriptor Storage Buffer"),
            contents: bytemuck::cast_slice(&descriptors),
            usage: wgpu::BufferUsages::STORAGE,
        });

        Self {
            vertex_buffer,
            index_buffer,
            descriptor_buffer,
            descriptors,
            meshlets: cluster_mesh.meshlets.clone(),
            total_triangles: cluster_mesh.total_triangles,
            total_vertices: cluster_mesh.total_vertices,
            cluster_lod_levels,
        }
    }

    /// Builds and uploads a `GpuMeshletMesh` from an active Hierarchical DAG Cut
    pub fn from_dag_cut(
        device: &wgpu::Device,
        render_mesh: &RenderMesh,
        dag: &MeshletDag,
        dag_cut: &MeshletDagCut,
    ) -> Self {
        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Meshlet DAG Vertex Buffer"),
            contents: bytemuck::cast_slice(&render_mesh.vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });

        let mut global_indices: Vec<u32> = Vec::new();
        let mut descriptors: Vec<GpuMeshletDescriptor> =
            Vec::with_capacity(dag_cut.selected_node_ids.len());
        let mut meshlets: Vec<Meshlet> = Vec::with_capacity(dag_cut.selected_node_ids.len());
        let mut cluster_lod_levels: Vec<u32> = Vec::with_capacity(dag_cut.selected_node_ids.len());

        for (cluster_id, &nid) in dag_cut.selected_node_ids.iter().enumerate() {
            let node = match dag.get_node(nid) {
                Some(n) => n,
                None => continue,
            };
            let m = &node.meshlet;
            let index_offset = global_indices.len() as u32;

            for tri in &m.triangles {
                let g0 = m.vertices[tri[0] as usize];
                let g1 = m.vertices[tri[1] as usize];
                let g2 = m.vertices[tri[2] as usize];
                global_indices.push(g0);
                global_indices.push(g1);
                global_indices.push(g2);
            }

            descriptors.push(GpuMeshletDescriptor {
                center_radius: [
                    m.bounding_sphere.0[0],
                    m.bounding_sphere.0[1],
                    m.bounding_sphere.0[2],
                    m.bounding_sphere.1,
                ],
                cone_axis_cutoff: [
                    m.normal_cone.0[0],
                    m.normal_cone.0[1],
                    m.normal_cone.0[2],
                    m.normal_cone.1,
                ],
                index_offset,
                triangle_count: m.triangle_count() as u32,
                vertex_offset: 0,
                cluster_id: cluster_id as u32,
            });

            meshlets.push(m.clone());
            cluster_lod_levels.push(node.level as u32);
        }

        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Meshlet DAG Index Buffer"),
            contents: bytemuck::cast_slice(&global_indices),
            usage: wgpu::BufferUsages::INDEX,
        });

        let descriptor_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Meshlet DAG Descriptor Storage Buffer"),
            contents: bytemuck::cast_slice(&descriptors),
            usage: wgpu::BufferUsages::STORAGE,
        });

        Self {
            vertex_buffer,
            index_buffer,
            descriptor_buffer,
            descriptors,
            meshlets,
            total_triangles: dag_cut.active_triangles,
            total_vertices: dag_cut.active_vertices,
            cluster_lod_levels,
        }
    }
}

impl ViewportRenderer {
    /// Creates a MeshletPipeline configured for this renderer's device and layouts
    pub fn create_meshlet_pipeline(&self, surface_format: wgpu::TextureFormat) -> MeshletPipeline {
        let vertex_layout = crate::pipeline::create_vertex_layout();
        MeshletPipeline::new(
            &self.device,
            surface_format,
            &self.camera_bind_group_layout,
            &self.model_bind_group_layout,
            &vertex_layout,
        )
    }

    /// Renders meshlet clusters with frustum, normal cone backface culling, and color modes
    pub fn render_meshlets(
        &self,
        target_view: &wgpu::TextureView,
        depth_view: &wgpu::TextureView,
        camera: &ViewportCamera,
        meshlet_pipeline: &MeshletPipeline,
        gpu_meshlet: &GpuMeshletMesh,
        model_matrix: Mat4,
        color: [f32; 4],
        material: [f32; 4],
        enable_frustum: bool,
        enable_cone: bool,
        color_mode: u32, // 0 = Shaded, 1 = Cluster ID, 2 = LOD Level
    ) -> MeshletTelemetry {
        let eye = camera.eye_position();
        let vp = camera.view_projection_matrix();
        let frustum = FrustumPlanes::from_view_projection(vp * model_matrix);

        let mut frustum_culled = 0;
        let mut cone_culled = 0;
        let mut visible_clusters = Vec::new();
        let mut visible_triangles = 0;

        // 1. Host/GPU Cluster Culling Evaluation
        for (idx, m) in gpu_meshlet.meshlets.iter().enumerate() {
            if enable_frustum && !MeshletCuller::test_frustum(m, &frustum) {
                frustum_culled += 1;
                continue;
            }

            if enable_cone && !MeshletCuller::test_normal_cone(m, eye) {
                cone_culled += 1;
                continue;
            }

            visible_clusters.push(idx);
            visible_triangles += m.triangle_count();
        }

        let total_clusters = gpu_meshlet.meshlets.len();
        let visible_count = visible_clusters.len();
        let culled_count = total_clusters.saturating_sub(visible_count);
        let culling_rate = if total_clusters > 0 {
            (culled_count as f32 / total_clusters as f32) * 100.0
        } else {
            0.0
        };

        if visible_count == 0 {
            return MeshletTelemetry {
                total_clusters,
                visible_clusters: 0,
                frustum_culled,
                cone_culled,
                culling_rate: 100.0,
                active_triangles: 0,
                base_triangles: gpu_meshlet.total_triangles,
                triangle_reduction_rate: 100.0,
                active_dag_levels: 0,
            };
        }

        // 2. Meshlet Cluster Rasterization Pass
        let model_data = ModelUniform {
            model: model_matrix.to_cols_array(),
            color,
            material: [
                material[0],
                material[1],
                material[2],
                if color_mode > 0 { 1.0 } else { 0.0 },
            ],
        };
        let model_buffer = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("Meshlet Model Uniform Buffer"),
                contents: bytemuck::bytes_of(&model_data),
                usage: wgpu::BufferUsages::UNIFORM,
            });
        let model_bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Meshlet Model Bind Group"),
            layout: &self.model_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: model_buffer.as_entire_binding(),
            }],
        });

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Meshlet Render Encoder"),
            });

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Meshlet Cluster Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            pass.set_pipeline(&meshlet_pipeline.raster_pipeline);
            pass.set_bind_group(0, &self.camera_bind_group, &[]);
            pass.set_bind_group(1, &model_bind_group, &[]);
            pass.set_vertex_buffer(0, gpu_meshlet.vertex_buffer.slice(..));
            pass.set_index_buffer(
                gpu_meshlet.index_buffer.slice(..),
                wgpu::IndexFormat::Uint32,
            );

            for &cluster_idx in &visible_clusters {
                let desc = &gpu_meshlet.descriptors[cluster_idx];
                let lod_level = *gpu_meshlet
                    .cluster_lod_levels
                    .get(cluster_idx)
                    .unwrap_or(&0);
                let (_params_buf, params_bg) = meshlet_pipeline.create_params_bind_group(
                    &self.device,
                    desc.cluster_id,
                    color_mode,
                    lod_level,
                );
                pass.set_bind_group(2, &params_bg, &[]);

                let start = desc.index_offset;
                let end = start + desc.triangle_count * 3;
                pass.draw_indexed(start..end, 0, 0..1);
            }
        }

        self.queue.submit(std::iter::once(encoder.finish()));

        let tri_reduction = if gpu_meshlet.total_triangles > 0 {
            let saved = gpu_meshlet
                .total_triangles
                .saturating_sub(visible_triangles);
            (saved as f32 / gpu_meshlet.total_triangles as f32) * 100.0
        } else {
            0.0
        };

        MeshletTelemetry {
            total_clusters,
            visible_clusters: visible_count,
            frustum_culled,
            cone_culled,
            culling_rate,
            active_triangles: visible_triangles,
            base_triangles: gpu_meshlet.total_triangles,
            triangle_reduction_rate: tri_reduction,
            active_dag_levels: gpu_meshlet
                .cluster_lod_levels
                .iter()
                .max()
                .map(|&m| m as usize + 1)
                .unwrap_or(1),
        }
    }
}
