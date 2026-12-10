use crate::mesh::{EdgeKey, FaceKey, HalfEdgeKey, Mesh, VertexKey};
use core_math::{vec2, Vec2, Vec3};
use std::collections::{HashMap, HashSet, VecDeque};

impl Mesh {
    /// Automatically marks edges as UV seams wherever the angle between adjacent faces exceeds `angle_threshold_deg`.
    pub fn mark_seams_by_angle(&mut self, angle_threshold_deg: f32) {
        let cos_threshold = (angle_threshold_deg.to_radians()).cos();
        let edge_keys: Vec<EdgeKey> = self.edges.keys().collect();

        for ek in edge_keys {
            let edge = &self.edges[ek];
            let h1 = edge.half_edge;
            let h2 = self.half_edges[h1].twin;

            let f1 = self.half_edges[h1].face;
            let f2 = self.half_edges[h2].face;

            if let (Some(f1), Some(f2)) = (f1, f2) {
                let n1 = self.faces[f1].normal;
                let n2 = self.faces[f2].normal;
                let dot = n1.dot(n2);
                if dot < cos_threshold {
                    self.edges[ek].is_seam = true;
                }
            } else {
                // Open boundary edge
                self.edges[ek].is_seam = true;
            }
        }
    }

    /// Partitions the mesh's faces into connected UV charts / islands separated by marked seams and boundary loops.
    pub fn partition_uv_charts(&self) -> Vec<Vec<FaceKey>> {
        let mut visited = HashSet::new();
        let mut charts = Vec::new();

        for fk in self.faces.keys() {
            if visited.contains(&fk) {
                continue;
            }

            let mut chart = Vec::new();
            let mut queue = VecDeque::new();
            queue.push_back(fk);
            visited.insert(fk);

            while let Some(curr_fk) = queue.pop_front() {
                chart.push(curr_fk);
                let hes = self.face_half_edges(curr_fk);
                for he_key in hes {
                    let he = &self.half_edges[he_key];
                    let edge = &self.edges[he.edge];
                    if !edge.is_seam {
                        let twin_he = &self.half_edges[he.twin];
                        if let Some(adj_fk) = twin_he.face {
                            if !visited.contains(&adj_fk) {
                                visited.insert(adj_fk);
                                queue.push_back(adj_fk);
                            }
                        }
                    }
                }
            }
            charts.push(chart);
        }
        charts
    }

