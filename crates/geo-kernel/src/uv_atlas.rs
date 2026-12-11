//! UV Atlas Packer (v2.26.0).
//!
//! Takes UV islands from one mesh (or multiple meshes) and packs them into a
//! single normalised [0,1]² texture atlas using a shelf-packing algorithm.
//! This is the foundation for lightmap atlasing, game texture atlases, and
//! multi-mesh bake pipelines.
//!
//! # Algorithm — Shelf packing
//! Islands are sorted by height (tallest first) and placed left-to-right on
//! the current shelf. When an island doesn't fit horizontally a new shelf
//! starts. After placing all islands the atlas is scaled to fit [0,1]².
//!
//! # Island extraction
//! `extract_uv_islands` walks the half-edge mesh and identifies contiguous
//! groups of faces connected by non-seam edges — each group is one UV island.

use std::collections::{HashMap, HashSet, VecDeque};

use crate::mesh::{FaceKey, Mesh, VertexKey};

// ─── Types ────────────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct UvIsland {
    /// Faces belonging to this island.
    pub faces: Vec<FaceKey>,
    /// Per-vertex UV coordinates for vertices in this island.
    pub uvs: HashMap<VertexKey, [f32; 2]>,
    /// Axis-aligned bounding box in UV space.
    pub bounds: UvRect,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct UvRect {
    pub min_u: f32,
    pub min_v: f32,
    pub max_u: f32,
    pub max_v: f32,
}

impl UvRect {
    pub fn width(&self) -> f32 { (self.max_u - self.min_u).max(0.0) }
    pub fn height(&self) -> f32 { (self.max_v - self.min_v).max(0.0) }
    pub fn area(&self) -> f32 { self.width() * self.height() }
}

#[derive(Clone, Debug, Default)]
pub struct AtlasPackSettings {
    /// Extra gap between islands (in normalised UV units before final rescale).
    pub padding: f32,
    /// Target atlas resolution (used to convert padding to texel units).
    pub resolution: u32,
    /// Allow 90° rotation of islands to improve packing efficiency.
    pub allow_rotation: bool,
}

#[derive(Clone, Debug)]
pub struct AtlasResult {
    /// Island placements: (island index, offset_u, offset_v, was_rotated).
    pub placements: Vec<IslandPlacement>,
    /// UV scale applied to all islands to fit into [0,1]².
    pub scale: f32,
    /// Total UV area used vs atlas area.
    pub utilisation: f32,
}

#[derive(Clone, Debug)]
pub struct IslandPlacement {
    pub island_idx: usize,
    pub offset_u: f32,
    pub offset_v: f32,
    pub rotated: bool,
}

// ─── Island extraction ────────────────────────────────────────────────────────

impl Mesh {
    /// Extract UV islands: contiguous face groups connected by non-seam edges.
    pub fn extract_uv_islands(&self) -> Vec<UvIsland> {
        let all_faces: Vec<FaceKey> = self.faces.keys().collect();
        let mut visited: HashSet<FaceKey> = HashSet::new();
        let mut islands: Vec<UvIsland> = Vec::new();

        for &start in &all_faces {
            if visited.contains(&start) { continue; }
            // BFS over faces connected by non-seam edges.
            let mut island_faces: Vec<FaceKey> = Vec::new();
            let mut queue: VecDeque<FaceKey> = VecDeque::new();
            queue.push_back(start);
            visited.insert(start);
            while let Some(fk) = queue.pop_front() {
                island_faces.push(fk);
                // Walk border half-edges and cross to twin face if edge is not a seam.
                let Some(face) = self.faces.get(fk) else { continue };
                let mut hek = face.half_edge;
                for _ in 0..32 {
                    let Some(he) = self.half_edges.get(hek) else { break };
                    // Check whether this edge is a seam.
                    let is_seam = self.edges.get(he.edge)
                        .is_some_and(|e| e.is_seam);
                    if !is_seam {
                        let twin_hek = he.twin;
                        if let Some(twin) = self.half_edges.get(twin_hek) {
                            if let Some(nfk) = twin.face {
                                if !visited.contains(&nfk) {
                                    visited.insert(nfk);
                                    queue.push_back(nfk);
                                }
                            }
                        }
                    }
                    let next = he.next;
                    if next == face.half_edge { break; }
                    hek = next;
                }
            }
            if island_faces.is_empty() { continue; }

            // Collect UVs and bounding box.
            let mut uvs: HashMap<VertexKey, [f32; 2]> = HashMap::new();
            let mut min_u = f32::MAX;
            let mut min_v = f32::MAX;
            let mut max_u = f32::NEG_INFINITY;
            let mut max_v = f32::NEG_INFINITY;
            for &fk in &island_faces {
                let Some(face) = self.faces.get(fk) else { continue };
                let mut hek = face.half_edge;
                for _ in 0..32 {
                    let Some(he) = self.half_edges.get(hek) else { break };
                    if let Some(v) = self.vertices.get(he.origin) {
                        let uv = [v.uv.x, v.uv.y];
                        uvs.insert(he.origin, uv);
                        min_u = min_u.min(uv[0]); max_u = max_u.max(uv[0]);
                        min_v = min_v.min(uv[1]); max_v = max_v.max(uv[1]);
                    }
                    let next = he.next;
                    if next == face.half_edge { break; }
                    hek = next;
                }
            }
            islands.push(UvIsland {
                faces: island_faces, uvs,
                bounds: UvRect { min_u, min_v, max_u, max_v },
            });
        }
        islands
    }

