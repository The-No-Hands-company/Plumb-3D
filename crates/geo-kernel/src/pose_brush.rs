//! Pose Brush & Free-Form Deformation Cage.
//!
//! Implements ZBrush Transpose-style bone-free character posing:
//! the artist clicks to place a rotation pivot, then drags to rotate or translate
//! a limb using smoothstep-falloff weighting. Also provides a trilinear FFD cage
//! deformer for large-scale blocking and silhouette shaping.

use core_math::Vec3;

use crate::mesh::{Mesh, VertexKey};
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

/// Pose brush for bone-free rotation and translation deformation around a pivot point.
#[derive(Debug, Clone)]
pub struct PoseBrush {
    /// World-space rotation and influence pivot.
    pub pivot: Vec3,
    /// Inner radius: vertices within this distance receive full (1.0) influence weight.
    pub radius: f32,
    /// Outer boundary multiplier (outer = radius * falloff_scale).
    pub falloff_scale: f32,
    /// Overall deformation strength scale (0.0..=1.0).
    pub strength: f32,
    /// Principal rotation axis in world space (auto-normalized on use).
    pub rotation_axis: Vec3,
    /// Use geodesic/topological mesh distance instead of Euclidean sphere radius.
    pub topological_falloff: bool,
    /// Stop topological propagation across Face Set / Polygroup boundaries.
    pub respect_face_sets: bool,
}

impl Default for PoseBrush {
    fn default() -> Self {
        Self {
            pivot: Vec3::ZERO,
            radius: 0.8,
            falloff_scale: 1.5,
            strength: 0.8,
            rotation_axis: Vec3::Y,
            topological_falloff: true,
            respect_face_sets: true,
        }
    }
}

impl PoseBrush {
    pub fn new(pivot: Vec3, radius: f32, axis: Vec3) -> Self {
        Self {
            pivot,
            radius,
            rotation_axis: axis.normalize_or_zero(),
            ..Default::default()
        }
    }

    /// Computes per-vertex influence weight using smoothstep falloff from a distance value.
    #[inline]
    fn weight_from_distance(&self, dist: f32) -> f32 {
        let outer = (self.radius * self.falloff_scale).max(self.radius + 1e-4);
        if dist <= self.radius {
            1.0
        } else if dist <= outer {
            let t = (dist - self.radius) / (outer - self.radius);
            let m = 1.0 - t;
            m * m * (3.0 - 2.0 * m)
        } else {
            0.0
        }
    }

    /// Computes per-vertex influence weight using Euclidean smoothstep falloff from pivot.
    pub fn weight_for_vertex(&self, pos: Vec3) -> f32 {
        self.weight_from_distance((pos - self.pivot).length())
    }

    /// Computes `(VertexKey, weight)` pairs using either topological Dijkstra distance
    /// (stopping at `outer` and optionally Face Set boundaries) or Euclidean distance.
    fn compute_pose_weights(&self, mesh: &Mesh) -> Vec<(VertexKey, f32)> {
        if !self.topological_falloff || mesh.vertices.is_empty() {
            return mesh
                .vertices
                .iter()
                .map(|(k, v)| (k, self.weight_for_vertex(v.position)))
                .filter(|(_, w)| *w > 1e-5)
                .collect();
        }

        let Some((seed_vk, seed_pos)) = mesh
            .vertices
            .iter()
            .min_by(|(_, a), (_, b)| {
                a.position
                    .distance_squared(self.pivot)
                    .total_cmp(&b.position.distance_squared(self.pivot))
            })
            .map(|(k, v)| (k, v.position))
        else {
            return Vec::new();
        };

        let outer = (self.radius * self.falloff_scale).max(self.radius + 1e-4);
        let seed_dist = seed_pos.distance(self.pivot);
        if seed_dist > outer {
            return Vec::new();
        }

        // Determine seed face material/polygroup ID if respect_face_sets is enabled
        let seed_face_set: Option<u32> = if self.respect_face_sets {
            mesh.faces
                .iter()
                .find(|(fk, _)| mesh.face_vertices(*fk).contains(&seed_vk))
                .map(|(_, f)| f.material_id)
        } else {
            None
        };

        // Build adjacency list limited to vertices that are allowed by face_set
        let mut allowed_v: HashMap<VertexKey, bool> = HashMap::with_capacity(mesh.vertices.len());
        if let Some(target_fs) = seed_face_set {
            for (fk, f) in &mesh.faces {
                if f.material_id == target_fs {
                    for vk in mesh.face_vertices(fk) {
                        allowed_v.insert(vk, true);
                    }
                }
            }
        }

        #[derive(Clone, Copy)]
        struct State {
            dist: f32,
            vk: VertexKey,
        }
        impl PartialEq for State {
            fn eq(&self, other: &Self) -> bool {
                self.dist == other.dist
            }
        }
        impl Eq for State {}
        impl Ord for State {
            fn cmp(&self, other: &Self) -> Ordering {
                other.dist.total_cmp(&self.dist)
            }
        }
        impl PartialOrd for State {
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
                Some(self.cmp(other))
            }
        }

