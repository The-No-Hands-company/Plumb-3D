use crate::corner_table::table::CornerTable;
use crate::sculpt::{SculptBrush, SculptSettings};
use core_math::Vec3;

/// Face-count threshold above which sculpt meshes automatically promote to the
/// compact contiguous `CornerTable` backend for multi-million-poly scaling.
pub const CORNER_TABLE_AUTO_TIER_FACES: usize = 25_000;

/// Brush types for direct digital clay sculpting on CornerTable
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CornerBrushType {
    Draw,
    Clay,
    Inflate,
    Smooth,
    Flatten,
    Pinch,
    Crease,
    Grab,
    SnakeHook,
    Polish,
}

/// Configuration for a dynamic topology sculpting stroke
#[derive(Debug, Clone)]
pub struct CornerSculptBrush {
    pub brush_type: CornerBrushType,
    pub center: Vec3,
    pub radius: f32,
    pub strength: f32,
    pub normal: Vec3,
    pub drag_delta: Vec3,
    pub dyntopo_enabled: bool,
    pub detail_size: f32,
}

impl Default for CornerSculptBrush {
    fn default() -> Self {
        Self {
            brush_type: CornerBrushType::Clay,
            center: Vec3::ZERO,
            radius: 0.5,
            strength: 0.25,
            normal: Vec3::Y,
            drag_delta: Vec3::ZERO,
            dyntopo_enabled: true,
            detail_size: 0.1,
        }
    }
}

impl CornerSculptBrush {
    /// Converts standard `SculptSettings` into a `CornerSculptBrush` for supported
    /// high-poly clay/form brushes. Returns `None` for brushes that require half-edge topology.
    #[must_use]
    pub fn from_sculpt_settings(
        center: Vec3,
        normal: Vec3,
        settings: &SculptSettings,
    ) -> Option<Self> {
        Self::from_sculpt_settings_with_delta(center, normal, Vec3::ZERO, settings)
    }

    /// Converts standard `SculptSettings` + optional drag delta into a `CornerSculptBrush`.
    #[must_use]
    pub fn from_sculpt_settings_with_delta(
        center: Vec3,
        normal: Vec3,
        drag_delta: Vec3,
        settings: &SculptSettings,
    ) -> Option<Self> {
        let brush_type = match settings.brush {
            SculptBrush::Draw | SculptBrush::DrawSharp => CornerBrushType::Draw,
            SculptBrush::Clay | SculptBrush::ClayBuildup | SculptBrush::ClayStrips => {
                CornerBrushType::Clay
            }
            SculptBrush::Inflate | SculptBrush::Blob => CornerBrushType::Inflate,
            SculptBrush::Smooth | SculptBrush::Fairing | SculptBrush::SlideRelax => {
                CornerBrushType::Smooth
            }
            SculptBrush::Flatten | SculptBrush::Scrape => CornerBrushType::Flatten,
            SculptBrush::Pinch => CornerBrushType::Pinch,
            SculptBrush::Crease => CornerBrushType::Crease,
            SculptBrush::Grab | SculptBrush::ElasticMove => CornerBrushType::Grab,
            SculptBrush::SnakeHook => CornerBrushType::SnakeHook,
            SculptBrush::Polish => CornerBrushType::Polish,
            _ => return None,
        };
        let sign = if settings.invert { -1.0 } else { 1.0 };
        Some(Self {
            brush_type,
            center,
            radius: settings.radius,
            strength: settings.strength * sign * 0.12,
            normal: normal.normalize_or_zero(),
            drag_delta,
            dyntopo_enabled: false,
            detail_size: 0.1,
        })
    }
}