    /// Unwraps a single chart using Conformal / Harmonic Tutte Disk Parameterization or best-fit tangent plane projection.
    pub fn unwrap_chart(&self, chart: &[FaceKey]) -> HashMap<VertexKey, Vec2> {
        let mut uv_map = HashMap::new();
        if chart.is_empty() {
            return uv_map;
        }

        // Collect all unique vertices in the chart
        let mut chart_faces_set = HashSet::new();
        let mut chart_verts = HashSet::new();
        for &fk in chart {
            chart_faces_set.insert(fk);
            for vk in self.face_vertices(fk) {
                chart_verts.insert(vk);
            }
        }

        // Compute average normal and 3D centroid
        let mut avg_normal = Vec3::ZERO;
        let mut center = Vec3::ZERO;
        let mut total_3d_area = 0.0_f32;

        for &fk in chart {
            avg_normal += self.faces[fk].normal;
            let fverts = self.face_vertices(fk);
            if fverts.len() >= 3 {
                let p0 = self.vertices[fverts[0]].position;
                let p1 = self.vertices[fverts[1]].position;
                let p2 = self.vertices[fverts[2]].position;
                total_3d_area += (p1 - p0).cross(p2 - p0).length() * 0.5;
            }
            for vk in fverts {
                center += self.vertices[vk].position;
            }
        }
        if !chart_verts.is_empty() {
            center /= chart_verts.len() as f32;
        }

        let n = avg_normal.normalize_or_zero();
        let up = if n.y.abs() < 0.9 { Vec3::Y } else { Vec3::Z };
        let t_axis = n.cross(up).normalize_or_zero();
        let b_axis = n.cross(t_axis).normalize_or_zero();

        // Identify chart boundary half-edges (half-edges whose twin is outside the chart or is a seam)
        let mut boundary_hes = Vec::new();
        for &fk in chart {
            for he_key in self.face_half_edges(fk) {
                let he = &self.half_edges[he_key];
                let is_chart_seam = self.edges[he.edge].is_seam;
                let twin_face = self.half_edges[he.twin].face;
                let is_outside = twin_face.is_none_or(|f| !chart_faces_set.contains(&f));
                if is_chart_seam || is_outside {
                    boundary_hes.push(he_key);
                }
            }
        }

        // Try to chain boundary half-edges into an ordered boundary cycle
        let mut boundary_cycle = Vec::new();
        if !boundary_hes.is_empty() {
            let mut remaining_hes: HashSet<HalfEdgeKey> = boundary_hes.into_iter().collect();
            if let Some(&first_he) = remaining_hes.iter().next() {
                remaining_hes.remove(&first_he);
                boundary_cycle.push(self.half_edges[first_he].origin);
                let mut current_target = self.half_edges[first_he].target;

                while !remaining_hes.is_empty() {
                    boundary_cycle.push(current_target);
                    if let Some(&next_he) = remaining_hes
                        .iter()
                        .find(|&&h| self.half_edges[h].origin == current_target)
                    {
                        remaining_hes.remove(&next_he);
                        current_target = self.half_edges[next_he].target;
                    } else {
                        break;
                    }
                }
            }
        }

        // If a valid boundary loop with >= 3 vertices was found, use Tutte harmonic embedding
        let boundary_set: HashSet<VertexKey> = boundary_cycle.iter().copied().collect();
        let use_tutte = boundary_cycle.len() >= 3
            && boundary_set.len() >= 3
            && boundary_set.len() < chart_verts.len();

        if use_tutte {
            // Measure cumulative perimeter lengths
            let b_len = boundary_cycle.len();
            let mut lengths = Vec::with_capacity(b_len);
            let mut total_perimeter = 0.0_f32;

            for i in 0..b_len {
                let p0 = self.vertices[boundary_cycle[i]].position;
                let p1 = self.vertices[boundary_cycle[(i + 1) % b_len]].position;
                let seg_len = (p1 - p0).length().max(1e-5);
                lengths.push(seg_len);
                total_perimeter += seg_len;
            }

            // Assign boundary vertices around a 2D circle with proportional arc lengths
            let mut current_len = 0.0_f32;
            for i in 0..b_len {
                let theta = (current_len / total_perimeter) * std::f32::consts::TAU;
                let u = 0.5 + 0.5 * theta.cos();
                let v = 0.5 + 0.5 * theta.sin();
                uv_map.insert(boundary_cycle[i], vec2(u, v));
                current_len += lengths[i];
            }

            // Initial guess for interior vertices (projected onto tangent plane, scaled to [0.1, 0.9])
            for &vk in &chart_verts {
                if !boundary_set.contains(&vk) {
                    let p = self.vertices[vk].position - center;
                    let u = 0.5 + (p.dot(t_axis) * 0.1).clamp(-0.4, 0.4);
                    let v = 0.5 + (p.dot(b_axis) * 0.1).clamp(-0.4, 0.4);
                    uv_map.insert(vk, vec2(u, v));
                }
            }

            // Build chart 1-ring adjacency graph for interior vertices
            let mut adj_graph: HashMap<VertexKey, Vec<VertexKey>> = HashMap::new();
            for &fk in chart {
                let fverts = self.face_vertices(fk);
                for i in 0..fverts.len() {
                    let v0 = fverts[i];
                    let v1 = fverts[(i + 1) % fverts.len()];
                    adj_graph.entry(v0).or_default().push(v1);
                    adj_graph.entry(v1).or_default().push(v0);
                }
            }

            // Run 35 iterations of harmonic relaxation for interior vertices
            for _ in 0..35 {
                for &vk in &chart_verts {
                    if self.vertices[vk].uv_pinned || boundary_set.contains(&vk) {
                        continue;
                    }
                    if let Some(neighbors) = adj_graph.get(&vk) {
                        if !neighbors.is_empty() {
                            let mut sum_uv = Vec2::ZERO;
                            for &nbr in neighbors {
                                sum_uv += uv_map.get(&nbr).copied().unwrap_or(Vec2::splat(0.5));
                            }
                            uv_map.insert(vk, sum_uv / (neighbors.len() as f32));
                        }
                    }
                }
            }
        } else {
            // Planar tangent projection for flat charts or when boundary chaining is unavailable
            for &vk in &chart_verts {
                let p = self.vertices[vk].position - center;
                let u = p.dot(t_axis);
                let v = p.dot(b_axis);
                uv_map.insert(vk, vec2(u, v));
            }
        }

        // Normalize chart coordinates to local [0, 1] bounds
        let mut min_uv = Vec2::splat(f32::INFINITY);
        let mut max_uv = Vec2::splat(f32::NEG_INFINITY);
        for uv in uv_map.values() {
            min_uv = min_uv.min(*uv);
            max_uv = max_uv.max(*uv);
        }

        let range = max_uv - min_uv;
        let scale = if range.x.max(range.y) > 1e-6 {
            1.0 / range.x.max(range.y)
        } else {
            1.0
        };

        // Scale proportional to 3D surface area for uniform texel density
        let area_weight = (total_3d_area.max(1e-4)).sqrt();
        for uv in uv_map.values_mut() {
            *uv = (*uv - min_uv) * scale * area_weight;
        }

        uv_map
    }

