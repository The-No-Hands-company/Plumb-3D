//! Interactive 3D Grease Pencil / Viewport Annotation stroke input handler.

use crate::state::AppState;
use crate::types::GreaseAnnotationStroke;
use core_math::Vec3;
use graph_engine::NodeData;

impl AppState {
    fn sample_grease_point(&self, mx: f64, my: f64) -> Vec3 {
        let ray = self.get_screen_ray(mx, my);
        let mut best_hit: Option<geo_kernel::RaycastHit> = None;
        for node in self.scene.nodes.values() {
            if !node.visible {
                continue;
            }
            if let NodeData::Mesh { base_mesh, .. } = &node.data {
                if let Some(hit) = base_mesh.raycast(&ray, &node.world_matrix) {
                    if best_hit
                        .as_ref()
                        .is_none_or(|b| hit.distance < b.distance)
                    {
                        best_hit = Some(hit);
                    }
                }
            }
        }
        if let Some(hit) = best_hit {
            hit.point + hit.normal * 0.004
        } else {
            // Project onto plane passing through camera target facing the camera
            let plane_n = (self.camera.target - self.camera.eye_position()).normalize_or_zero();
            let denom = ray.direction.dot(plane_n);
            if denom.abs() > 1e-4 {
                let t = (self.camera.target - ray.origin).dot(plane_n) / denom;
                if t > 0.0 {
                    return ray.origin + ray.direction * t;
                }
            }
            ray.origin + ray.direction * self.camera.distance.max(1.0)
        }
    }

    /// Starts a new 3D Grease Pencil annotation stroke.
    pub fn handle_grease_press(&mut self, mx: f64, my: f64) {
        let pt = self.sample_grease_point(mx, my);
        self.grease_drawing = true;
        self.grease_strokes.push(GreaseAnnotationStroke {
            points: vec![pt],
            color: self.grease_color,
            width: self.grease_width,
        });
        self.window.request_redraw();
    }

    /// Appends a point to the active Grease Pencil stroke if moved beyond spacing threshold.
    pub fn handle_grease_drag(&mut self, mx: f64, my: f64) {
        if !self.grease_drawing {
            return;
        }
        let pt = self.sample_grease_point(mx, my);
        if let Some(stroke) = self.grease_strokes.last_mut() {
            if stroke
                .points
                .last()
                .is_none_or(|prev| (*prev - pt).length_squared() > 0.0004)
            {
                stroke.points.push(pt);
                self.window.request_redraw();
            }
        }
    }

    /// Finishes the active Grease Pencil stroke.
    pub fn handle_grease_release(&mut self) {
        self.grease_drawing = false;
    }
}