        let mut dists: HashMap<VertexKey, f32> = HashMap::with_capacity(256);
        let mut heap = BinaryHeap::new();
        dists.insert(seed_vk, seed_dist);
        heap.push(State {
            dist: seed_dist,
            vk: seed_vk,
        });

        while let Some(State { dist, vk }) = heap.pop() {
            if dist > *dists.get(&vk).unwrap_or(&f32::INFINITY) {
                continue;
            }
            let p0 = mesh.vertices[vk].position;
            for nb in mesh.vertex_neighbors(vk) {
                if seed_face_set.is_some() && !allowed_v.contains_key(&nb) {
                    continue;
                }
                let next_d = dist + p0.distance(mesh.vertices[nb].position);
                if next_d <= outer && next_d < *dists.get(&nb).unwrap_or(&f32::INFINITY) {
                    dists.insert(nb, next_d);
                    heap.push(State {
                        dist: next_d,
                        vk: nb,
                    });
                }
            }
        }

        dists
            .into_iter()
            .filter_map(|(vk, d)| {
                let w = self.weight_from_distance(d);
                (w > 1e-5).then_some((vk, w))
            })
            .collect()
    }

    /// Applies a rotation of `angle` radians around the pose pivot+axis to the mesh.
    pub fn apply_rotation(&self, mesh: &mut Mesh, angle: f32) -> usize {
        let axis = self.rotation_axis.normalize_or_zero();
        let pairs = self.compute_pose_weights(mesh);

        let mut count = 0;
        for (vk, weight) in pairs {
            if let Some(v) = mesh.vertices.get_mut(vk) {
                let eff_angle = angle * weight * self.strength;
                let cos_e = eff_angle.cos();
                let sin_e = eff_angle.sin();
                let rel = v.position - self.pivot;
                // Rodrigues rotation formula
                let rotated = rel * cos_e
                    + axis.cross(rel) * sin_e
                    + axis * (axis.dot(rel) * (1.0 - cos_e));
                v.position = self.pivot + rotated;
                count += 1;
            }
        }
        if count > 0 {
            mesh.update_normals();
        }
        count
    }

    /// Applies a translation offset to affected vertices, weighted by pose influence.
    pub fn apply_translation(&self, mesh: &mut Mesh, delta: Vec3) -> usize {
        let pairs = self.compute_pose_weights(mesh);

        let mut count = 0;
        for (vk, weight) in pairs {
            if let Some(v) = mesh.vertices.get_mut(vk) {
                v.position += delta * (weight * self.strength);
                count += 1;
            }
        }
        if count > 0 {
            mesh.update_normals();
        }
        count
    }
}

/// Trilinear Free-Form Deformation cage for large-scale mesh shaping.
/// Wraps the mesh in a lattice of control points; moving any control point deforms
/// all enclosed mesh vertices via trilinear interpolation.
#[derive(Debug, Clone)]
pub struct FfdCage {
    /// Resolution along [X, Y, Z] axes (number of control points per edge side).
    pub resolution: [usize; 3],
    /// Cage axis-aligned bounding box minimum corner.
    pub min: Vec3,
    /// Cage axis-aligned bounding box maximum corner.
    pub max: Vec3,
    /// Flattened control point grid in [z][y][x] row-major order.
    pub control_points: Vec<Vec3>,
}

impl FfdCage {
    /// Creates an FFD cage tightly fitting the mesh's axis-aligned bounding box + `padding`.
    pub fn fit_to_mesh(mesh: &Mesh, resolution: [usize; 3], padding: f32) -> Self {
        let mut mn = Vec3::new(f32::MAX, f32::MAX, f32::MAX);
        let mut mx = Vec3::new(f32::MIN, f32::MIN, f32::MIN);
        for v in mesh.vertices.values() {
            mn.x = mn.x.min(v.position.x);
            mn.y = mn.y.min(v.position.y);
            mn.z = mn.z.min(v.position.z);
            mx.x = mx.x.max(v.position.x);
            mx.y = mx.y.max(v.position.y);
            mx.z = mx.z.max(v.position.z);
        }
        let pad = Vec3::splat(padding);
        let mn = mn - pad;
        let mx = mx + pad;
        let [rx, ry, rz] = resolution;
        let mut control_points = Vec::with_capacity(rx * ry * rz);
        for iz in 0..rz {
            let tz = iz as f32 / (rz - 1).max(1) as f32;
            for iy in 0..ry {
                let ty = iy as f32 / (ry - 1).max(1) as f32;
                for ix in 0..rx {
                    let tx = ix as f32 / (rx - 1).max(1) as f32;
                    control_points.push(Vec3::new(
                        mn.x + (mx.x - mn.x) * tx,
                        mn.y + (mx.y - mn.y) * ty,
                        mn.z + (mx.z - mn.z) * tz,
                    ));
                }
            }
        }
        Self { resolution, min: mn, max: mx, control_points }
    }