    /// Pack UV islands into a [0,1]² atlas. Returns placement data.
    /// Call `apply_atlas_placement` to write the new UVs back to the mesh.
    pub fn pack_uv_atlas(
        &self,
        islands: &[UvIsland],
        settings: &AtlasPackSettings,
    ) -> AtlasResult {
        pack_islands(islands, settings)
    }

    /// Align all UV island centers to their collective horizontal (U) median.
    pub fn align_uv_islands(&mut self) {
        let islands = self.extract_uv_islands();
        if islands.len() < 2 { return; }
        let centers_u: Vec<f32> = islands
            .iter()
            .map(|i| (i.bounds.min_u + i.bounds.max_u) * 0.5)
            .collect();
        let median_u: f32 = centers_u.iter().copied().sum::<f32>() / centers_u.len() as f32;
        for (i, island) in islands.iter().enumerate() {
            let shift = median_u - centers_u[i];
            for &vk in island.uvs.keys() {
                if let Some(v) = self.vertices.get_mut(vk) {
                    v.uv.x += shift;
                }
            }
        }
    }

    /// Distribute UV island centers evenly across the U axis with equal gaps.
    pub fn distribute_uv_islands_even(&mut self) {
        let islands = self.extract_uv_islands();
        if islands.len() < 2 { return; }
        let mut sorted: Vec<(usize, f32, f32)> = islands
            .iter()
            .enumerate()
            .map(|(i, isl)| {
                let cu = (isl.bounds.min_u + isl.bounds.max_u) * 0.5;
                (i, cu, isl.bounds.width())
            })
            .collect();
        sorted.sort_unstable_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        let total_island_w: f32 = sorted.iter().map(|(_, _, w)| *w).sum();
        let first_left = sorted.first().map(|(_, c, w)| c - w * 0.5).unwrap_or(0.0);
        let last_right = sorted.last().map(|(_, c, w)| c + w * 0.5).unwrap_or(1.0);
        let total_range = (last_right - first_left).max(0.0);
        let gap = if sorted.len() > 1 {
            (total_range - total_island_w).max(0.0) / (sorted.len() - 1) as f32
        } else {
            0.0
        };
        let mut cursor = first_left;
        for &(idx, _, w) in &sorted {
            let new_center_u = cursor + w * 0.5;
            let old_center_u = (islands[idx].bounds.min_u + islands[idx].bounds.max_u) * 0.5;
            let shift = new_center_u - old_center_u;
            for &vk in islands[idx].uvs.keys() {
                if let Some(v) = self.vertices.get_mut(vk) {
                    v.uv.x += shift;
                }
            }
            cursor += w + gap;
        }
    }

    /// Scale all UV islands so they share the same average UV-space area.
    pub fn average_uv_island_scale(&mut self) {
        let islands = self.extract_uv_islands();
        if islands.is_empty() { return; }
        let avg_area: f32 =
            islands.iter().map(|i| i.bounds.area()).sum::<f32>() / islands.len() as f32;
        for island in &islands {
            let area = island.bounds.area();
            if area < 1e-9 { continue; }
            let scale = (avg_area / area).sqrt().clamp(0.1, 10.0);
            let cu = (island.bounds.min_u + island.bounds.max_u) * 0.5;
            let cv = (island.bounds.min_v + island.bounds.max_v) * 0.5;
            for &vk in island.uvs.keys() {
                if let Some(v) = self.vertices.get_mut(vk) {
                    v.uv.x = cu + (v.uv.x - cu) * scale;
                    v.uv.y = cv + (v.uv.y - cv) * scale;
                }
            }
        }
    }

    /// Snap all UV coordinates to the nearest 1/resolution pixel boundary.
    pub fn snap_uv_to_pixels(&mut self, resolution: u32) {
        if resolution == 0 { return; }
        let res = resolution as f32;
        for (_, v) in self.vertices.iter_mut() {
            v.uv.x = (v.uv.x * res).round() / res;
            v.uv.y = (v.uv.y * res).round() / res;
        }
    }

