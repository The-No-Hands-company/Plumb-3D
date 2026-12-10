use crate::mesh::{Mesh, MeshError, VertexKey};
use crate::sculpt::SculptSettings;
use crate::sculpt_layers::SculptLayerStack;
use crate::subdivision::CatmullClarkModifier;
use core_math::{vec3, Vec3};
use std::collections::HashMap;

/// Multi-resolution subdivision level state preserving base topology and high-frequency delta sculpting
#[derive(Debug, Clone)]
pub struct MultiresLevel {
    pub level: usize,
    pub mesh: Mesh,
    /// High-frequency displacement delta vectors relative to the recursively subdivided base mesh
    pub displacement_deltas: HashMap<VertexKey, Vec3>,
    /// Non-destructive sculpt layer stack managing differential details on this level
    pub layers: SculptLayerStack,
}

/// Multi-Resolution hierarchical digital sculpting system (ZBrush Multires / Mudbox style)
#[derive(Debug, Clone)]
pub struct MultiresMesh {
    pub base_mesh: Mesh,
    pub levels: Vec<MultiresLevel>,
    pub current_level: usize,
    pub max_level: usize,
}

impl MultiresMesh {
    /// Creates a new Multi-Resolution mesh initialized at Level 0 from an existing base mesh
    #[must_use = "handle or propagate the result"]
    pub fn new(base_mesh: Mesh, max_levels: usize) -> Result<Self, MeshError> {
        let max_l = max_levels.clamp(0, 5);
        let mut multires = Self {
            base_mesh: base_mesh.clone(),
            levels: Vec::with_capacity(max_l + 1),
            current_level: 0,
            max_level: max_l,
        };

        // Level 0 is the unmodified base mesh
        multires.levels.push(MultiresLevel {
            level: 0,
            mesh: base_mesh,
            displacement_deltas: HashMap::new(),
            layers: SculptLayerStack::new(),
        });

        // Pre-subdivide up to max_levels
        for l in 1..=max_l {
            let prev_mesh = &multires.levels[l - 1].mesh;
            let sub_mesh = CatmullClarkModifier::subdivide_once(prev_mesh)
                .unwrap_or_else(|_| prev_mesh.clone());
            multires.levels.push(MultiresLevel {
                level: l,
                mesh: sub_mesh,
                displacement_deltas: HashMap::new(),
                layers: SculptLayerStack::new(),
            });
        }

        Ok(multires)
    }

    /// Sets the active multi-resolution level for sculpting or viewport display
    #[must_use = "handle or propagate the result"]
    pub fn set_active_level(&mut self, target_level: usize) -> Result<(), MeshError> {
        if target_level >= self.levels.len() {
            return Err(MeshError::InvariantFailed(
                "Requested multires level exceeds allocated depth".into(),
            ));
        }

        // 1. Cache displacement deltas from current level before switching
        self.extract_current_deltas();

        self.current_level = target_level;
        Ok(())
    }

    /// Returns a reference to the active mesh at the current multires level
    pub fn active_mesh(&self) -> &Mesh {
        &self.levels[self.current_level].mesh
    }

    /// Returns a mutable reference to the active mesh for digital sculpting
    pub fn active_mesh_mut(&mut self) -> &mut Mesh {
        &mut self.levels[self.current_level].mesh
    }

    /// Returns an immutable reference to the active level's sculpt layer stack
    pub fn active_layers(&self) -> &SculptLayerStack {
        &self.levels[self.current_level].layers
    }

    /// Returns a mutable reference to the active level's sculpt layer stack
    pub fn active_layers_mut(&mut self) -> &mut SculptLayerStack {
        &mut self.levels[self.current_level].layers
    }

    /// Adds a new non-destructive sculpt layer to the active level
    pub fn add_sculpt_layer(&mut self, name: &str) -> u64 {
        self.levels[self.current_level].layers.add_layer(name)
    }

    /// Performs a digital sculpt stroke on the active multires level and updates high-frequency displacement deltas
    pub fn apply_sculpt_stroke(
        &mut self,
        hit_point: Vec3,
        hit_normal: Vec3,
        sculpt_settings: &SculptSettings,
        motion_delta: Option<Vec3>,
    ) -> usize {
        let pre_positions: HashMap<VertexKey, Vec3> = self.levels[self.current_level]
            .mesh
            .vertices
            .iter()
            .map(|(k, v)| (k, v.position))
            .collect();

        let affected = self.levels[self.current_level].mesh.apply_sculpt_brush(
            hit_point,
            hit_normal,
            sculpt_settings,
            motion_delta,
        );

        if affected > 0 {
            let active_level = &mut self.levels[self.current_level];
            if let Some(active_layer) = active_level.layers.active_layer_mut() {
                for (k, v) in &active_level.mesh.vertices {
                    if let Some(&pre_pos) = pre_positions.get(&k) {
                        let stroke_disp = v.position - pre_pos;
                        if stroke_disp.length_squared() > 1e-12 {
                            active_layer.add_delta(k, stroke_disp);
                        }
                    }
                }
            }
        }

        self.extract_current_deltas();
        affected
    }

