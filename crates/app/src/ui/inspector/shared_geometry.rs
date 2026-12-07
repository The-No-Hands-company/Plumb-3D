//! Inspector panel for `SceneNode::shared_geometry` (`GeometryPayload`: SDF, SoA, Meshlet, VDB).

use std::sync::Arc;

use crate::state::AppState;
use core_math::Transform;
use geo_kernel::geometry_payload::{GeometryHandle, GeometryPayload};
use geo_kernel::mandelbulb::{generate_mandelbulb_mesh, MandelbulbParams};
use geo_kernel::sdf::{SdfNode, SdfPrimitive};
use graph_engine::{NodeId, SceneNode};

/// Draws the Inspector section for a node's `shared_geometry` payload, if present.
pub fn draw_shared_geometry_panel(ui: &mut egui::Ui, state: &mut AppState, sel_id: NodeId) {
    let Some(handle) = state
        .scene
        .nodes
        .get(sel_id)
        .and_then(|n| n.shared_geometry.clone())
    else {
        return;
    };

    egui::CollapsingHeader::new("Shared / Hybrid Geometry")
        .default_open(true)
        .show(ui, |ui| {
            match handle.payload() {
                GeometryPayload::Sdf(sdf_arc) => {
                    draw_sdf_payload_ui(ui, state, sel_id, sdf_arc);
                }
                GeometryPayload::Soa(soa) => {
                    ui.label(format!(
                        "SoA Mesh | Verts: {} | Tris: {}",
                        soa.vertex_count(),
                        soa.triangle_count()
                    ));
                    if ui.button("Convert to Editable Half-Edge Mesh").clicked() {
                        if let Ok(mesh) = soa.to_half_edge() {
                            if let Some(node) = state.scene.nodes.get_mut(sel_id) {
                                node.data = SceneNode::new_mesh(
                                    node.name.clone(),
                                    node.local_transform,
                                    mesh,
                                )
                                .data;
                                node.shared_geometry = None;
                            }
                            state.sync_gpu_meshes();
                            state.set_status_message("Converted SoaMesh to editable Half-Edge Mesh");
                        }
                    }
                }
                GeometryPayload::Meshlet(dag) => {
                    ui.label(format!(
                        "Meshlet DAG | Clusters: {} | Levels: {}",
                        dag.nodes.len(),
                        dag.levels.len()
                    ));
                    ui.label(format!(
                        "Base Geometry: {} verts, {} tris",
                        dag.base_vertices, dag.base_triangles
                    ));
                }
                GeometryPayload::Vdb(vdb) => {
                    ui.label(format!(
                        "Sparse VDB Grid | Voxel Size: {:.4}m",
                        vdb.voxel_size
                    ));
                }
                GeometryPayload::HalfEdge(he) => {
                    ui.label(format!(
                        "Shared Half-Edge | Verts: {} | Faces: {}",
                        he.vertices.len(),
                        he.faces.len()
                    ));
                }
            }
        });
}

fn draw_sdf_payload_ui(
    ui: &mut egui::Ui,
    state: &mut AppState,
    sel_id: NodeId,
    sdf_arc: &Arc<SdfNode>,
) {
    ui.label(
        egui::RichText::new("Live GPU-Raymarched SDF (Infinite Resolution)")
            .small()
            .strong(),
    );

    let SdfNode::Primitive(prim) = sdf_arc.as_ref() else {
        ui.label("Composite SDF Graph");
        return;
    };

    match *prim {
        SdfPrimitive::Mandelbulb {
            mut power,
            mut iterations,
            mut bailout,
            mut radius,
            mut color,
        } => {
            let mut changed = false;
            changed |= ui
                .add(egui::Slider::new(&mut power, 2.0..=16.0).text("Power"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(&mut iterations, 1..=16).text("Iterations"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(&mut bailout, 1.2..=6.0).text("Bailout"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(&mut radius, 0.2..=8.0).text("Radius"))
                .changed();
            ui.horizontal(|ui| {
                ui.label("Color:");
                changed |= ui.color_edit_button_rgb(&mut color).changed();
            });

            if changed {
                let updated = SdfNode::Primitive(SdfPrimitive::Mandelbulb {
                    power,
                    iterations,
                    bailout,
                    radius,
                    color,
                });
                if let Some(node) = state.scene.nodes.get_mut(sel_id) {
                    node.shared_geometry = Some(GeometryHandle::new(GeometryPayload::Sdf(Arc::new(
                        updated,
                    ))));
                }
            }

            ui.add_space(4.0);
            if ui
                .button("Bake Mandelbulb to Editable Mesh")
                .on_hover_text("Extracts a 3D triangle mesh from this fractal into the scene")
                .clicked()
            {
                let node_transform = state
                    .scene
                    .nodes
                    .get(sel_id)
                    .map(|n| n.local_transform)
                    .unwrap_or(Transform::IDENTITY);
                let params = MandelbulbParams {
                    power,
                    iterations,
                    bailout,
                    scale: radius,
                    resolution: 48,
                };
                let mesh = generate_mandelbulb_mesh(&params);
                let new_id = state.scene.add_node(SceneNode::new_mesh(
                    "Mandelbulb_Baked",
                    node_transform,
                    mesh,
                ));
                state.selected_node = Some(new_id);
                state.sync_gpu_meshes();
                state.set_status_message("Baked GPU Mandelbulb SDF to editable mesh");
            }
        }
        SdfPrimitive::Sphere { mut radius } => {
            if ui
                .add(egui::Slider::new(&mut radius, 0.1..=8.0).text("Radius"))
                .changed()
            {
                if let Some(node) = state.scene.nodes.get_mut(sel_id) {
                    node.shared_geometry = Some(GeometryHandle::new(GeometryPayload::Sdf(Arc::new(
                        SdfNode::Primitive(SdfPrimitive::Sphere { radius }),
                    ))));
                }
            }
        }
        _ => {
            ui.label("Implicit SDF Primitive");
        }
    }
}