    fn cp_index(&self, ix: usize, iy: usize, iz: usize) -> usize {
        let [rx, ry, _] = self.resolution;
        iz * ry * rx + iy * rx + ix
    }

    /// Evaluates the trilinear deformed position for a point in object space.
    pub fn evaluate(&self, pos: Vec3) -> Vec3 {
        let ext = self.max - self.min;
        let tx = ((pos.x - self.min.x) / ext.x.max(1e-6)).clamp(0.0, 1.0);
        let ty = ((pos.y - self.min.y) / ext.y.max(1e-6)).clamp(0.0, 1.0);
        let tz = ((pos.z - self.min.z) / ext.z.max(1e-6)).clamp(0.0, 1.0);
        let [rx, ry, rz] = self.resolution;
        let fx = tx * (rx - 1) as f32;
        let fy = ty * (ry - 1) as f32;
        let fz = tz * (rz - 1) as f32;
        let ix0 = (fx.floor() as usize).min(rx.saturating_sub(2));
        let iy0 = (fy.floor() as usize).min(ry.saturating_sub(2));
        let iz0 = (fz.floor() as usize).min(rz.saturating_sub(2));
        let ux = fx - ix0 as f32;
        let uy = fy - iy0 as f32;
        let uz = fz - iz0 as f32;
        let (ix1, iy1, iz1) = (ix0 + 1, iy0 + 1, iz0 + 1);
        let p000 = self.control_points[self.cp_index(ix0, iy0, iz0)];
        let p100 = self.control_points[self.cp_index(ix1, iy0, iz0)];
        let p010 = self.control_points[self.cp_index(ix0, iy1, iz0)];
        let p110 = self.control_points[self.cp_index(ix1, iy1, iz0)];
        let p001 = self.control_points[self.cp_index(ix0, iy0, iz1)];
        let p101 = self.control_points[self.cp_index(ix1, iy0, iz1)];
        let p011 = self.control_points[self.cp_index(ix0, iy1, iz1)];
        let p111 = self.control_points[self.cp_index(ix1, iy1, iz1)];
        let lerp = |a: Vec3, b: Vec3, t: f32| a * (1.0 - t) + b * t;
        let p0 = lerp(lerp(p000, p100, ux), lerp(p010, p110, ux), uy);
        let p1 = lerp(lerp(p001, p101, ux), lerp(p011, p111, ux), uy);
        lerp(p0, p1, uz)
    }

    /// Applies FFD deformation to all mesh vertices using the current control point positions.
    pub fn apply_to_mesh(&self, mesh: &mut Mesh) {
        for v in mesh.vertices.values_mut() {
            v.position = self.evaluate(v.position);
        }
        mesh.update_normals();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_pose_brush_rotation_affects_mesh() {
        let mut mesh = Primitives::create_cube(2.0);
        let pose = PoseBrush {
            pivot: Vec3::ZERO,
            radius: 2.0,
            falloff_scale: 1.5,
            strength: 1.0,
            rotation_axis: Vec3::Y,
            ..Default::default()
        };
        let affected = pose.apply_rotation(&mut mesh, std::f32::consts::FRAC_PI_4);
        assert!(affected > 0);
    }

    #[test]
    fn test_pose_brush_translation() {
        let mut mesh = Primitives::create_cube(2.0);
        let pose = PoseBrush { pivot: Vec3::ZERO, radius: 3.0, ..Default::default() };
        let affected = pose.apply_translation(&mut mesh, Vec3::new(0.5, 0.0, 0.0));
        assert!(affected > 0);
    }

    #[test]
    fn test_pose_brush_zero_radius_no_affect() {
        let mut mesh = Primitives::create_cube(2.0);
        let pose = PoseBrush {
            pivot: Vec3::new(100.0, 0.0, 0.0),
            radius: 0.001,
            ..Default::default()
        };
        let affected = pose.apply_rotation(&mut mesh, 1.0);
        assert_eq!(affected, 0);
    }

    #[test]
    fn test_ffd_cage_creation_and_apply() {
        let mesh = Primitives::create_cube(2.0);
        let cage = FfdCage::fit_to_mesh(&mesh, [2, 2, 2], 0.5);
        assert_eq!(cage.control_points.len(), 8);
        let mut deformed = mesh.clone();
        cage.apply_to_mesh(&mut deformed);
        assert_eq!(deformed.vertices.len(), mesh.vertices.len());
    }

    #[test]
    fn test_ffd_cage_trilinear_evaluation() {
        let mesh = Primitives::create_cube(2.0);
        let cage = FfdCage::fit_to_mesh(&mesh, [2, 2, 2], 0.5);
        let center = cage.evaluate(Vec3::ZERO);
        assert!(center.length() < 10.0);
    }
}