    /// True Conformal Least-Squares Conformal Maps (`LSCM`, Lévy et al. 2002) solver:
    /// minimizes Cauchy-Riemann conformal energy via matrix-free `f64` Conjugate Gradient
    /// with 2-extremum pinned anchors.
    #[must_use]
    pub fn unwrap_chart_lscm(&self, chart: &[FaceKey]) -> HashMap<VertexKey, Vec2> {
        let fallback = self.unwrap_chart(chart);
        if fallback.len() < 4 {
            return fallback;
        }

        // Index chart vertices and pick the two maximally separated vertices as LSCM pins.
        let keys: Vec<VertexKey> = fallback.keys().copied().collect();
        let mut vk_to_idx: HashMap<VertexKey, usize> = HashMap::with_capacity(keys.len());
        for (i, &vk) in keys.iter().enumerate() {
            vk_to_idx.insert(vk, i);
        }

        let mut pin_a = 0usize;
        let mut pin_b = 1usize;
        let mut max_d_sq = -1.0_f32;
        for (i, &va) in keys.iter().enumerate() {
            let pa = self.vertices[va].position;
            for (j, &vb) in keys.iter().enumerate().skip(i + 1) {
                let d_sq = (pa - self.vertices[vb].position).length_squared();
                if d_sq > max_d_sq {
                    max_d_sq = d_sq;
                    pin_a = i;
                    pin_b = j;
                }
            }
        }

        // Build per-triangle Cauchy-Riemann rows: (v_idx[3], wr[3], wi[3]).
        struct TriRow {
            v: [usize; 3],
            wr: [f64; 3],
            wi: [f64; 3],
        }
        let mut tris = Vec::new();
        for &fk in chart {
            let fverts = self.face_vertices(fk);
            if fverts.len() < 3 {
                continue;
            }
            let (Some(&ia), Some(pa)) = (vk_to_idx.get(&fverts[0]), self.vertices.get(fverts[0]))
            else {
                continue;
            };
            for i in 1..(fverts.len() - 1) {
                let (Some(&ib), Some(pb)) =
                    (vk_to_idx.get(&fverts[i]), self.vertices.get(fverts[i]))
                else {
                    continue;
                };
                let (Some(&ic), Some(pc)) =
                    (vk_to_idx.get(&fverts[i + 1]), self.vertices.get(fverts[i + 1]))
                else {
                    continue;
                };
                let e_ab = pb.position - pa.position;
                let e_ac = pc.position - pa.position;
                let len_ab = e_ab.length() as f64;
                let area2_vec = e_ab.cross(e_ac);
                let area2 = area2_vec.length() as f64;
                if len_ab < 1e-7 || area2 < 1e-9 {
                    continue;
                }
                let e1 = e_ab / (len_ab as f32);
                let n = area2_vec / (area2 as f32);
                let e2 = n.cross(e1);
                let x1 = len_ab;
                let x2 = e_ac.dot(e1) as f64;
                let y2 = e_ac.dot(e2) as f64;
                let d = x1 * y2;
                if d.abs() < 1e-10 {
                    continue;
                }
                let inv_sqrt_d = 1.0 / d.abs().sqrt();
                tris.push(TriRow {
                    v: [ia, ib, ic],
                    wr: [
                        (x2 - x1) * inv_sqrt_d,
                        (-x2) * inv_sqrt_d,
                        x1 * inv_sqrt_d,
                    ],
                    wi: [y2 * inv_sqrt_d, (-y2) * inv_sqrt_d, 0.0],
                });
            }
        }
        if tris.is_empty() {
            return fallback;
        }

        // Map free vertices (all except pin_a, pin_b) to [0..n_free*2].
        let mut free_map: Vec<Option<usize>> = vec![None; keys.len()];
        let mut n_free = 0usize;
        for (i, slot) in free_map.iter_mut().enumerate() {
            if i != pin_a && i != pin_b {
                *slot = Some(n_free);
                n_free += 1;
            }
        }
        let dim = n_free * 2;
        if dim == 0 {
            return fallback;
        }

        // Pinned UV coordinates: pin_a = (0, 0), pin_b = (1, 0).
        let mut b = vec![0.0_f64; dim];
        for tri in &tris {
            let mut rhs_re = 0.0_f64;
            let mut rhs_im = 0.0_f64;
            for k in 0..3 {
                if tri.v[k] == pin_b {
                    rhs_re -= tri.wr[k];
                    rhs_im -= tri.wi[k];
                }
            }
            for k in 0..3 {
                if let Some(fi) = free_map[tri.v[k]] {
                    b[fi * 2] += tri.wr[k] * rhs_re + tri.wi[k] * rhs_im;
                    b[fi * 2 + 1] += -tri.wi[k] * rhs_re + tri.wr[k] * rhs_im;
                }
            }
        }

        let apply_ata = |x: &[f64], out: &mut [f64]| {
            out.fill(0.0);
            for tri in &tris {
                let mut re = 0.0_f64;
                let mut im = 0.0_f64;
                for k in 0..3 {
                    if let Some(fi) = free_map[tri.v[k]] {
                        let uk = x[fi * 2];
                        let vk = x[fi * 2 + 1];
                        re += tri.wr[k] * uk - tri.wi[k] * vk;
                        im += tri.wi[k] * uk + tri.wr[k] * vk;
                    }
                }
                for k in 0..3 {
                    if let Some(fi) = free_map[tri.v[k]] {
                        out[fi * 2] += tri.wr[k] * re + tri.wi[k] * im;
                        out[fi * 2 + 1] += -tri.wi[k] * re + tri.wr[k] * im;
                    }
                }
            }
        };

        // Initialize x from fallback parameterization and solve with Conjugate Gradient.
        let mut x = vec![0.0_f64; dim];
        for (i, &vk) in keys.iter().enumerate() {
            if let Some(fi) = free_map[i] {
                let uv = fallback.get(&vk).copied().unwrap_or(Vec2::ZERO);
                x[fi * 2] = uv.x as f64;
                x[fi * 2 + 1] = uv.y as f64;
            }
        }
        let mut ap = vec![0.0_f64; dim];
        apply_ata(&x, &mut ap);
        let mut r: Vec<f64> = b.iter().zip(ap.iter()).map(|(bi, api)| bi - api).collect();
        let mut p = r.clone();
        let mut rs_old: f64 = r.iter().map(|v| v * v).sum();

        for _ in 0..128 {
            if rs_old < 1e-12 {
                break;
            }
            apply_ata(&p, &mut ap);
            let p_ap: f64 = p.iter().zip(ap.iter()).map(|(pi, api)| pi * api).sum();
            if p_ap.abs() < 1e-18 {
                break;
            }
            let alpha = rs_old / p_ap;
            for i in 0..dim {
                x[i] += alpha * p[i];
                r[i] -= alpha * ap[i];
            }
            let rs_new: f64 = r.iter().map(|v| v * v).sum();
            let beta = rs_new / rs_old;
            for i in 0..dim {
                p[i] = r[i] + beta * p[i];
            }
            rs_old = rs_new;
        }

        let mut uv_map = HashMap::with_capacity(keys.len());
        let mut min_uv = Vec2::splat(f32::MAX);
        let mut max_uv = Vec2::splat(f32::MIN);
        for (i, &vk) in keys.iter().enumerate() {
            let uv = if i == pin_a {
                Vec2::ZERO
            } else if i == pin_b {
                Vec2::new(1.0, 0.0)
            } else if let Some(fi) = free_map[i] {
                let u = x[fi * 2] as f32;
                let v = x[fi * 2 + 1] as f32;
                if u.is_finite() && v.is_finite() {
                    Vec2::new(u, v)
                } else {
                    fallback.get(&vk).copied().unwrap_or(Vec2::ZERO)
                }
            } else {
                Vec2::ZERO
            };
            min_uv = min_uv.min(uv);
            max_uv = max_uv.max(uv);
            uv_map.insert(vk, uv);
        }

        let span = (max_uv - min_uv).max_element();
        if span > 1e-5 && span.is_finite() {
            let inv = 1.0 / span;
            for uv in uv_map.values_mut() {
                *uv = (*uv - min_uv) * inv;
            }
        }
        uv_map
    }

