use crate::corner_table::table::CornerTable;
use crate::sculpt::{SculptBrush, SculptSettings};
use core_math::Vec3;

/// Face-count threshold above which sculpt meshes automatically promote to the
/// compact contiguous `CornerTable` backend for multi-million-poly scaling.
pub const CORNER_TABLE_AUTO_TIER_FACES: usize = 150_000;

/// Brush types for direct digital clay sculpting on CornerTable
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CornerBrushType {
    Draw,
    Clay,
    Inflate,
    Smooth,
    Flatten,
    Pinch,
}

/// Configuration for a dynamic topology sculpting stroke
#[derive(Debug, Clone)]
pub struct CornerSculptBrush {
    pub brush_type: CornerBrushType,
    pub center: Vec3,
    pub radius: f32,
    pub strength: f32,
    pub normal: Vec3,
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
            _ => return None,
        };
        let sign = if settings.invert { -1.0 } else { 1.0 };
        Some(Self {
            brush_type,
            center,
            radius: settings.radius,
            strength: settings.strength * sign * 0.12,
            normal: normal.normalize_or_zero(),
            dyntopo_enabled: false,
            detail_size: 0.1,
        })
    }
}

impl CornerTable {
    /// Applies a digital clay brush deformation to the CornerTable
    pub fn apply_sculpt_brush(&mut self, brush: &CornerSculptBrush) -> usize {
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
        let brush_type = brush.brush_type;

        // 2. Vertex deformation pass (parallelized via rayon for high-poly meshes)
        let displace = |(pos, norm): (&mut Vec3, &Vec3)| -> usize {
            let p = *pos;
            let dist_sq = p.distance_squared(center);
            if dist_sq > r_sq {
                return 0;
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
                CornerBrushType::Flatten => {
                    let plane_d = (p - center).dot(normal);
                    -normal * (plane_d * falloff)
                }
            };
            *pos += delta;
            1
        };

        if self.normals.len() < self.positions.len() {
            self.normals.resize(self.positions.len(), normal);
        }

        let affected_vertices: usize = if self.positions.len() > 2_000 {
            use rayon::prelude::*;
            self.positions
                .par_iter_mut()
                .zip(self.normals.par_iter())
                .map(displace)
                .sum()
        } else {
            self.positions
                .iter_mut()
                .zip(self.normals.iter())
                .map(displace)
                .sum()
        };

        // 3. Update surface normals locally around the brush radius
        if affected_vertices > 0 {
            self.recalculate_normals_region(center, r * 1.5);
        }

        affected_vertices
    }

    /// Recomputes vertex normals only for vertices within `radius` of `center`.
    pub fn recalculate_normals_region(&mut self, center: Vec3, radius: f32) {
        if self.positions.len() < 4_000 {
            self.recalculate_normals();
            return;
        }
        let r2 = radius * radius;
        let n_verts = self.positions.len();
        let mut accum = vec![Vec3::ZERO; n_verts];
        let mut touched = vec![false; n_verts];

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
            accum[i0] += fn_dir;
            accum[i1] += fn_dir;
            accum[i2] += fn_dir;
            touched[i0] = true;
            touched[i1] = true;
            touched[i2] = true;
        }

        for (i, is_touched) in touched.into_iter().enumerate() {
            if is_touched {
                let n = accum[i].normalize_or_zero();
                if n.length_squared() > 1e-8 {
                    self.normals[i] = n;
                }
            }
        }
    }
}
