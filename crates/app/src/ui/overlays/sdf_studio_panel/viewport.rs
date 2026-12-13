//! Direct Interactive SDF Studio Window (MagicaCSG / Womp Style).

use super::panel::ensure_sdf_target;
use super::state::{SdfStudioItem, SdfStudioOp, SdfStudioShape};

use core_math::{vec3, Vec3};

use crate::commands::ReplaceNodeMeshCommand;
use crate::state::AppState;

pub(super) fn draw_sdf_viewport_overlays(state: &AppState, ctx: &egui::Context) {
    let rect = ctx.available_rect();
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Background,
        egui::Id::new("sdf_blob_overlays"),
    ));
    for item in state.sdf_studio.items.iter().filter(|i| i.enabled) {
        let is_sel = state.sdf_studio.selected_id == Some(item.id);
        let base_col = match item.op {
            SdfStudioOp::SmoothUnion | SdfStudioOp::Union => {
                egui::Color32::from_rgba_unmultiplied(110, 235, 160, 175)
            }
            SdfStudioOp::SmoothSubtract | SdfStudioOp::Subtract => {
                egui::Color32::from_rgba_unmultiplied(245, 95, 95, 195)
            }
            SdfStudioOp::SmoothIntersect | SdfStudioOp::Intersect => {
                egui::Color32::from_rgba_unmultiplied(95, 200, 245, 185)
            }
        };
        let stroke = if is_sel {
            egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(255, 230, 90))
        } else {
            egui::Stroke::new(1.1_f32, base_col)
        };
        let h = match item.shape {
            SdfStudioShape::Box => item.extents,
            SdfStudioShape::Torus => vec3(item.radius + 0.35, 0.35, item.radius + 0.35),
            _ => Vec3::splat(item.radius),
        };
        let c = item.center;
        let corners = [
            c + vec3(-h.x, -h.y, -h.z),
            c + vec3(h.x, -h.y, -h.z),
            c + vec3(h.x, h.y, -h.z),
            c + vec3(-h.x, h.y, -h.z),
            c + vec3(-h.x, -h.y, h.z),
            c + vec3(h.x, -h.y, h.z),
            c + vec3(h.x, h.y, h.z),
            c + vec3(-h.x, h.y, h.z),
        ];
        let proj: Vec<Option<egui::Pos2>> = corners
            .iter()
            .map(|&p| {
                state
                    .camera
                    .world_to_screen(p, rect.width(), rect.height())
                    .map(|sp| egui::pos2(sp.x, sp.y))
            })
            .collect();
        for (a, b) in [
            (0, 1), (1, 2), (2, 3), (3, 0),
            (4, 5), (5, 6), (6, 7), (7, 4),
            (0, 4), (1, 5), (2, 6), (3, 7),
        ] {
            if let (Some(pa), Some(pb)) = (proj[a], proj[b]) {
                painter.line_segment([pa, pb], stroke);
            }
        }
        if let Some(cp) = state.camera.world_to_screen(c, rect.width(), rect.height()) {
            painter.circle_filled(
                egui::pos2(cp.x, cp.y),
                if is_sel { 5.0 } else { 3.5 },
                if is_sel {
                    egui::Color32::from_rgb(255, 230, 90)
                } else {
                    base_col
                },
            );
        }
        if is_sel {
            if let Some(rp) = proj[6] {
                painter.rect_filled(
                    egui::Rect::from_center_size(rp, egui::vec2(8.0, 8.0)),
                    1.5,
                    egui::Color32::from_rgb(80, 235, 255),
                );
            }
        }
    }
}

fn sdf_item_half_extents(item: &SdfStudioItem) -> Vec3 {
    match item.shape {
        SdfStudioShape::Box => item.extents,
        SdfStudioShape::Torus => vec3(item.radius + 0.35, 0.35, item.radius + 0.35),
        _ => Vec3::splat(item.radius),
    }
}

