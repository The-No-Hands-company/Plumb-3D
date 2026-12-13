//! Multi-Body CAD Assemblies & Kinematic Mates Inspector Panel.
//! Provides joint mate definition, degrees-of-freedom tracking, kinematic joint actuation,
//! 3D interference/clash detection, and exploded view scrubbing.

use crate::commands::ScrubExplodedViewCommand;
use crate::state::AppState;
use core_math::Vec3;
use geo_kernel::{
    check_mesh_clash, CollisionMesh, ExplodedStep, ExplodedView,
};
use graph_engine::{Command, NodeData, NodeId};

/// Persistent UI state for the assembly panel
#[allow(dead_code)]
use super::state::AssemblyUiState;

pub(super) fn draw_clash_and_explode_sections(
    ui: &mut egui::Ui,
    state: &mut AppState,
    mesh_nodes: &[(NodeId, String)],
    assem_state: &mut AssemblyUiState,
) {
    // 3. Real-Time 3D Interference & Clash Detection
    ui.group(|ui| {
        ui.label(egui::RichText::new("3. Real-Time Interference & Clash Detection").strong());

        let mut tolerance = 0.01f32;
        ui.horizontal(|ui| {
            ui.label("Clash Tolerance:");
            ui.add(
                egui::DragValue::new(&mut tolerance)
                    .speed(0.005)
                    .range(0.001..=5.0)
                    .suffix(" mm"),
            );
        });

        if ui.button("Check Assembly Interference").clicked() {
            // Run clash check between all mesh body pairs
            let mut all_clashes = Vec::new();
            for i in 0..mesh_nodes.len() {
                for j in (i + 1)..mesh_nodes.len() {
                    let n_a = &state.scene.nodes[mesh_nodes[i].0];
                    let n_b = &state.scene.nodes[mesh_nodes[j].0];

                    if let (
                        NodeData::Mesh {
                            base_mesh: m_a,
                            shading_mode: sm_a,
                            ..
                        },
                        NodeData::Mesh {
                            base_mesh: m_b,
                            shading_mode: sm_b,
                            ..
                        },
                    ) = (&n_a.data, &n_b.data)
                    {
                        let rm_a = m_a.to_render_mesh(*sm_a);
                        let rm_b = m_b.to_render_mesh(*sm_b);

                        let v_a: Vec<Vec3> = rm_a
                            .vertices
                            .iter()
                            .map(|v| Vec3::from(v.position))
                            .collect();
                        let mut idx_a = Vec::new();
                        for chunk in rm_a.indices.as_chunks::<3>().0 {
                            idx_a.push([chunk[0], chunk[1], chunk[2]]);
                        }
                        let col_a = CollisionMesh::from_raw(v_a, idx_a);

                        let v_b: Vec<Vec3> = rm_b
                            .vertices
                            .iter()
                            .map(|v| Vec3::from(v.position))
                            .collect();
                        let mut idx_b = Vec::new();
                        for chunk in rm_b.indices.as_chunks::<3>().0 {
                            idx_b.push([chunk[0], chunk[1], chunk[2]]);
                        }
                        let col_b = CollisionMesh::from_raw(v_b, idx_b);

                        let clash = check_mesh_clash(
                            i,
                            &col_a,
                            &n_a.world_matrix,
                            j,
                            &col_b,
                            &n_b.world_matrix,
                            tolerance,
                        );
                        if clash.is_interfering() {
                            all_clashes.push(clash);
                        }
                    }
                }
            }

            if all_clashes.is_empty() {
                ui.label(
                    egui::RichText::new("✓ No Clashes Detected: All bodies are clearance-free.")
                        .color(egui::Color32::from_rgb(80, 220, 100)),
                );
            } else {
                ui.label(
                    egui::RichText::new(format!(
                        "⚠️ {} Collision Clash(es) Detected!",
                        all_clashes.len()
                    ))
                    .color(egui::Color32::from_rgb(255, 80, 80))
                    .strong(),
                );
            }
        }
    });

    ui.add_space(6.0);

    // 4. Exploded View Engine & Dynamic Trail Lines
    ui.group(|ui| {
        ui.label(egui::RichText::new("4. Exploded View & Disassembly Slider").strong());

        ui.horizontal(|ui| {
            ui.label("Explosion:");
            let resp = ui.add(
                egui::Slider::new(&mut assem_state.explosion_factor, 0.0..=1.0)
                    .custom_formatter(|n, _| format!("{:.0}%", n * 100.0)),
            );
            if resp.changed() && mesh_nodes.len() >= 2 {
                let mut exp = ExplodedView::new("ExplodedAssembly");
                exp.add_step(ExplodedStep::new(
                    0,
                    "ExplodeDisplace",
                    vec![1],
                    Vec3::Y,
                    assem_state.explosion_distance,
                ));
                let mapping = vec![(0, mesh_nodes[0].0), (1, mesh_nodes[1].0)];
                let mut cmd =
                    ScrubExplodedViewCommand::new(exp, assem_state.explosion_factor, mapping);
                if cmd.execute(&mut state.scene).is_ok() {
                    state.exploded_trails = cmd.trail_lines;
                }
            }
        });

        ui.horizontal(|ui| {
            ui.label("Displace Dist:");
            ui.add(
                egui::DragValue::new(&mut assem_state.explosion_distance)
                    .speed(1.0)
                    .range(5.0..=500.0)
                    .suffix(" mm"),
            );
        });

        ui.checkbox(
            &mut state.show_exploded_trails,
            "Display Viewport 3D Trail Lines",
        );

        if mesh_nodes.len() >= 2 {
            ui.horizontal(|ui| {
                if ui.button("Apply Exploded Offset").clicked() {
                    let mut exp = ExplodedView::new("ExplodedAssembly");
                    exp.add_step(ExplodedStep::new(
                        0,
                        "ExplodeDisplace",
                        vec![1],
                        Vec3::Y,
                        assem_state.explosion_distance,
                    ));
                    let mapping = vec![(0, mesh_nodes[0].0), (1, mesh_nodes[1].0)];
                    let mut cmd =
                        ScrubExplodedViewCommand::new(exp, assem_state.explosion_factor, mapping);
                    if cmd.execute(&mut state.scene).is_ok() {
                        state.exploded_trails = cmd.trail_lines;
                    }
                }
                if ui.button("Reset Assembly").clicked() {
                    assem_state.explosion_factor = 0.0;
                    let mut exp = ExplodedView::new("ExplodedAssembly");
                    exp.add_step(ExplodedStep::new(
                        0,
                        "ExplodeDisplace",
                        vec![1],
                        Vec3::Y,
                        assem_state.explosion_distance,
                    ));
                    let mapping = vec![(0, mesh_nodes[0].0), (1, mesh_nodes[1].0)];
                    let mut cmd = ScrubExplodedViewCommand::new(exp, 0.0, mapping);
                    let _ = cmd.execute(&mut state.scene);
                    state.exploded_trails.clear();
                }
            });
        }
        ui.separator();
        egui::CollapsingHeader::new("Bill of Materials (BOM)")
            .default_open(false)
            .show(ui, |ui| {
                let mut bom_rows: std::collections::BTreeMap<String, (usize, Vec3, f32)> =
                    std::collections::BTreeMap::new();
                for (id, _) in mesh_nodes {
                    if let Some(node) = state.scene.nodes.get(*id) {
                        if let NodeData::Mesh { base_mesh, .. } = &node.data {
                            let (mn, mx) = base_mesh.bounding_box();
                            let dims = mx - mn;
                            let mut vol = 0.0_f32;
                            for fk in base_mesh.faces.keys() {
                                let fv = base_mesh.face_vertices(fk);
                                if fv.len() >= 3 {
                                    let p0 = base_mesh.vertices[fv[0]].position;
                                    for w in fv[1..].windows(2) {
                                        let p1 = base_mesh.vertices[w[0]].position;
                                        let p2 = base_mesh.vertices[w[1]].position;
                                        vol += p0.dot(p1.cross(p2)) / 6.0;
                                    }
                                }
                            }
                            let key = node.name.trim_end_matches("_Copy").to_string();
                            let entry = bom_rows.entry(key).or_insert((0, dims, 0.0));
                            entry.0 += 1;
                            entry.2 += vol.abs();
                        }
                    }
                }
                egui::Grid::new("assembly_bom_grid")
                    .striped(true)
                    .show(ui, |ui| {
                        ui.strong("Part");
                        ui.strong("Qty");
                        ui.strong("Bounds (W×H×D)");
                        ui.strong("Total Vol");
                        ui.end_row();
                        for (name, (qty, dims, vol)) in &bom_rows {
                            ui.label(name);
                            ui.label(format!("{}", qty));
                            ui.label(format!("{:.2}×{:.2}×{:.2}", dims.x, dims.y, dims.z));
                            ui.label(format!("{:.3}", vol));
                            ui.end_row();
                        }
                    });
                if ui.button("Export BOM (.csv)...").clicked() {
                    let mut csv = String::from("Part,Qty,Width,Height,Depth,TotalVolume\n");
                    for (name, (qty, dims, vol)) in &bom_rows {
                        csv.push_str(&format!(
                            "\"{}\",{},{:.4},{:.4},{:.4},{:.5}\n",
                            name, qty, dims.x, dims.y, dims.z, vol
                        ));
                    }
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("CSV (*.csv)", &["csv"])
                        .set_file_name("assembly_bom.csv")
                        .save_file()
                    {
                        let _ = std::fs::write(&path, csv);
                        state.set_status_message(format!("Exported BOM CSV to {}", path.display()));
                    }
                }
            });
    });
}
