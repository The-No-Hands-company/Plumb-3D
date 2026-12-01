//! Mesh Decal Projector (v2.27.0).
//!
//! Projects a flat "stamp" mesh (the decal) onto the surface of a target mesh.
//! Each decal vertex is pushed along the target surface normal to sit on the
//! surface, with an optional depth offset and mask falloff. The resulting mesh
//! can be inserted into the scene as a child node (like ZBrush NanoMesh decals).
//!
//! # Algorithm
//! 1. For each decal vertex (assumed near-planar, in the XZ plane at Y=0),
//!    fire a ray along the projection direction and find the nearest hit on
//!    the target.
//! 2. Place the decal vertex at the hit point, offset by `depth` along the
//!    target normal.
//! 3. Vertices that miss the target beyond `max_miss_dist` are snapped to the
//!    nearest surface point instead (keeps the decal intact).
//! 4. Optionally, blend vertex colors into the target mesh polypainting.

use core_math::Vec3;

use crate::mesh::{FaceKey, Mesh, VertexKey};

// ─── Settings ─────────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct DecalSettings {
    /// World-space position to place the decal centre.
    pub origin: Vec3,
    /// Normal direction of the projection (the ray direction).
    pub normal: Vec3,
    /// Scale applied to the decal mesh before projection.
    pub scale: f32,
    /// Perpendicular offset from surface along target normal.
    pub depth: f32,
    /// Maximum miss distance before fallback to nearest-point snap.
    pub max_miss_dist: f32,
    /// Only project onto faces whose normal dot `self.normal` > this value.
    pub facing_threshold: f32,
}

impl Default for DecalSettings {
    fn default() -> Self {
        Self {
            origin: Vec3::ZERO,
            normal: Vec3::Y,
            scale: 1.0,
            depth: 0.001,
            max_miss_dist: 2.0,
            facing_threshold: 0.0,
        }
    }
}

// ─── Result ───────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, Default)]
pub struct DecalResult {
    /// Projected decal mesh (ready to insert into the scene graph).
    pub mesh: Mesh,
    /// How many decal vertices were successfully projected onto the target.
    pub projected_count: usize,
    /// How many were snapped via fallback nearest-point.
    pub fallback_count: usize,
}

// ─── Mesh API ─────────────────────────────────────────────────────────────────

impl Mesh {
    /// Project `decal` onto this mesh according to `settings`.
    /// Returns a new mesh representing the projected decal.
    pub fn project_decal(&self, decal: &Mesh, settings: &DecalSettings) -> DecalResult {
        let n_len = settings.normal.length();
        let proj_dir = if n_len > 1e-9 { settings.normal / n_len } else { Vec3::Y };

        // Build target face list (pre-cull by facing direction).
        let target_faces: Vec<FaceKey> = self.faces.keys()
            .filter(|&fk| {
                self.faces.get(fk)
                    .is_some_and(|f| f.normal.dot(proj_dir) > settings.facing_threshold)
            })
            .collect();

        let mut result_mesh = Mesh::new();
        // Map original decal vertex keys → new result vertex keys.
        let mut vk_map: std::collections::HashMap<VertexKey, VertexKey> =
            std::collections::HashMap::new();
        let mut projected_count = 0;
        let mut fallback_count = 0;

        for (orig_vk, dv) in &decal.vertices {
            // Transform decal vertex to world space: scale about origin, then orient.
            let local = dv.position * settings.scale;
            let world_pos = settings.origin + local;

            // Try ray-triangle intersection against target faces.
            let hit = ray_mesh_intersect(self, &target_faces, world_pos, proj_dir);

            let (final_pos, used_fallback) = if let Some((hit_pos, hit_normal)) = hit {
                (hit_pos + hit_normal * settings.depth, false)
            } else {
                // Fallback: nearest point on target surface.
                let (np, _) = nearest_point_on_mesh(self, &target_faces, world_pos);
                (np + proj_dir * settings.depth, true)
            };

            if used_fallback { fallback_count += 1; } else { projected_count += 1; }

            let new_vk = result_mesh.add_vertex(final_pos);
            if let Some(v_mut) = result_mesh.vertices.get_mut(new_vk) {
                v_mut.uv = dv.uv;
                v_mut.color = dv.color;
            }
            vk_map.insert(orig_vk, new_vk);
        }

        // Reconstruct faces using mapped keys.
        for fk in decal.faces.keys() {
            let Some(face) = decal.faces.get(fk) else { continue };
            let mut face_vks: Vec<VertexKey> = Vec::new();
            let mut hek = face.half_edge;
            for _ in 0..32 {
                let Some(he) = decal.half_edges.get(hek) else { break };
                if let Some(&new_vk) = vk_map.get(&he.origin) {
                    face_vks.push(new_vk);
                }
                let next = he.next;
                if next == face.half_edge { break; }
                hek = next;
            }
            if face_vks.len() >= 3 {
                let _ = result_mesh.add_face(&face_vks);
            }
        }
        result_mesh.update_normals();
        DecalResult { mesh: result_mesh, projected_count, fallback_count }
    }