/// Selects and begins dragging or resizing an SDF blob from the 3D viewport.
pub fn handle_sdf_viewport_click(state: &mut AppState, mx: f64, my: f64) -> bool {
    if !state.sdf_studio.is_open || state.sdf_studio.items.is_empty() {
        return false;
    }
    let rect = state.egui_ctx.available_rect();
    let click = egui::pos2(mx as f32, my as f32);

    if let Some(sel_id) = state.sdf_studio.selected_id {
        if let Some(item) = state.sdf_studio.items.iter().find(|i| i.id == sel_id && i.enabled) {
            let corner = item.center + sdf_item_half_extents(item);
            if let Some(sp) = state.camera.world_to_screen(corner, rect.width(), rect.height()) {
                if egui::pos2(sp.x, sp.y).distance(click) < 14.0 {
                    state.sdf_studio.dragging_id = Some(sel_id);
                    state.sdf_studio.resizing = true;
                    state.set_status_message(format!("Resizing SDF Blob #{} (release to remesh)", sel_id));
                    state.window.request_redraw();
                    return true;
                }
            }
        }
    }

    let mut best: Option<(u64, f32)> = None;
    for item in state.sdf_studio.items.iter().filter(|i| i.enabled) {
        if let Some(sp) = state
            .camera
            .world_to_screen(item.center, rect.width(), rect.height())
        {
            let d = egui::pos2(sp.x, sp.y).distance(click);
            if d < 16.0 && best.map(|(_, bd)| d < bd).unwrap_or(true) {
                best = Some((item.id, d));
            }
        }
    }
    if let Some((id, _)) = best {
        state.sdf_studio.selected_id = Some(id);
        state.sdf_studio.dragging_id = Some(id);
        state.sdf_studio.resizing = false;
        state.set_status_message(format!("Dragging SDF Blob #{} (release to remesh)", id));
        state.window.request_redraw();
        return true;
    }
    false
}

/// Moves or resizes the actively dragged SDF blob in the 3D viewport.
pub fn handle_sdf_viewport_drag(state: &mut AppState, dx: f32, dy: f32) -> bool {
    let Some(drag_id) = state.sdf_studio.dragging_id else {
        return false;
    };
    if state.sdf_studio.resizing {
        let factor = (1.0 + (dx - dy) * 0.005).clamp(0.5, 1.5);
        if let Some(item) = state.sdf_studio.items.iter_mut().find(|i| i.id == drag_id) {
            item.radius = (item.radius * factor).max(0.05);
            item.extents = (item.extents * factor).max(Vec3::splat(0.05));
            state.window.request_redraw();
            return true;
        }
    } else {
        let scale = (state.camera.distance * 0.002).max(0.001);
        let delta = state.camera.right() * (dx * scale) + state.camera.up() * (-dy * scale);
        if let Some(item) = state.sdf_studio.items.iter_mut().find(|i| i.id == drag_id) {
            item.center += delta;
            state.window.request_redraw();
            return true;
        }
    }
    state.sdf_studio.dragging_id = None;
    state.sdf_studio.resizing = false;
    false
}

/// Finalizes a 3D viewport SDF blob drag/resize and updates the Dual-Contouring mesh.
pub fn handle_sdf_viewport_release(state: &mut AppState) -> bool {
    let Some(drag_id) = state.sdf_studio.dragging_id.take() else {
        return false;
    };
    state.sdf_studio.resizing = false;
    let mesh = state.sdf_studio.evaluate_mesh();
    let target_id = ensure_sdf_target(state);
    let cmd = Box::new(ReplaceNodeMeshCommand {
        label: "SDF Blob Drag",
        node_id: target_id,
        new_mesh: mesh,
        old_mesh: None,
    });
    if state.history.execute(cmd, &mut state.scene).is_ok() {
        state.sync_gpu_meshes();
    }
    state.set_status_message(format!("Updated SDF Blob #{} (Ctrl+Z to Undo)", drag_id));
    state.window.request_redraw();
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::overlays::sdf_studio_panel::SdfStudioState;

    #[test]
    fn test_sdf_studio_blend_and_cut_evaluates_mesh() {
        let mut st = SdfStudioState::default();
        st.resolution = 14;
        st.add_item(SdfStudioShape::Sphere, SdfStudioOp::SmoothUnion, vec3(0.0, 0.0, 0.0));
        st.add_item(SdfStudioShape::Box, SdfStudioOp::SmoothSubtract, vec3(0.5, 0.0, 0.0));
        let mesh = st.evaluate_mesh();
        assert!(!mesh.faces.is_empty());
    }
}
