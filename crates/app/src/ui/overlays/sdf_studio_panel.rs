//! Direct Interactive SDF Studio Window (MagicaCSG / Womp Style).

use core_math::{vec3, Aabb, Quat, Transform, Vec3};
use geo_kernel::{
    DualContouringConfig, DualContouringExtractor, SdfBooleanOp, SdfNode, SdfPrimitive,
};
use graph_engine::{NodeData, NodeId, SceneNode};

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
}

impl Default for SdfStudioState {
    fn default() -> Self {
        Self {
            is_open: false,
            items: Vec::new(),
            next_id: 1,
            resolution: 26,
            target_node: None,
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
    let mut open = state.sdf_studio.is_open;
    let mut needs_eval = false;
    let mut bake_requested = false;
    let mut remove_idx: Option<usize> = None;

    egui::Window::new("Direct SDF Blobs (MagicaCSG / Womp)")
        .open(&mut open)
        .default_width(315.0)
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
            egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                for (idx, item) in state.sdf_studio.items.iter_mut().enumerate() {
                    egui::CollapsingHeader::new(format!("{}  [{}]", item.name, item.op.label()))
                        .id_salt(("sdf_item", item.id))
                        .default_open(idx + 1 == count)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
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

    if let Some(idx) = remove_idx {
        if idx < state.sdf_studio.items.len() {
            state.sdf_studio.items.remove(idx);
            needs_eval = true;
        }
    }

    if needs_eval {
        let mesh = state.sdf_studio.evaluate_mesh();
        let target_id = ensure_sdf_target(state);
        if let Some(node) = state.scene.nodes.get_mut(target_id) {
            if let NodeData::Mesh {
                base_mesh,
                cached_render_mesh,
                ..
            } = &mut node.data
            {
                *base_mesh = mesh;
                *cached_render_mesh = None;
            }
        }
        state.scene.mark_dirty(target_id);
        state.sync_gpu_meshes();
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