impl CornerTable {
    /// Applies a digital clay brush deformation to the CornerTable and returns
    /// `(affected_vertices, min_dirty_idx, max_dirty_idx)`.
    pub fn apply_sculpt_brush_range(&mut self, brush: &CornerSculptBrush) -> (usize, usize, usize) {
        // 1. Dynamic topology refinement pass if enabled
        if brush.dyntopo_enabled && brush.detail_size > 1e-4 {
            let max_edge = brush.detail_size;
            let min_edge = brush.detail_size * 0.4;
            self.refine_brush_region(brush.center, brush.radius, max_edge, min_edge);
        }

        let r = brush.radius.max(1e-4);
        let r_sq = r * r;
        let center = brush.center;
        let strength = brush.strength;
        let normal = brush.normal;
        let drag_delta = brush.drag_delta;
        let brush_type = brush.brush_type;

        // 2. Vertex deformation pass (parallelized via rayon for high-poly meshes)
        let displace = |(idx, (pos, norm)): (usize, (&mut Vec3, &Vec3))| -> Option<usize> {
            let p = *pos;
            let dist_sq = p.distance_squared(center);
            if dist_sq > r_sq {
                return None;
            }
            let dist = dist_sq.sqrt();
            let factor = (1.0 - (dist / r) * (dist / r)).max(0.0);
            let falloff = factor * factor * factor * strength;
            let n_vert = *norm;
            let delta = match brush_type {
                CornerBrushType::Draw => normal * falloff,
                CornerBrushType::Clay => (normal * 0.8 + n_vert * 0.2) * falloff,
                CornerBrushType::Inflate => n_vert * falloff,
                CornerBrushType::Pinch => (center - p) * (falloff * 0.5),
                CornerBrushType::Smooth => (center - p) * (falloff * 0.2),
                CornerBrushType::Flatten | CornerBrushType::Polish => {
                    let plane_d = (p - center).dot(normal);
                    let scale = if matches!(brush_type, CornerBrushType::Polish) {
                        1.4
                    } else {
                        1.0
                    };
                    -normal * (plane_d * falloff * scale)
                }
                CornerBrushType::Crease => {
                    let pinch = (center - p) * (falloff * 0.35);
                    let groove = -normal * (falloff * 0.85);
                    pinch + groove
                }
                CornerBrushType::Grab | CornerBrushType::SnakeHook => {
                    drag_delta * (factor * factor)
                }
            };
            *pos += delta;
            Some(idx)
        };

        if self.normals.len() < self.positions.len() {
            self.normals.resize(self.positions.len(), normal);
        }

        let (affected_vertices, min_idx, max_idx): (usize, usize, usize) =
            if self.positions.len() > 2_000 {
                use rayon::prelude::*;
                self.positions
                    .par_iter_mut()
                    .zip(self.normals.par_iter())
                    .enumerate()
                    .filter_map(displace)
                    .fold(
                        || (0usize, usize::MAX, 0usize),
                        |(cnt, mn, mx), i| (cnt + 1, mn.min(i), mx.max(i)),
                    )
                    .reduce(
                        || (0usize, usize::MAX, 0usize),
                        |(c1, mn1, mx1), (c2, mn2, mx2)| (c1 + c2, mn1.min(mn2), mx1.max(mx2)),
                    )
            } else {
                self.positions
                    .iter_mut()
                    .zip(self.normals.iter())
                    .enumerate()
                    .filter_map(displace)
                    .fold((0usize, usize::MAX, 0usize), |(cnt, mn, mx), i| {
                        (cnt + 1, mn.min(i), mx.max(i))
                    })
            };

        // 3. Update surface normals locally around the brush radius
        if affected_vertices > 0 {
            self.recalculate_normals_region(center, r * 1.5);
        }

        (affected_vertices, min_idx, max_idx)
    }

    /// Applies a digital clay brush deformation to the CornerTable
    pub fn apply_sculpt_brush(&mut self, brush: &CornerSculptBrush) -> usize {
        self.apply_sculpt_brush_range(brush).0
    }

    /// Recomputes vertex normals only for vertices within `radius` of `center` (zero O(V) alloc).
    pub fn recalculate_normals_region(&mut self, center: Vec3, radius: f32) {
        if self.positions.len() < 4_000 {
            self.recalculate_normals();
            return;
        }
        let r2 = radius * radius;
        let mut accum: std::collections::HashMap<usize, Vec3> =
            std::collections::HashMap::with_capacity(512);

        for t in 0..self.triangle_count() {
            if !self.active_triangles[t] {
                continue;
            }
            let i0 = self.v[t * 3] as usize;
            let i1 = self.v[t * 3 + 1] as usize;
            let i2 = self.v[t * 3 + 2] as usize;
            let p0 = self.positions[i0];
            let p1 = self.positions[i1];
            let p2 = self.positions[i2];
            if p0.distance_squared(center) > r2
                && p1.distance_squared(center) > r2
                && p2.distance_squared(center) > r2
            {
                continue;
            }
            let fn_dir = (p1 - p0).cross(p2 - p0);
            *accum.entry(i0).or_insert(Vec3::ZERO) += fn_dir;
            *accum.entry(i1).or_insert(Vec3::ZERO) += fn_dir;
            *accum.entry(i2).or_insert(Vec3::ZERO) += fn_dir;
        }

        for (i, sum_n) in accum {
            let n = sum_n.normalize_or_zero();
            if n.length_squared() > 1e-8 {
                self.normals[i] = n;
            }
        }
    }
}
