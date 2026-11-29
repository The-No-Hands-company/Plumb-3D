use crate::corner_table::table::CornerTable;
use core_math::Vec3;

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
        let mut affected_vertices = 0;

        // 2. Vertex deformation pass
        for i in 0..self.positions.len() {
            let p = self.positions[i];
            let dist_sq = p.distance_squared(brush.center);
            if dist_sq <= r_sq {
                let dist = dist_sq.sqrt();
                // Smooth cubic bell-curve falloff: (1 - (d/R)^2)^3
                let factor = (1.0 - (dist / r) * (dist / r)).max(0.0);
                let falloff = factor * factor * factor * brush.strength;

                let n_vert = if i < self.normals.len() {
                    self.normals[i]
                } else {
                    brush.normal
                };

                let delta = match brush.brush_type {
                    CornerBrushType::Draw => brush.normal * falloff,
                    CornerBrushType::Clay => (brush.normal * 0.8 + n_vert * 0.2) * falloff,
                    CornerBrushType::Inflate => n_vert * falloff,
                    CornerBrushType::Pinch => (brush.center - p) * (falloff * 0.5),
                    CornerBrushType::Smooth => {
                        // Average with surrounding center
                        (brush.center - p) * (falloff * 0.2)
                    }
                    CornerBrushType::Flatten => {
                        let plane_d = (p - brush.center).dot(brush.normal);
                        -brush.normal * (plane_d * falloff)
                    }
                };

                self.positions[i] += delta;
                affected_vertices += 1;
            }
        }

        // 3. Update surface normals
        if affected_vertices > 0 {
            self.recalculate_normals();
        }

        affected_vertices
    }
}