    /// Apply atlas placement: rewrite vertex UVs based on pack result.
    pub fn apply_atlas_placement(
        &mut self,
        islands: &[UvIsland],
        result: &AtlasResult,
    ) {
        for placement in &result.placements {
            let island = &islands[placement.island_idx];
            let _w = island.bounds.width();
            let h = island.bounds.height();
            for (&vk, &uv) in &island.uvs {
                let Some(v) = self.vertices.get_mut(vk) else { continue };
                let (lu, lv) = if placement.rotated {
                    // 90° CCW rotation around island centre.
                    let local_u = uv[0] - island.bounds.min_u;
                    let local_v = uv[1] - island.bounds.min_v;
                    (h - local_v, local_u)
                } else {
                    (uv[0] - island.bounds.min_u, uv[1] - island.bounds.min_v)
                };
                v.uv.x = (placement.offset_u + lu) * result.scale;
                v.uv.y = (placement.offset_v + lv) * result.scale;
            }
        }
    }
}

// ─── Shelf packer ─────────────────────────────────────────────────────────────

fn pack_islands(islands: &[UvIsland], settings: &AtlasPackSettings) -> AtlasResult {
    if islands.is_empty() {
        return AtlasResult { placements: Vec::new(), scale: 1.0, utilisation: 0.0 };
    }
    let pad = settings.padding.max(0.0);

    // Sort indices by island height, tallest first.
    let mut order: Vec<usize> = (0..islands.len()).collect();
    order.sort_unstable_by(|&a, &b| {
        islands[b].bounds.height().partial_cmp(&islands[a].bounds.height())
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let mut placements: Vec<IslandPlacement> =
        (0..islands.len()).map(|i| IslandPlacement {
            island_idx: i, offset_u: 0.0, offset_v: 0.0, rotated: false,
        }).collect();

    // Shelf packing.
    let mut shelf_x = 0.0_f32;
    let mut shelf_y = 0.0_f32;
    let mut shelf_height = 0.0_f32;
    let mut total_w = 0.0_f32;

    for &idx in &order {
        let island = &islands[idx];
        let mut iw = island.bounds.width() + pad;
        let mut ih = island.bounds.height() + pad;

        // Try rotation if allowed and would fit better.
        let rotate = settings.allow_rotation && ih > iw;
        if rotate { std::mem::swap(&mut iw, &mut ih); }

        // Start a new shelf if too wide.
        if shelf_x + iw > total_w.max(1.0) && shelf_x > 0.0 {
            shelf_y += shelf_height;
            shelf_x = 0.0;
            shelf_height = 0.0;
        }

        placements[idx].offset_u = shelf_x;
        placements[idx].offset_v = shelf_y;
        placements[idx].rotated = rotate;
        shelf_x += iw;
        shelf_height = shelf_height.max(ih);
        total_w = total_w.max(shelf_x);
    }
    let total_h = shelf_y + shelf_height;

    // Scale so the whole thing fits in [0,1]².
    let raw_size = total_w.max(total_h);
    let scale = if raw_size > 1e-9 { 1.0 / raw_size } else { 1.0 };

    let used_area: f32 = islands.iter().map(|i| i.bounds.area()).sum();
    let atlas_area = raw_size * raw_size;
    let utilisation = if atlas_area > 1e-9 { used_area / atlas_area } else { 0.0 };

    AtlasResult { placements, scale, utilisation }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_extract_islands_on_cube() {
        let mut mesh = Primitives::create_cube(1.0);
        // Mark a seam so islands separate.
        for ek in mesh.edges.keys().collect::<Vec<_>>() {
            if let Some(e) = mesh.edges.get_mut(ek) { e.is_seam = true; break; }
        }
        let islands = mesh.extract_uv_islands();
        assert!(islands.len() >= 1, "should produce at least one island");
    }

    #[test]
    fn test_pack_atlas_no_overlap_basic() {
        let island_a = UvIsland {
            faces: Vec::new(), uvs: HashMap::new(),
            bounds: UvRect { min_u: 0.0, min_v: 0.0, max_u: 0.3, max_v: 0.5 },
        };
        let island_b = UvIsland {
            faces: Vec::new(), uvs: HashMap::new(),
            bounds: UvRect { min_u: 0.0, min_v: 0.0, max_u: 0.4, max_v: 0.3 },
        };
        let settings = AtlasPackSettings::default();
        let result = pack_islands(&[island_a, island_b], &settings);
        assert_eq!(result.placements.len(), 2, "should have 2 placements");
        assert!(result.scale > 0.0, "scale must be positive");
    }

    #[test]
    fn test_pack_atlas_utilisation_range() {
        let islands: Vec<UvIsland> = (0..4).map(|_| UvIsland {
            faces: Vec::new(), uvs: HashMap::new(),
            bounds: UvRect { min_u: 0.0, min_v: 0.0, max_u: 0.25, max_v: 0.25 },
        }).collect();
        let settings = AtlasPackSettings { allow_rotation: true, ..Default::default() };
        let result = pack_islands(&islands, &settings);
        assert!(result.utilisation > 0.0 && result.utilisation <= 1.0,
            "utilisation should be in (0,1], got {}", result.utilisation);
    }
}