    /// Extracts displacement deltas by comparing current vertex positions against the base Catmull-Clark subdivision
    fn extract_current_deltas(&mut self) {
        if self.current_level == 0 {
            return;
        }

        // Compute pure base subdivision without sculpt displacement
        let mut clean_sub = self.base_mesh.clone();
        for _ in 0..self.current_level {
            clean_sub = CatmullClarkModifier::subdivide_once(&clean_sub).unwrap_or(clean_sub);
        }

        let active = &self.levels[self.current_level].mesh;
        let mut deltas = HashMap::new();

        for (vk, v) in &active.vertices {
            if let Some(clean_v) = clean_sub.vertices.get(vk) {
                let delta = v.position - clean_v.position;
                if delta.length_squared() > 1e-8 {
                    deltas.insert(vk, delta);
                }
            }
        }

        self.levels[self.current_level].displacement_deltas = deltas;
    }

    /// Bakes high-frequency sculpted micro-details into a 32-bit floating point Vector Displacement Map (VDM)
    pub fn bake_vdm(&self, width: usize, height: usize) -> Vec<[f32; 4]> {
        let size = width * height;
        let mut vdm = vec![[0.0, 0.0, 0.0, 1.0]; size];

        let Some(high_level) = self.levels.last() else {
            return vdm;
        };
        let tw = width as f32;
        let th = height as f32;

        for (&vk, &delta) in &high_level.displacement_deltas {
            if let Some(v) = high_level.mesh.vertices.get(vk) {
                let u = v.uv.x.rem_euclid(1.0);
                let val_v = v.uv.y.rem_euclid(1.0);
                let px = ((u * tw) as usize).min(width.saturating_sub(1));
                let py = ((val_v * th) as usize).min(height.saturating_sub(1));

                // Project delta into local tangent space
                let n = v.normal;
                let arbitrary = if n.y.abs() < 0.9 {
                    vec3(0.0, 1.0, 0.0)
                } else {
                    vec3(1.0, 0.0, 0.0)
                };
                let tangent = n.cross(arbitrary).normalize();
                let bitangent = n.cross(tangent).normalize();

                let tangent_dx = delta.dot(tangent);
                let tangent_dy = delta.dot(bitangent);
                let tangent_dz = delta.dot(n);

                let idx = py * width + px;
                vdm[idx] = [tangent_dx, tangent_dy, tangent_dz, 1.0];
            }
        }

        vdm
    }

