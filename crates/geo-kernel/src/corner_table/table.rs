use core_math::Vec3;
use std::collections::HashMap;

/// Corner-Table topological data structure for high-density triangle meshes (Szymczak & Rossignac)
/// Stores topology as flat integer arrays:
/// - V: vertex table mapping corner c -> vertex index v
/// - O: opposite corner table mapping corner c -> opposite corner across the shared edge (-1 for boundary)
/// - G: geometry table storing 3D positions of vertices
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CornerTable {
    /// Corner -> Vertex index
    pub v: Vec<u32>,
    /// Corner -> Opposite corner index (-1 if boundary)
    pub o: Vec<i32>,
    /// Vertex index -> 3D position
    pub positions: Vec<Vec3>,
    /// Vertex index -> Surface normal
    pub normals: Vec<Vec3>,
    /// Vertex index -> Sculpt mask (0.0 = unmasked, 1.0 = fully masked)
    pub masks: Vec<f32>,
    /// Vertex index -> Polypaint RGBA color
    pub colors: Vec<[f32; 4]>,
    /// Active flag per triangle (3 corners per triangle: 3*t, 3*t+1, 3*t+2)
    pub active_triangles: Vec<bool>,
    /// Optional 3D spatial chunk grid for O(affected) high-poly sculpt queries
    pub spatial_grid: Option<crate::corner_table::spatial_chunks::CornerSpatialGrid>,
}

impl CornerTable {
    /// Creates an empty Corner-Table
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of corners in the table (including inactive)
    #[inline]
    pub fn corner_count(&self) -> usize {
        self.v.len()
    }

    /// Number of total triangles (including tombstoned)
    #[inline]
    pub fn triangle_count(&self) -> usize {
        self.v.len() / 3
    }

    /// Number of active triangles
    pub fn active_triangle_count(&self) -> usize {
        self.active_triangles.iter().filter(|&&a| a).count()
    }

    /// Number of vertices
    #[inline]
    pub fn vertex_count(&self) -> usize {
        self.positions.len()
    }

    /// Next corner around the same triangle in counter-clockwise order: n(c)
    #[inline]
    pub fn next(c: usize) -> usize {
        let t = c / 3;
        let offset = (c % 3 + 1) % 3;
        t * 3 + offset
    }

    /// Previous corner around the same triangle in counter-clockwise order: p(c)
    #[inline]
    pub fn prev(c: usize) -> usize {
        let t = c / 3;
        let offset = (c % 3 + 2) % 3;
        t * 3 + offset
    }

    /// Triangle index containing corner c
    #[inline]
    pub fn triangle(c: usize) -> usize {
        c / 3
    }

    /// Opposite corner across the edge opposite to corner c: o(c)
    #[inline]
    #[must_use]
    pub fn opposite(&self, c: usize) -> Option<usize> {
        if c < self.o.len() {
            let opp = self.o[c];
            if opp >= 0 {
                Some(opp as usize)
            } else {
                None
            }
        } else {
            None
        }
    }

    /// Swing corner around vertex v(c) clockwise: s(c) = p(o(p(c)))
    #[must_use]
    pub fn swing_cw(&self, c: usize) -> Option<usize> {
        let p = Self::prev(c);
        let opp = self.opposite(p)?;
        Some(Self::prev(opp))
    }

    /// Swing corner around vertex v(c) counter-clockwise: s_ccw(c) = n(o(n(c)))
    #[must_use]
    pub fn swing_ccw(&self, c: usize) -> Option<usize> {
        let n = Self::next(c);
        let opp = self.opposite(n)?;
        Some(Self::next(opp))
    }

    /// Gets vertex index associated with corner c
    #[inline]
    pub fn vertex(&self, c: usize) -> u32 {
        self.v[c]
    }

    /// Gets 3D position of corner c
    #[inline]
    pub fn corner_pos(&self, c: usize) -> Vec3 {
        let vi = self.v[c] as usize;
        self.positions[vi]
    }

    /// Computes length of edge opposite to corner c
    pub fn edge_length(&self, c: usize) -> f32 {
        let p1 = self.corner_pos(Self::next(c));
        let p2 = self.corner_pos(Self::prev(c));
        p1.distance(p2)
    }

    /// Computes mid-point of edge opposite to corner c
    pub fn edge_midpoint(&self, c: usize) -> Vec3 {
        let p1 = self.corner_pos(Self::next(c));
        let p2 = self.corner_pos(Self::prev(c));
        (p1 + p2) * 0.5
    }

    /// Builds the opposite corner array O in O(N) time using edge hashing
    pub fn rebuild_opposites(&mut self) {
        let num_corners = self.v.len();
        self.o = vec![-1; num_corners];

        // Map directed edge (v_start, v_end) -> corner index
        let mut edge_map: HashMap<(u32, u32), usize> = HashMap::with_capacity(num_corners);

        for t in 0..self.triangle_count() {
            if !self.active_triangles[t] {
                continue;
            }
            for i in 0..3 {
                let c = t * 3 + i;
                let v_start = self.v[Self::next(c)];
                let v_end = self.v[Self::prev(c)];

                // Check if reciprocal opposite edge (v_end, v_start) was already seen
                if let Some(&opp_c) = edge_map.get(&(v_end, v_start)) {
                    self.o[c] = opp_c as i32;
                    self.o[opp_c] = c as i32;
                } else {
                    edge_map.insert((v_start, v_end), c);
                }
            }
        }
    }

    /// Recalculates area-weighted smooth vertex normals across all active triangles
    pub fn recalculate_normals(&mut self) {
        self.normals = vec![Vec3::ZERO; self.positions.len()];

        for t in 0..self.triangle_count() {
            if !self.active_triangles[t] {
                continue;
            }
            let c0 = t * 3;
            let c1 = t * 3 + 1;
            let c2 = t * 3 + 2;

            let v0 = self.v[c0] as usize;
            let v1 = self.v[c1] as usize;
            let v2 = self.v[c2] as usize;

            let p0 = self.positions[v0];
            let p1 = self.positions[v1];
            let p2 = self.positions[v2];

            let face_normal = (p1 - p0).cross(p2 - p0);
            self.normals[v0] += face_normal;
            self.normals[v1] += face_normal;
            self.normals[v2] += face_normal;
        }

        for n in &mut self.normals {
            *n = n.normalize_or_zero();
        }
    }
}
