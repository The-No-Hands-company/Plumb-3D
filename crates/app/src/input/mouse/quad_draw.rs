//! Interactive Surface-Snapped PolyBuild / Quad Draw retopology tool.

use crate::commands::SculptStrokeCommand;
use crate::state::AppState;
use core_math::Vec3;
use graph_engine::NodeData;

impl AppState {
    /// Places a surface-snapped retopology point at `(mx, my)` and creates a quad
    /// on the active mesh every 4 points with full undo support.
    pub fn handle_quad_draw_click(&mut self, mx: f64, my: f64) {
        let Some(sel_id) = self.selected_node else {
            self.set_status_message("Quad Draw: select a target mesh first");
            return;
        };

        let ray = self.get_screen_ray(mx, my);
        let mut best_hit: Option<geo_kernel::RaycastHit> = None;

        // Prefer snapping to background reference meshes first, then any mesh.
        for (node_id, node) in &self.scene.nodes {
            if !node.visible || node_id == sel_id {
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

        if best_hit.is_none() {
            if let Some(node) = self.scene.nodes.get(sel_id) {
                if let NodeData::Mesh { base_mesh, .. } = &node.data {
                    best_hit = base_mesh.raycast(&ray, &node.world_matrix);
                }
            }
        }

        let world_pt = if let Some(hit) = best_hit {
            hit.point + hit.normal * 0.002
        } else if ray.direction.y.abs() > 1e-4 {
            let t = -ray.origin.y / ray.direction.y;
            if t > 0.0 {
                ray.origin + ray.direction * t
            } else {
                ray.origin + ray.direction * 5.0
            }
        } else {
            ray.origin + ray.direction * 5.0
        };

        self.quad_draw_points.push(world_pt);
        if self.quad_draw_points.len() < 4 {
            self.set_status_message(format!(
                "Quad Draw: {}/4 vertices placed (click surface to place next corner)",
                self.quad_draw_points.len()
            ));
            self.window.request_redraw();
            return;
        }

        let pts: Vec<Vec3> = std::mem::take(&mut self.quad_draw_points);
        let Some((old_mesh, inv_world)) = self.scene.nodes.get(sel_id).and_then(|n| {
            if let NodeData::Mesh { base_mesh, .. } = &n.data {
                Some((base_mesh.clone(), n.world_matrix.inverse()))
            } else {
                None
            }
        }) else {
            return;
        };

        let mut new_mesh = old_mesh.clone();
        let vks: Vec<_> = pts
            .iter()
            .map(|p| {
                let local_p = inv_world.transform_point3(*p);
                // Reuse existing nearby vertex if within weld tolerance
                let weld_sq = 0.02 * 0.02;
                if let Some((existing, _)) = new_mesh
                    .vertices
                    .iter()
                    .find(|(_, v)| (v.position - local_p).length_squared() <= weld_sq)
                {
                    existing
                } else {
                    new_mesh.add_vertex(local_p)
                }
            })
            .collect();

        if new_mesh.add_face(&vks).is_ok() {
            new_mesh.update_normals();
            let cmd = Box::new(SculptStrokeCommand {
                node_id: sel_id,
                brush_name: "Quad Draw".to_string(),
                old_mesh,
                new_mesh,
            });
            if self.history.execute(cmd, &mut self.scene).is_ok() {
                self.scene.mark_dirty(sel_id);
                self.sync_gpu_meshes();
                self.set_status_message("Quad Draw: created surface-snapped quad (Ctrl+Z to Undo)");
            } else {
                self.set_status_message("Quad Draw: failed to commit quad");
            }
        } else {
            self.set_status_message("Quad Draw: skipped degenerate quad");
        }
        self.window.request_redraw();
    }
}
