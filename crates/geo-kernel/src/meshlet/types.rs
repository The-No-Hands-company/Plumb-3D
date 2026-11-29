use core_math::Vec3;

/// A bounded meshlet cluster representing a localized partition of an indexed triangle mesh
#[derive(Debug, Clone, PartialEq)]
pub struct Meshlet {
    /// Local-to-global unique vertex indices (typically up to 64 vertices)
    pub vertices: Vec<u32>,
    /// Local micro-indices referencing `vertices` (typically up to 128 triangles)
    pub triangles: Vec<[u8; 3]>,
    /// Bounding sphere: (center [x, y, z], radius r) for frustum and occlusion culling
    pub bounding_sphere: ([f32; 3], f32),
    /// Normal cone: (axis unit vector [nx, ny, nz], cutoff cos_angle) for cluster backface cone culling
    pub normal_cone: ([f32; 3], f32),
}

impl Meshlet {
    /// Returns the center of the bounding sphere as a Vec3
    pub fn sphere_center(&self) -> Vec3 {
        Vec3::from_slice(&self.bounding_sphere.0)
    }

    /// Returns the radius of the bounding sphere
    pub fn sphere_radius(&self) -> f32 {
        self.bounding_sphere.1
    }

    /// Returns the cone axis as a normalized Vec3
    pub fn cone_axis(&self) -> Vec3 {
        Vec3::from_slice(&self.normal_cone.0)
    }

    /// Returns the cosine of the cone half-angle cutoff
    pub fn cone_cutoff(&self) -> f32 {
        self.normal_cone.1
    }

    /// Number of micro-triangles in this meshlet
    pub fn triangle_count(&self) -> usize {
        self.triangles.len()
    }

    /// Number of unique vertices in this meshlet
    pub fn vertex_count(&self) -> usize {
        self.vertices.len()
    }
}

/// Statistics describing a partitioned meshlet cluster hierarchy
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeshletStats {
    pub meshlet_count: usize,
    pub min_triangles: usize,
    pub max_triangles: usize,
    pub avg_triangles: f32,
    pub min_vertices: usize,
    pub max_vertices: usize,
    pub avg_vertices: f32,
}

/// A complete partitioned meshlet cluster representation of a surface mesh
#[derive(Debug, Clone, Default)]
pub struct MeshletClusterMesh {
    pub meshlets: Vec<Meshlet>,
    pub total_triangles: usize,
    pub total_vertices: usize,
}

impl MeshletClusterMesh {
    pub fn new() -> Self {
        Self {
            meshlets: Vec::new(),
            total_triangles: 0,
            total_vertices: 0,
        }
    }

    /// Computes summary statistics over all clusters
    pub fn compute_stats(&self) -> MeshletStats {
        if self.meshlets.is_empty() {
            return MeshletStats {
                meshlet_count: 0,
                min_triangles: 0,
                max_triangles: 0,
                avg_triangles: 0.0,
                min_vertices: 0,
                max_vertices: 0,
                avg_vertices: 0.0,
            };
        }

        let mut min_t = usize::MAX;
        let mut max_t = 0;
        let mut sum_t = 0;

        let mut min_v = usize::MAX;
        let mut max_v = 0;
        let mut sum_v = 0;

        for m in &self.meshlets {
            let tc = m.triangle_count();
            let vc = m.vertex_count();

            min_t = min_t.min(tc);
            max_t = max_t.max(tc);
            sum_t += tc;

            min_v = min_v.min(vc);
            max_v = max_v.max(vc);
            sum_v += vc;
        }

        let n = self.meshlets.len() as f32;
        MeshletStats {
            meshlet_count: self.meshlets.len(),
            min_triangles: min_t,
            max_triangles: max_t,
            avg_triangles: sum_t as f32 / n,
            min_vertices: min_v,
            max_vertices: max_v,
            avg_vertices: sum_v as f32 / n,
        }
    }
}