    /// Bakes tangent-space normal map delta from highest multires level onto base UVs
    pub fn bake_tangent_normal_map(&self, width: usize, height: usize) -> Vec<[u8; 4]> {
        let size = width * height;
        let mut normal_map = vec![[128, 128, 255, 255]; size]; // Neutral tangent normal (0, 0, 1)

        let Some(high_level) = self.levels.last() else {
            return normal_map;
        };
        let tw = width as f32;
        let th = height as f32;

        for v in high_level.mesh.vertices.values() {
            let u = v.uv.x.rem_euclid(1.0);
            let val_v = v.uv.y.rem_euclid(1.0);
            let px = ((u * tw) as usize).min(width.saturating_sub(1));
            let py = ((val_v * th) as usize).min(height.saturating_sub(1));

            let n = v.normal;
            let nx = ((n.x * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0) as u8;
            let ny = ((n.y * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0) as u8;
            let nz = ((n.z * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0) as u8;

            let idx = py * width + px;
            normal_map[idx] = [nx, ny, nz, 255];
        }

        normal_map
    }
}

fn tangent_frame(normal: Vec3) -> (Vec3, Vec3, Vec3) {
    let n = normal.normalize_or_zero();
    let n = if n.length_squared() > 1e-6 { n } else { Vec3::Y };
    let up = if n.y.abs() < 0.99 { Vec3::Y } else { Vec3::X };
    let t = n.cross(up).normalize_or_zero();
    let b = n.cross(t).normalize_or_zero();
    (t, b, n)
}

/// Propagates sculpt edits across multiresolution levels while preserving high-frequency
/// tangent-space displacement details when stepping up or down.
pub fn propagate_multires_levels(
    levels: &mut [Mesh],
    base_levels: &mut Vec<Mesh>,
    from_idx: usize,
    to_idx: usize,
) {
    if levels.is_empty() || from_idx == to_idx || from_idx >= levels.len() || to_idx >= levels.len() {
        return;
    }
    if base_levels.len() != levels.len() {
        *base_levels = levels.to_vec();
    }

    if from_idx < to_idx {
        for l in from_idx..to_idx {
            let Ok(new_base) = CatmullClarkModifier::subdivide_once(&levels[l]) else {
                break;
            };
            if base_levels[l + 1].vertices.len() == new_base.vertices.len()
                && levels[l + 1].vertices.len() == new_base.vertices.len()
            {
                let old_base_verts: Vec<_> = base_levels[l + 1].vertices.values().collect();
                let old_fine_pos: Vec<Vec3> =
                    levels[l + 1].vertices.values().map(|v| v.position).collect();
                let new_base_verts: Vec<_> = new_base.vertices.values().collect();
                let fine_keys: Vec<_> = levels[l + 1].vertices.keys().collect();
                for (idx, fk) in fine_keys.into_iter().enumerate() {
                    let ob = old_base_verts[idx];
                    let of_pos = old_fine_pos[idx];
                    let nb = new_base_verts[idx];
                    let world_delta = of_pos - ob.position;
                    let (t0, b0, n0) = tangent_frame(ob.normal);
                    let (t1, b1, n1) = tangent_frame(nb.normal);
                    let local_t = world_delta.dot(t0);
                    let local_b = world_delta.dot(b0);
                    let local_n = world_delta.dot(n0);
                    let world_reconstructed = t1 * local_t + b1 * local_b + n1 * local_n;
                    if let Some(fv) = levels[l + 1].vertices.get_mut(fk) {
                        fv.position = nb.position + world_reconstructed;
                    }
                }
                levels[l + 1].update_normals();
            } else {
                levels[l + 1] = new_base.clone();
            }
            base_levels[l + 1] = new_base;
        }
    } else {
        for l in (to_idx..from_idx).rev() {
            let fine_pairs: Vec<(Vec3, Vec3)> = base_levels[l + 1]
                .vertices
                .values()
                .zip(levels[l + 1].vertices.values())
                .map(|(b, f)| (b.position, f.position - b.position))
                .collect();
            if fine_pairs.is_empty() {
                continue;
            }
            let coarse_keys: Vec<_> = levels[l].vertices.keys().collect();
            let coarse_deltas: Vec<(_, Vec3)> = if coarse_keys.len() > 512 {
                use rayon::prelude::*;
                coarse_keys
                    .par_iter()
                    .map(|&ck| {
                        let c_pos = levels[l].vertices[ck].position;
                        let mut best_d2 = f32::MAX;
                        let mut best_delta = Vec3::ZERO;
                        for &(b_pos, delta) in &fine_pairs {
                            let d2 = (b_pos - c_pos).length_squared();
                            if d2 < best_d2 {
                                best_d2 = d2;
                                best_delta = delta;
                            }
                        }
                        (ck, c_pos + best_delta * 0.5)
                    })
                    .collect()
            } else {
                coarse_keys
                    .iter()
                    .map(|&ck| {
                        let c_pos = levels[l].vertices[ck].position;
                        let mut best_d2 = f32::MAX;
                        let mut best_delta = Vec3::ZERO;
                        for &(b_pos, delta) in &fine_pairs {
                            let d2 = (b_pos - c_pos).length_squared();
                            if d2 < best_d2 {
                                best_d2 = d2;
                                best_delta = delta;
                            }
                        }
                        (ck, c_pos + best_delta * 0.5)
                    })
                    .collect()
            };
            for (ck, new_pos) in coarse_deltas {
                if let Some(cv) = levels[l].vertices.get_mut(ck) {
                    cv.position = new_pos;
                }
            }
            levels[l].update_normals();
            base_levels[l] = levels[l].clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;
    use crate::sculpt::{BrushFalloff, SculptBrush};

    #[test]
    fn test_multires_subdivision_levels() {
        let cube = Primitives::create_cube(2.0);
        let multires = MultiresMesh::new(cube, 2).expect("Multires creation");

        assert_eq!(multires.levels.len(), 3);
        assert_eq!(multires.current_level, 0);

        // Level 0 has 8 vertices, Level 1 has subdivided vertices, Level 2 has more
        assert_eq!(multires.levels[0].mesh.vertices.len(), 8);
        assert!(multires.levels[1].mesh.vertices.len() > 8);
        assert!(multires.levels[2].mesh.vertices.len() > multires.levels[1].mesh.vertices.len());
    }

    #[test]
    fn test_multires_sculpt_and_level_switching() {
        let cube = Primitives::create_cube(2.0);
        let mut multires = MultiresMesh::new(cube, 2).expect("Multires creation");

        // Switch to Level 2 to sculpt high-resolution details
        multires.set_active_level(2).expect("Switch level");
        assert_eq!(multires.current_level, 2);

        let sculpt_settings = SculptSettings {
            brush: SculptBrush::Inflate,
            radius: 1.5,
            strength: 0.8,
            falloff: BrushFalloff::Smooth,
            invert: false,
            ..Default::default()
        };

        let affected = multires.apply_sculpt_stroke(
            vec3(0.0, 1.0, 0.0),
            vec3(0.0, 1.0, 0.0),
            &sculpt_settings,
            None,
        );
        assert!(affected > 0);

        // Verify high-level displacement deltas were recorded
        assert!(!multires.levels[2].displacement_deltas.is_empty());

        // Drop back to Level 0 (base low-poly mesh preserved for rigging/animation)
        multires
            .set_active_level(0)
            .expect("Switch back to Level 0");
        assert_eq!(multires.current_level, 0);
        assert_eq!(multires.active_mesh().vertices.len(), 8);
    }

    #[test]
    fn test_multires_vdm_baking() {
        let mut cube = Primitives::create_cube(2.0);
        cube.generate_box_uv();
        let mut multires = MultiresMesh::new(cube, 1).expect("Multires creation");

        multires.set_active_level(1).expect("Switch level");
        let settings = SculptSettings {
            brush: SculptBrush::Draw,
            radius: 1.0,
            strength: 0.5,
            falloff: BrushFalloff::Smooth,
            invert: false,
            ..Default::default()
        };
        multires.apply_sculpt_stroke(vec3(0.0, 1.0, 0.0), vec3(0.0, 1.0, 0.0), &settings, None);

        let vdm = multires.bake_vdm(64, 64);
        assert_eq!(vdm.len(), 64 * 64);

        let normal_map = multires.bake_tangent_normal_map(64, 64);
        assert_eq!(normal_map.len(), 64 * 64);
    }

    #[test]
    fn test_multires_sculpt_layer_integration() {
        let cube = Primitives::create_cube(2.0);
        let mut multires = MultiresMesh::new(cube, 1).expect("Multires creation");
        multires.set_active_level(1).expect("Switch level");

        let layer_id = multires.add_sculpt_layer("Fine Pores");
        assert_eq!(multires.active_layers().len(), 1);
        assert_eq!(multires.active_layers().active_layer_id(), Some(layer_id));

        let settings = SculptSettings {
            brush: SculptBrush::Inflate,
            radius: 1.2,
            strength: 0.6,
            falloff: BrushFalloff::Smooth,
            invert: false,
            ..Default::default()
        };

        let affected =
            multires.apply_sculpt_stroke(vec3(0.0, 1.0, 0.0), vec3(0.0, 1.0, 0.0), &settings, None);
        assert!(affected > 0);

        let active_layer = multires.active_layers().active_layer().unwrap();
        assert!(!active_layer.deltas.is_empty());
    }

    #[test]
    fn test_propagate_multires_levels_preserves_tangent_detail() {
        let l0 = Primitives::create_cube(1.0);
        let l1 = CatmullClarkModifier::subdivide_once(&l0).expect("subdiv l1");
        let mut levels = vec![l0.clone(), l1.clone()];
        let mut base_levels = vec![l0, l1];

        let vk1 = levels[1].vertices.keys().next().expect("v1");
        levels[1].vertices[vk1].position += Vec3::new(0.0, 0.25, 0.0);

        propagate_multires_levels(&mut levels, &mut base_levels, 1, 0);
        let vk0 = levels[0].vertices.keys().next().expect("v0");
        levels[0].vertices[vk0].position += Vec3::new(0.5, 0.0, 0.0);
        propagate_multires_levels(&mut levels, &mut base_levels, 0, 1);

        let moved_diff =
            (levels[1].vertices[vk1].position - base_levels[1].vertices[vk1].position).length();
        assert!(moved_diff > 0.05);
    }
}
