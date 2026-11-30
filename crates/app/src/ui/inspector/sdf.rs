//! SDF Implicit Modeling & Dual Contouring Inspector Panel
//!
//! Provides interactive controls for:
//! - Selecting and spawning mathematical SDF primitives (Sphere, Box, Cylinder, Torus, Capsule).
//! - Failure-proof exact and smooth C1 CSG booleans (smooth union, subtraction, intersection).
//! - Real-time sharp-feature-preserving Adaptive Dual Contouring extraction via QEF solver.

use core_math::{vec3, Aabb, Transform};
use geo_kernel::{DualContouringConfig, SdfBooleanOp, SdfPrimitive};
use graph_engine::{Command, NodeData, NodeId};

use crate::commands::modeling::sdf::{ApplySdfBooleanCommand, SpawnSdfPrimitiveCommand};
use crate::state::AppState;
use crate::ui::actions::UiActions;

/// Persistent UI state for the SDF Implicit Modeling Inspector panel
#[derive(Debug, Clone)]
pub struct SdfInspectorState {
    pub selected_primitive: SdfPrimitiveType,
    pub sphere_radius: f32,
    pub box_extents: [f32; 3],
    pub cylinder_radius: f32,
    pub cylinder_height: f32,
    pub torus_major: f32,
    pub torus_minor: f32,
    pub capsule_radius: f32,
    pub capsule_length: f32,