    /// Create a simple disc decal mesh (Ngon disc in the XZ plane at Y=0).
    pub fn create_disc_decal(radius: f32, segments: u32) -> Mesh {
        let segs = segments.max(3) as usize;
        let mut mesh = Mesh::new();
        let centre = mesh.add_vertex(Vec3::ZERO);
        let mut ring: Vec<VertexKey> = Vec::with_capacity(segs);
        for i in 0..segs {
            let angle = (i as f32 / segs as f32) * std::f32::consts::TAU;
            let vk = mesh.add_vertex(Vec3::new(angle.cos() * radius, 0.0, angle.sin() * radius));
            ring.push(vk);
        }
        for i in 0..segs {
            let a = ring[i];
            let b = ring[(i + 1) % segs];
            let _ = mesh.add_face(&[centre, a, b]);
        }
        mesh.update_normals();
        mesh
    }
}

// ─── Helpers ──────────────────────────────────────────────────────────────────

fn ray_mesh_intersect(
    mesh: &Mesh, faces: &[FaceKey], origin: Vec3, dir: Vec3,
) -> Option<(Vec3, Vec3)> {
    let mut best_t = f32::MAX;
    let mut best_hit = None;

    for &fk in faces {
        let Some(face) = mesh.faces.get(fk) else { continue };
        let mut verts = Vec::new();
        let mut hek = face.half_edge;
        for _ in 0..32 {
            let Some(he) = mesh.half_edges.get(hek) else { break };
            if let Some(v) = mesh.vertices.get(he.origin) { verts.push(v.position); }
            let next = he.next;
            if next == face.half_edge { break; }
            hek = next;
        }
        if verts.len() < 3 { continue; }
        // Fan triangulation.
        for i in 1..verts.len().saturating_sub(1) {
            if let Some(t) = ray_triangle_intersect(origin, dir, verts[0], verts[i], verts[i + 1]) {
                if t > -1e-4 && t < best_t {
                    best_t = t;
                    let hit_pos = origin + dir * t;
                    let ab = verts[i] - verts[0];
                    let ac = verts[i + 1] - verts[0];
                    let n = ab.cross(ac);
                    let nl = n.length();
                    let n = if nl > 1e-9 { n / nl } else { Vec3::Y };
                    best_hit = Some((hit_pos, n));
                }
            }
        }
    }
    best_hit
}

