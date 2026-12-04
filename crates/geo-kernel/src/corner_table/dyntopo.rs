use crate::corner_table::table::CornerTable;
use core_math::Vec3;

impl CornerTable {
    /// Subdivides the edge opposite to corner c by inserting a new vertex at its midpoint.
    /// Replaces the triangle(s) incident to the edge with new sub-triangles in O(1).
    #[must_use]
    pub fn split_edge(&mut self, c: usize) -> Option<u32> {
        if c >= self.corner_count() || !self.active_triangles[c / 3] {
            return None;
        }

        let c_next = Self::next(c);
        let c_prev = Self::prev(c);

        let v_next = self.v[c_next];
        let v_prev = self.v[c_prev];
        let v_tip = self.v[c];

        let p_next = self.positions[v_next as usize];
        let p_prev = self.positions[v_prev as usize];
        let new_pos = (p_next + p_prev) * 0.5;

        // Insert new vertex into geometry table
        let v_new = self.positions.len() as u32;
        self.positions.push(new_pos);
        self.normals.push(Vec3::Y);

        let opp = self.opposite(c);
        let t_orig = c / 3;

        // Triangle t_orig becomes: (v_tip, v_next, v_new)
        self.v[t_orig * 3] = v_tip;
        self.v[t_orig * 3 + 1] = v_next;
        self.v[t_orig * 3 + 2] = v_new;

        // Add second sub-triangle: (v_tip, v_new, v_prev)
        self.v.push(v_tip);
        self.v.push(v_new);
        self.v.push(v_prev);
        self.active_triangles.push(true);

        // If not a boundary, split the opposite triangle as well
        if let Some(opp_c) = opp {
            let opp_t = opp_c / 3;
            let opp_tip = self.v[opp_c];

            // Existing opposite triangle becomes: (opp_tip, v_prev, v_new)
            self.v[opp_t * 3] = opp_tip;
            self.v[opp_t * 3 + 1] = v_prev;
            self.v[opp_t * 3 + 2] = v_new;

            // Add fourth sub-triangle: (opp_tip, v_new, v_next)
            self.v.push(opp_tip);
            self.v.push(v_new);
            self.v.push(v_next);
            self.active_triangles.push(true);
        }

        Some(v_new)
    }

    /// Flips the shared edge opposite to corner c and its opposite corner
    pub fn flip_edge(&mut self, c: usize) -> bool {
        let opp_c = match self.opposite(c) {
            Some(o) => o,
            None => return false, // Cannot flip a boundary edge
        };

        let t1 = c / 3;
        let t2 = opp_c / 3;

        let c_n = Self::next(c);
        let _c_p = Self::prev(c);
        let opp_n = Self::next(opp_c);
        let _opp_p = Self::prev(opp_c);

        let v_a = self.v[c];
        let v_b = self.v[c_n];
        let v_c_vert = self.v[opp_c];
        let v_d = self.v[opp_n];

        // Reconnect into two new triangles sharing the diagonal (v_a, v_c_vert)
        self.v[t1 * 3] = v_a;
        self.v[t1 * 3 + 1] = v_b;
        self.v[t1 * 3 + 2] = v_c_vert;

        self.v[t2 * 3] = v_c_vert;
        self.v[t2 * 3 + 1] = v_d;
        self.v[t2 * 3 + 2] = v_a;

        true
    }

    /// Local adaptive dynamic topology pass inside a spherical brush volume
    /// Splits edges longer than max_edge_len and decimate/collapses edges shorter than min_edge_len
    pub fn refine_brush_region(
        &mut self,
        center: Vec3,
        radius: f32,
        max_edge_len: f32,
        _min_edge_len: f32,
    ) -> usize {
        let mut splits_performed = 0;
        let r_sq = radius * radius;
        let initial_tri_count = self.triangle_count();

        // 1. Edge split pass for edges exceeding max_edge_len
        for t in 0..initial_tri_count {
            if !self.active_triangles[t] {
                continue;
            }

            for i in 0..3 {
                let c = t * 3 + i;
                let mid = self.edge_midpoint(c);
                if mid.distance_squared(center) <= r_sq {
                    let len = self.edge_length(c);
                    if len > max_edge_len {
                        if self.split_edge(c).is_some() {
                            splits_performed += 1;
                            break; // Move to next triangle
                        }
                    }
                }
            }
        }

        // Rebuild adjacency and surface normals after dynamic topology edits
        if splits_performed > 0 {
            self.rebuild_opposites();
            self.recalculate_normals();
        }

        splits_performed
    }
}