    pub boolean_op: SdfBooleanType,
    pub smoothing: f32,
    pub resolution: usize,
    pub sharp_features: bool,
    pub status_message: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SdfPrimitiveType {
    Sphere,
    Box,
    Cylinder,
    Torus,
    Capsule,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SdfBooleanType {
    Union,
    Difference,
    Intersection,
    SmoothUnion,
    SmoothDifference,
    SmoothIntersection,
}

impl Default for SdfInspectorState {
    fn default() -> Self {
        Self {
            selected_primitive: SdfPrimitiveType::Sphere,
            sphere_radius: 1.0,
            box_extents: [1.0, 1.0, 1.0],
            cylinder_radius: 0.8,
            cylinder_height: 1.5,
            torus_major: 1.5,
            torus_minor: 0.4,
            capsule_radius: 0.5,
            capsule_length: 1.5,

            boolean_op: SdfBooleanType::SmoothUnion,
            smoothing: 0.25,
            resolution: 24,
            sharp_features: true,
            status_message: None,
        }
    }
}

impl SdfInspectorState {
    pub fn build_primitive(&self) -> SdfPrimitive {
        match self.selected_primitive {
            SdfPrimitiveType::Sphere => SdfPrimitive::Sphere {
                radius: self.sphere_radius,
            },
            SdfPrimitiveType::Box => SdfPrimitive::BoxExact {
                half_extents: vec3(
                    self.box_extents[0],
                    self.box_extents[1],
                    self.box_extents[2],
                ) * 0.5,
            },
            SdfPrimitiveType::Cylinder => SdfPrimitive::Cylinder {
                radius: self.cylinder_radius,
                half_height: self.cylinder_height * 0.5,
            },
            SdfPrimitiveType::Torus => SdfPrimitive::Torus {
                major_radius: self.torus_major,
                minor_radius: self.torus_minor,
            },
            SdfPrimitiveType::Capsule => SdfPrimitive::Capsule {
                a: vec3(0.0, -self.capsule_length * 0.5, 0.0),
                b: vec3(0.0, self.capsule_length * 0.5, 0.0),
                radius: self.capsule_radius,
            },
        }
    }

    pub fn build_boolean_op(&self) -> SdfBooleanOp {
        match self.boolean_op {
            SdfBooleanType::Union => SdfBooleanOp::Union,
            SdfBooleanType::Difference => SdfBooleanOp::Difference,
            SdfBooleanType::Intersection => SdfBooleanOp::Intersection,
            SdfBooleanType::SmoothUnion => SdfBooleanOp::SmoothUnion {
                smoothing: self.smoothing,
            },
            SdfBooleanType::SmoothDifference => SdfBooleanOp::SmoothDifference {
                smoothing: self.smoothing,
            },
            SdfBooleanType::SmoothIntersection => SdfBooleanOp::SmoothIntersection {
                smoothing: self.smoothing,
            },
        }
    }

    pub fn build_config(&self) -> DualContouringConfig {
        let res = self.resolution.clamp(8, 64);
        DualContouringConfig {
            bounds: Aabb::new(vec3(-2.5, -2.5, -2.5), vec3(2.5, 2.5, 2.5)),
            resolution: [res, res, res],
            normal_eps: 0.001,
            sharp_features: self.sharp_features,
        }
    }
}

/// Renders the SDF Implicit Modeling Inspector panel
pub fn draw_sdf_panel(
    ui: &mut egui::Ui,
    state: &mut AppState,
    _actions: &mut UiActions,
    sel_id: Option<NodeId>,
) {
    ui.heading("Implicit Distance Fields & Dual Contouring");
    ui.label(
        egui::RichText::new(
            "Failure-proof continuous mathematical solids and smooth CSG blending.",
        )
        .small()
        .weak(),
    );
    ui.separator();

    let state_id = ui.make_persistent_id("sdf_implicit_ui_state");
    let mut sdf_state = ui
        .data_mut(|d| d.get_temp::<SdfInspectorState>(state_id))
        .unwrap_or_default();

    // 1. Primitive Selection & Parameters
    ui.collapsing("1. Mathematical Primitive", |ui| {
        egui::ComboBox::from_label("Type")
            .selected_text(format!("{:?}", sdf_state.selected_primitive))
            .show_ui(ui, |ui| {
                ui.selectable_value(
                    &mut sdf_state.selected_primitive,
                    SdfPrimitiveType::Sphere,
                    "Sphere",
                );
                ui.selectable_value(
                    &mut sdf_state.selected_primitive,
                    SdfPrimitiveType::Box,
                    "Box",
                );
                ui.selectable_value(
                    &mut sdf_state.selected_primitive,
                    SdfPrimitiveType::Cylinder,
                    "Cylinder",
                );
                ui.selectable_value(
                    &mut sdf_state.selected_primitive,
                    SdfPrimitiveType::Torus,
                    "Torus",
                );
                ui.selectable_value(
                    &mut sdf_state.selected_primitive,
                    SdfPrimitiveType::Capsule,
                    "Capsule",
                );
            });

        match sdf_state.selected_primitive {
            SdfPrimitiveType::Sphere => {
                ui.add(
                    egui::Slider::new(&mut sdf_state.sphere_radius, 0.1..=5.0).text("Radius (m)"),
                );
            }
            SdfPrimitiveType::Box => {
                ui.horizontal(|ui| {
                    ui.label("Dimensions:");
                    ui.add(
                        egui::DragValue::new(&mut sdf_state.box_extents[0])
                            .speed(0.05)
                            .prefix("X: "),
                    );
                    ui.add(
                        egui::DragValue::new(&mut sdf_state.box_extents[1])
                            .speed(0.05)
                            .prefix("Y: "),
                    );
                    ui.add(
                        egui::DragValue::new(&mut sdf_state.box_extents[2])
                            .speed(0.05)
                            .prefix("Z: "),
                    );
                });
            }
            SdfPrimitiveType::Cylinder => {
                ui.add(
                    egui::Slider::new(&mut sdf_state.cylinder_radius, 0.1..=4.0).text("Radius (m)"),
                );
                ui.add(
                    egui::Slider::new(&mut sdf_state.cylinder_height, 0.2..=8.0).text("Height (m)"),
                );
            }
            SdfPrimitiveType::Torus => {
                ui.add(
                    egui::Slider::new(&mut sdf_state.torus_major, 0.5..=5.0)
                        .text("Major Radius (m)"),
                );
                ui.add(
                    egui::Slider::new(&mut sdf_state.torus_minor, 0.05..=1.5)
                        .text("Tube Radius (m)"),
                );
            }
            SdfPrimitiveType::Capsule => {
                ui.add(
                    egui::Slider::new(&mut sdf_state.capsule_radius, 0.1..=3.0).text("Radius (m)"),
                );
                ui.add(
                    egui::Slider::new(&mut sdf_state.capsule_length, 0.5..=6.0).text("Length (m)"),
                );
            }
        }

        if ui.button("➕ Spawn SDF Primitive").clicked() {
            let prim = sdf_state.build_primitive();
            let config = sdf_state.build_config();
            let mut cmd = SpawnSdfPrimitiveCommand::new(prim, config);
            if cmd.execute(&mut state.scene).is_ok() {
                sdf_state.status_message = Some(format!(
                    "Spawned {:?} via Dual Contouring",
                    sdf_state.selected_primitive
                ));
            }
        }
    });

    ui.separator();

    // 2. CSG Boolean Operator
    ui.collapsing("2. CSG Boolean Operations", |ui| {
        egui::ComboBox::from_label("Operation")
            .selected_text(format!("{:?}", sdf_state.boolean_op))
            .show_ui(ui, |ui| {
                ui.selectable_value(
                    &mut sdf_state.boolean_op,
                    SdfBooleanType::SmoothUnion,
                    "Smooth Union (Fillet)",
                );
                ui.selectable_value(
                    &mut sdf_state.boolean_op,
                    SdfBooleanType::Union,
                    "Exact Union",
                );
                ui.selectable_value(
                    &mut sdf_state.boolean_op,
                    SdfBooleanType::SmoothDifference,
                    "Smooth Difference",
                );
                ui.selectable_value(
                    &mut sdf_state.boolean_op,
                    SdfBooleanType::Difference,
                    "Exact Difference",
                );
                ui.selectable_value(
                    &mut sdf_state.boolean_op,
                    SdfBooleanType::SmoothIntersection,
                    "Smooth Intersection",
                );
                ui.selectable_value(
                    &mut sdf_state.boolean_op,
                    SdfBooleanType::Intersection,
                    "Exact Intersection",
                );
            });

        if matches!(
            sdf_state.boolean_op,
            SdfBooleanType::SmoothUnion
                | SdfBooleanType::SmoothDifference
                | SdfBooleanType::SmoothIntersection
        ) {
            ui.add(
                egui::Slider::new(&mut sdf_state.smoothing, 0.01..=1.0)
                    .text("Smoothing Radius (k)"),
            );
        }

        let target_node_id = sel_id.or_else(|| {
            state.scene.nodes.iter().find_map(|(id, n)| {
                if matches!(n.data, NodeData::Mesh { .. }) {
                    Some(id)
                } else {
                    None
                }
            })
        });

        if let Some(target) = target_node_id {
            if ui.button("⚡ Apply SDF Boolean to Target").clicked() {
                let prim = sdf_state.build_primitive();
                let op = sdf_state.build_boolean_op();
                let config = sdf_state.build_config();
                let mut cmd =
                    ApplySdfBooleanCommand::new(target, prim, Transform::IDENTITY, op, config);
                if cmd.execute(&mut state.scene).is_ok() {
                    sdf_state.status_message =
                        Some("Applied SDF CSG Boolean successfully".to_string());
                }
            }
        } else {
            ui.label("Select a mesh node to apply CSG booleans.");
        }
    });

    ui.separator();

    // 3. Dual Contouring Settings
    ui.collapsing("3. Dual Contouring Settings", |ui| {
        ui.add(egui::Slider::new(&mut sdf_state.resolution, 8..=64).text("Grid Resolution"));
        ui.checkbox(
            &mut sdf_state.sharp_features,
            "Sharp Feature QEF Solver (Ju et al.)",
        );
    });

    if let Some(msg) = &sdf_state.status_message {
        ui.separator();
        ui.colored_label(egui::Color32::from_rgb(100, 220, 120), msg);
    }

    ui.data_mut(|d| d.insert_temp(state_id, sdf_state));
}