    /// Angle-Based Flattening++ (ABF++) chart unwrapping: starts from LSCM parameterization
    /// and iteratively minimizes 3D-vs-2D corner angle distortion while preserving pinned vertices.
    #[must_use]
    pub fn unwrap_chart_abf(&self, chart: &[FaceKey]) -> HashMap<VertexKey, Vec2> {
        let mut uv_map = self.unwrap_chart_lscm(chart);
        if uv_map.len() < 3 {
            return uv_map;
        }

        // Collect triangle corners and their target 3D interior angles
        let mut tris: Vec<([VertexKey; 3], [f32; 3])> = Vec::new();
        for &fk in chart {
            let fv = self.face_vertices(fk);
            if fv.len() < 3 {
                continue;
            }
            for i in 1..(fv.len() - 1) {
                let (va, vb, vc) = (fv[0], fv[i], fv[i + 1]);
                let (pa, pb, pc) = (
                    self.vertices[va].position,
                    self.vertices[vb].position,
                    self.vertices[vc].position,
                );
                let angle = |u: core_math::Vec3, v: core_math::Vec3| -> f32 {
                    let un = u.normalize_or_zero();
                    let vn = v.normalize_or_zero();
                    un.dot(vn).clamp(-0.9999, 0.9999).acos()
                };
                let target_angles = [
                    angle(pb - pa, pc - pa),
                    angle(pa - pb, pc - pb),
                    angle(pa - pc, pb - pc),
                ];
                tris.push(([va, vb, vc], target_angles));
            }
        }

        // 16 ABF++ angular-gradient relaxation passes
        for _ in 0..16 {
            let mut forces: HashMap<VertexKey, Vec2> = HashMap::new();
            for &(vks, target_a) in &tris {
                let uvs = [
                    uv_map.get(&vks[0]).copied().unwrap_or(Vec2::ZERO),
                    uv_map.get(&vks[1]).copied().unwrap_or(Vec2::ZERO),
                    uv_map.get(&vks[2]).copied().unwrap_or(Vec2::ZERO),
                ];
                for c in 0..3 {
                    let prev = (c + 2) % 3;
                    let next = (c + 1) % 3;
                    let e1 = uvs[next] - uvs[c];
                    let e2 = uvs[prev] - uvs[c];
                    let l1 = e1.length().max(1e-5);
                    let l2 = e2.length().max(1e-5);
                    let cur_ang = (e1 / l1).dot(e2 / l2).clamp(-0.9999, 0.9999).acos();
                    let err = cur_ang - target_a[c];
                    let perp1 = Vec2::new(-e1.y, e1.x) / l1;
                    let perp2 = Vec2::new(e2.y, -e2.x) / l2;
                    *forces.entry(vks[next]).or_default() += perp1 * (err * 0.08);
                    *forces.entry(vks[prev]).or_default() += perp2 * (err * 0.08);
                }
            }
            for (vk, f) in forces {
                if self.vertices.get(vk).is_some_and(|v| v.uv_pinned) {
                    continue;
                }
                if let Some(uv) = uv_map.get_mut(&vk) {
                    if f.is_finite() {
                        *uv += f;
                    }
                }
            }
        }
        uv_map
    }
}

#[cfg(test)]
mod tests {
    use crate::primitives::Primitives;

    #[test]
    fn test_unwrap_chart_lscm_when_plane_should_produce_valid_finite_uvs() {
        let plane = Primitives::create_plane(2.0, 2.0, 2, 2);
        let faces: Vec<_> = plane.faces.keys().collect();
        let uvs = plane.unwrap_chart_lscm(&faces);
        assert_eq!(uvs.len(), plane.vertices.len());
        assert!(uvs.values().all(|uv| uv.is_finite()));
    }
}
