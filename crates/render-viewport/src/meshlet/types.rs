use bytemuck::{Pod, Zeroable};

/// GPU-compatible meshlet cluster descriptor
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct GpuMeshletDescriptor {
    /// Bounding sphere: [center_x, center_y, center_z, radius]
    pub center_radius: [f32; 4],
    /// Normal cone: [axis_x, axis_y, axis_z, cos_cutoff]
    pub cone_axis_cutoff: [f32; 4],
    /// Byte/index offset into the global index buffer
    pub index_offset: u32,
    /// Triangle count in this meshlet
    pub triangle_count: u32,
    /// Vertex offset into global vertex buffer
    pub vertex_offset: u32,
    /// Unique cluster ID for false-color debugging and sorting
    pub cluster_id: u32,
}

/// Uniform passed to the GPU compute culling shader
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct GpuMeshletCullUniform {
    /// 6 Camera frustum planes: [nx, ny, nz, d]
    pub frustum_planes: [[f32; 4]; 6],
    /// Camera eye position [x, y, z, 1.0]
    pub eye_pos: [f32; 4],
    /// Control flags: [enable_frustum (1/0), enable_cone (1/0), total_clusters, pad]
    pub flags: [u32; 4],
}

impl Default for GpuMeshletCullUniform {
    fn default() -> Self {
        Self {
            frustum_planes: [[0.0; 4]; 6],
            eye_pos: [0.0; 4],
            flags: [1, 1, 0, 0],
        }
    }
}

/// Uniform passed to the meshlet rasterization fragment shader
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct GpuMeshletParamsUniform {
    pub cluster_color: [f32; 4],
    pub cluster_id: [f32; 4], // x: cluster_id, y: visualize_clusters (1.0 = on), zw: 0
}

/// Real-time telemetry reporting meshlet culling throughput and cluster metrics
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeshletTelemetry {
    pub total_clusters: usize,
    pub visible_clusters: usize,
    pub frustum_culled: usize,
    pub cone_culled: usize,
    pub culling_rate: f32,
    pub active_triangles: usize,
    pub base_triangles: usize,
    pub triangle_reduction_rate: f32,
    pub active_dag_levels: usize,
}

impl Default for MeshletTelemetry {
    fn default() -> Self {
        Self {
            total_clusters: 0,
            visible_clusters: 0,
            frustum_culled: 0,
            cone_culled: 0,
            culling_rate: 0.0,
            active_triangles: 0,
            base_triangles: 0,
            triangle_reduction_rate: 0.0,
            active_dag_levels: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gpu_meshlet_descriptor_alignment() {
        assert_eq!(std::mem::size_of::<GpuMeshletDescriptor>(), 48);
        assert_eq!(std::mem::align_of::<GpuMeshletDescriptor>(), 4);
    }

    #[test]
    fn test_gpu_meshlet_cull_uniform_alignment() {
        assert_eq!(std::mem::size_of::<GpuMeshletCullUniform>(), 128);
    }
}
