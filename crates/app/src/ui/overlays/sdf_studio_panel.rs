//! Direct Interactive SDF Studio Window (MagicaCSG / Womp Style).

use core_math::{vec3, Aabb, Quat, Transform, Vec3};
use geo_kernel::{
    DualContouringConfig, DualContouringExtractor, SdfBooleanOp, SdfNode, SdfPrimitive,
};
use graph_engine::{NodeId, SceneNode};

use crate::commands::ReplaceNodeMeshCommand;
use crate::state::AppState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SdfStudioShape {
    Sphere,
    Box,
    Cylinder,
    Torus,
    Capsule,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SdfStudioOp {
    SmoothUnion,
    SmoothSubtract,
    SmoothIntersect,
    Union,
    Subtract,
    Intersect,
}

impl SdfStudioOp {
    pub fn label(self) -> &'static str {
        match self {
            Self::SmoothUnion => "Blend (+)",
            Self::SmoothSubtract => "Smooth Cut (-)",
            Self::SmoothIntersect => "Smooth Int (&)",
            Self::Union => "Union (+)",
            Self::Subtract => "Cut (-)",
            Self::Intersect => "Int (&)",
        }
    }

    pub fn to_kernel(self, k: f32) -> SdfBooleanOp {
        match self {
            Self::SmoothUnion => SdfBooleanOp::SmoothUnion {
                smoothing: k.max(0.01),
            },
            Self::SmoothSubtract => SdfBooleanOp::SmoothDifference {
                smoothing: k.max(0.01),
            },
            Self::SmoothIntersect => SdfBooleanOp::SmoothIntersection {
                smoothing: k.max(0.01),
            },
            Self::Union => SdfBooleanOp::Union,
            Self::Subtract => SdfBooleanOp::Difference,
            Self::Intersect => SdfBooleanOp::Intersection,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SdfStudioItem {
    pub id: u64,
    pub name: String,
    pub shape: SdfStudioShape,
    pub op: SdfStudioOp,
    pub smooth_k: f32,
    pub center: Vec3,
    pub radius: f32,
    pub extents: Vec3,
    pub enabled: bool,
}

#[derive(Debug, Clone)]
pub struct SdfStudioState {
    pub is_open: bool,
    pub items: Vec<SdfStudioItem>,
    pub next_id: u64,
    pub resolution: usize,
    pub target_node: Option<NodeId>,
    pub selected_id: Option<u64>,
    pub dragging_id: Option<u64>,
    pub resizing: bool,
}

impl Default for SdfStudioState {
    fn default() -> Self {
        Self {
            is_open: false,
            items: Vec::new(),
            next_id: 1,
            resolution: 26,
            target_node: None,
            selected_id: None,
            dragging_id: None,
            resizing: false,
        }
    }
}

impl SdfStudioState {
    pub fn add_item(&mut self, shape: SdfStudioShape, op: SdfStudioOp, center: Vec3) {
        let id = self.next_id;
        self.next_id += 1;
        let label = match shape {
            SdfStudioShape::Sphere => "BlobSphere",
            SdfStudioShape::Box => "BlobBox",
            SdfStudioShape::Cylinder => "BlobCyl",
            SdfStudioShape::Torus => "BlobTorus",
            SdfStudioShape::Capsule => "BlobCapsule",
        };
        self.items.push(SdfStudioItem {
            id,
            name: format!("{}_{}", label, id),
            shape,
            op,
            smooth_k: 0.35,
            center,
            radius: 0.85,
            extents: vec3(0.85, 0.85, 0.85),
            enabled: true,
        });
    }

    /// Evaluates all enabled SDF items into a watertight Dual-Contouring BMesh.
    pub fn evaluate_mesh(&self) -> geo_kernel::Mesh {
        let mut root: Option<SdfNode> = None;
        let mut min_pt = vec3(f32::INFINITY, f32::INFINITY, f32::INFINITY);
        let mut max_pt = vec3(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);

        for item in self.items.iter().filter(|i| i.enabled) {
            let prim = match item.shape {
                SdfStudioShape::Sphere => SdfPrimitive::Sphere {
                    radius: item.radius.max(0.05),
                },
                SdfStudioShape::Box => SdfPrimitive::BoxExact {
                    half_extents: item.extents.max(Vec3::splat(0.05)),
                },
                SdfStudioShape::Cylinder => SdfPrimitive::Cylinder {
                    radius: item.radius.max(0.05),
                    half_height: item.extents.y.max(0.05),
                },
                SdfStudioShape::Torus => SdfPrimitive::Torus {
                    major_radius: item.radius.max(0.15),
                    minor_radius: (item.extents.x * 0.35).max(0.05),
                },
                SdfStudioShape::Capsule => SdfPrimitive::Capsule {
                    a: vec3(0.0, -item.extents.y * 0.6, 0.0),
                    b: vec3(0.0, item.extents.y * 0.6, 0.0),
                    radius: (item.radius * 0.55).max(0.05),
                },
            };
            let leaf = SdfNode::Transform {
                translation: item.center,
                rotation: Quat::IDENTITY,
                scale: 1.0,
                child: Box::new(SdfNode::primitive(prim)),
            };
            let pad = item.radius.max(item.extents.max_element()) + item.smooth_k + 0.6;
            min_pt = min_pt.min(item.center - Vec3::splat(pad));
            max_pt = max_pt.max(item.center + Vec3::splat(pad));

            root = Some(match root {
                None => leaf,
                Some(acc) => SdfNode::Boolean {
                    op: item.op.to_kernel(item.smooth_k),
                    left: Box::new(acc),
                    right: Box::new(leaf),
                },
            });
        }

        let Some(sdf_root) = root else {
            return geo_kernel::Mesh::new();
        };
        let cfg = DualContouringConfig {
            bounds: Aabb::new(min_pt, max_pt),
            resolution: [self.resolution; 3],
            normal_eps: 0.002,
            sharp_features: true,
        };
        DualContouringExtractor::extract(&sdf_root, &cfg)
    }
}

/// Renders the Direct Interactive SDF Studio window.
pub fn render(state: &mut AppState) {
    if !state.sdf_studio.is_open {
        return;
    }

    let ctx = state.egui_ctx.clone();
    draw_sdf_viewport_overlays(state, &ctx);
    let mut open = state.sdf_studio.is_open;
    let mut needs_eval = false;
    let mut bake_requested = false;
    let mut remove_idx: Option<usize> = None;
    let mut dup_idx: Option<usize> = None;
    let mut next_selected: Option<u64> = None;

    let vp = ctx.available_rect();
    egui::Window::new("Direct SDF Blobs (MagicaCSG / Womp)")
        .open(&mut open)
        .default_pos(super::studio_panel_default_pos(vp, state.show_left_toolbar))
        .default_width(315.0)
        .constrain_to(vp)
        .resizable(true)
        .show(&ctx, |ui| {
            ui.label(
                egui::RichText::new(
                    "Assemble smooth-blended implicit shapes with zero topology headaches.",
                )
                .small()
                .weak(),
            );
            ui.separator();

            ui.horizontal_wrapped(|ui| {
                if ui.button("+ Sphere").clicked() {
                    state
                        .sdf_studio
                        .add_item(SdfStudioShape::Sphere, SdfStudioOp::SmoothUnion, vec3(0.0, 1.0, 0.0));
                    needs_eval = true;
                }
                if ui.button("+ Box").clicked() {
                    state
                        .sdf_studio
                        .add_item(SdfStudioShape::Box, SdfStudioOp::SmoothUnion, vec3(0.7, 1.0, 0.0));
                    needs_eval = true;
                }
                if ui.button("+ Cylinder").clicked() {
                    state.sdf_studio.add_item(
                        SdfStudioShape::Cylinder,
                        SdfStudioOp::SmoothUnion,
                        vec3(0.0, 1.0, 0.0),
                    );
                    needs_eval = true;
                }
                if ui.button("+ Torus").clicked() {
                    state
                        .sdf_studio
                        .add_item(SdfStudioShape::Torus, SdfStudioOp::SmoothUnion, vec3(0.0, 1.0, 0.0));
                    needs_eval = true;
                }
                if ui.button("- Smooth Cut").clicked() {
                    state.sdf_studio.add_item(
                        SdfStudioShape::Sphere,
                        SdfStudioOp::SmoothSubtract,
                        vec3(0.4, 1.1, 0.4),
                    );
                    needs_eval = true;
                }
            });

            ui.horizontal(|ui| {
                ui.label("Mesh Resolution:");
                if ui
                    .add(egui::Slider::new(&mut state.sdf_studio.resolution, 16..=44))
                    .changed()
                {
                    needs_eval = true;
                }
            });

            ui.separator();

            let count = state.sdf_studio.items.len();
            let sel_id = state.sdf_studio.selected_id;
            egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                for (idx, item) in state.sdf_studio.items.iter_mut().enumerate() {
                    let is_sel = sel_id == Some(item.id);
                    egui::CollapsingHeader::new(format!(
                        "{}{}  [{}]",
                        if is_sel { "* " } else { "" },
                        item.name,
                        item.op.label()
                    ))
                        .id_salt(("sdf_item", item.id))
                        .default_open(idx + 1 == count)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                if ui.selectable_label(is_sel, "Sel").clicked() {
                                    next_selected = Some(item.id);
                                }
                                needs_eval |= ui.checkbox(&mut item.enabled, "On").changed();
                                if ui.selectable_label(item.op == SdfStudioOp::SmoothUnion, "Blend").clicked() {
                                    item.op = SdfStudioOp::SmoothUnion;
                                    needs_eval = true;
                                }
                                if ui.selectable_label(item.op == SdfStudioOp::SmoothSubtract, "Cut").clicked() {
                                    item.op = SdfStudioOp::SmoothSubtract;
                                    needs_eval = true;
                                }
                                if ui.selectable_label(item.op == SdfStudioOp::SmoothIntersect, "Int").clicked() {
                                    item.op = SdfStudioOp::SmoothIntersect;
                                    needs_eval = true;
                                }
                                if ui.small_button("Dup").clicked() {
                                    dup_idx = Some(idx);
                                }
                                if ui.small_button("Del").clicked() {
                                    remove_idx = Some(idx);
                                }
                            });
                            ui.horizontal(|ui| {
                                ui.label("Blend k:");
                                needs_eval |= ui
                                    .add(egui::Slider::new(&mut item.smooth_k, 0.01..=1.2))
                                    .changed();
                            });
                            ui.horizontal(|ui| {
                                ui.label("Pos:");
                                needs_eval |= ui.add(egui::DragValue::new(&mut item.center.x).speed(0.05).prefix("X ")).changed();
                                needs_eval |= ui.add(egui::DragValue::new(&mut item.center.y).speed(0.05).prefix("Y ")).changed();
                                needs_eval |= ui.add(egui::DragValue::new(&mut item.center.z).speed(0.05).prefix("Z ")).changed();
                            });
                            ui.horizontal(|ui| {
                                ui.label("Size:");
                                needs_eval |= ui.add(egui::DragValue::new(&mut item.radius).speed(0.03).range(0.05..=10.0).prefix("R ")).changed();
                                needs_eval |= ui.add(egui::DragValue::new(&mut item.extents.x).speed(0.03).range(0.05..=10.0).prefix("W ")).changed();
                                needs_eval |= ui.add(egui::DragValue::new(&mut item.extents.y).speed(0.03).range(0.05..=10.0).prefix("H ")).changed();
                                needs_eval |= ui.add(egui::DragValue::new(&mut item.extents.z).speed(0.03).range(0.05..=10.0).prefix("D ")).changed();
                            });
                        });
                }
            });

            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("Update Mesh").clicked() {
                    needs_eval = true;
                }
                if ui.button("Bake to Static Mesh").clicked() {
                    bake_requested = true;
                }
            });
        });

    state.sdf_studio.is_open = open;

    if let Some(id) = next_selected {
        state.sdf_studio.selected_id = Some(id);
    }

    if let Some(idx) = dup_idx {
        if let Some(src) = state.sdf_studio.items.get(idx).cloned() {
            let new_id = state.sdf_studio.next_id;
            state.sdf_studio.next_id += 1;
            let mut copy = src;
            copy.id = new_id;
            copy.name = format!("{}_Copy", copy.name);
            copy.center.x += 0.35;
            state.sdf_studio.items.push(copy);
            state.sdf_studio.selected_id = Some(new_id);
            needs_eval = true;
        }
    }

    if let Some(idx) = remove_idx {
        if idx < state.sdf_studio.items.len() {
            state.sdf_studio.items.remove(idx);
            needs_eval = true;
        }
    }

    if needs_eval {
        let mesh = state.sdf_studio.evaluate_mesh();
        let target_id = ensure_sdf_target(state);
        let cmd = Box::new(ReplaceNodeMeshCommand {
            label: "SDF Blob Update",
            node_id: target_id,
            new_mesh: mesh,
            old_mesh: None,
        });
        if state.history.execute(cmd, &mut state.scene).is_ok() {
            state.sync_gpu_meshes();
        }
    }

    if bake_requested {
        state.sdf_studio.target_node = None;
        state.sdf_studio.items.clear();
        state.sdf_studio.is_open = false;
        state.set_status_message("Baked SDF Blob solid to editable mesh!");
    }
}

fn ensure_sdf_target(state: &mut AppState) -> NodeId {
    if let Some(id) = state.sdf_studio.target_node {
        if state.scene.nodes.contains_key(id) {
            return id;
        }
    }
    let id = state.scene.add_node(SceneNode::new_mesh(
        "SDF_Blob_Solid",
        Transform::IDENTITY,
        geo_kernel::Mesh::new(),
    ));
    state.selected_node = Some(id);
    state.sdf_studio.target_node = Some(id);
    id
}

fn draw_sdf_viewport_overlays(state: &AppState, ctx: &egui::Context) {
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