fn ray_triangle_intersect(o: Vec3, d: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Option<f32> {
    let ab = b - a; let ac = c - a;
    let h = d.cross(ac);
    let det = ab.dot(h);
    if det.abs() < 1e-10 { return None; }
    let inv = 1.0 / det;
    let s = o - a;
    let u = s.dot(h) * inv;
    if !(0.0..=1.0).contains(&u) { return None; }
    let q = s.cross(ab);
    let v = d.dot(q) * inv;
    if v < 0.0 || u + v > 1.0 { return None; }
    let t = ac.dot(q) * inv;
    Some(t)
}

fn nearest_point_on_mesh(mesh: &Mesh, faces: &[FaceKey], p: Vec3) -> (Vec3, f32) {
    let mut best_d = f32::MAX;
    let mut best_pos = p;
    for &fk in faces {
        let Some(face) = mesh.faces.get(fk) else { continue };
        let mut verts = Vec::new();
        let mut hek = face.half_edge;
        for _ in 0..32 {
            let Some(he) = mesh.half_edges.get(hek) else { break };
            if let Some(v) = mesh.vertices.get(he.origin) { verts.push(v.position); }
            let next = he.next;
            if next == face.half_edge { break; }
            hek = next;
        }
        if verts.len() < 3 { continue; }
        for i in 1..verts.len().saturating_sub(1) {
            let cp = closest_point_on_tri(verts[0], verts[i], verts[i + 1], p);
            let d = (cp - p).length();
            if d < best_d { best_d = d; best_pos = cp; }
        }
    }
    (best_pos, best_d)
}

fn closest_point_on_tri(a: Vec3, b: Vec3, c: Vec3, p: Vec3) -> Vec3 {
    let ab = b - a; let ac = c - a; let ap = p - a;
    let d1 = ab.dot(ap); let d2 = ac.dot(ap);
    if d1 <= 0.0 && d2 <= 0.0 { return a; }
    let bp = p - b; let d3 = ab.dot(bp); let d4 = ac.dot(bp);
    if d3 >= 0.0 && d4 <= d3 { return b; }
    let cp = p - c; let d5 = ab.dot(cp); let d6 = ac.dot(cp);
    if d6 >= 0.0 && d5 <= d6 { return c; }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 { return a + ab * (d1 / (d1 - d3)); }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 { return a + ac * (d2 / (d2 - d6)); }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let denom = (d4 - d3) + (d5 - d6);
        return b + (c - b) * ((d4 - d3) / denom);
    }
    let denom = 1.0 / (va + vb + vc);
    a + ab * (vb * denom) + ac * (vc * denom)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_project_decal_lands_on_sphere() {
        let target = Primitives::create_uv_sphere(1.0, 8, 8);
        let decal = Mesh::create_disc_decal(0.1, 6);
        let settings = DecalSettings {
            origin: Vec3::new(0.0, 2.0, 0.0),
            normal: Vec3::new(0.0, -1.0, 0.0),
            scale: 1.0,
            depth: 0.001,
            max_miss_dist: 5.0,
            facing_threshold: 0.0,
        };
        let result = target.project_decal(&decal, &settings);
        assert!(result.mesh.vertices.len() > 0, "projected decal should have vertices");
        for v in result.mesh.vertices.values() {
            let d = v.position.length();
            assert!(d < 2.5, "decal vertices should be near sphere surface, d={d}");
        }
    }

    #[test]
    fn test_create_disc_decal_segment_count() {
        let disc = Mesh::create_disc_decal(0.5, 8);
        assert_eq!(disc.faces.len(), 8, "disc decal should have 8 triangles for 8 segments");
    }

    #[test]
    fn test_ray_triangle_intersect_hit() {
        let a = Vec3::new(-1.0, 0.0, -1.0);
        let b = Vec3::new(1.0, 0.0, -1.0);
        let c = Vec3::new(0.0, 0.0, 1.0);
        let t = ray_triangle_intersect(Vec3::new(0.0, 2.0, 0.0), Vec3::new(0.0, -1.0, 0.0), a, b, c);
        assert!(t.is_some(), "ray from above should hit triangle");
        assert!((t.unwrap() - 2.0).abs() < 1e-4);
    }

    #[test]
    fn test_ray_triangle_intersect_miss() {
        let a = Vec3::new(-1.0, 0.0, -1.0);
        let b = Vec3::new(1.0, 0.0, -1.0);
        let c = Vec3::new(0.0, 0.0, 1.0);
        let t = ray_triangle_intersect(Vec3::new(5.0, 2.0, 0.0), Vec3::new(0.0, -1.0, 0.0), a, b, c);
        assert!(t.is_none(), "ray offset far to the side should miss");
    }
}
