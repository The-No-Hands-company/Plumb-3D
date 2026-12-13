use crate::state::AppState;
use core_math::{vec3, Transform};
use egui::Ui;
use geo_kernel::{
    modifiers::deform::cloth::ClothModifier, CableGenerator,
    XpbdClothSimulator,
};
use graph_engine::{NodeData, NodeId, SceneNode};


/// Selected physics simulation subsystem tab in the Inspector

pub(super) fn draw_xpbd_cloth_tab(ui: &mut Ui, state: &mut AppState, sel_id: NodeId) {
    ui.heading("XPBD Cloth & Soft-Body Dynamics");
    ui.label(
        egui::RichText::new(
            "Extended Position Based Dynamics (XPBD) with distance and bending compliance.",
        )
        .small()
        .weak(),
    );
    ui.separator();

    ui.horizontal(|ui| {
        ui.label("Stretch Compliance:");
        ui.add(egui::Slider::new(&mut state.cloth_compliance, 0.0..=0.01).text("m/N"));
    });

    let vertex_groups: Vec<String> = if let Some(node) = state.scene.nodes.get(sel_id) {
        if let NodeData::Mesh { base_mesh, .. } = &node.data {
            base_mesh
                .vertex_groups
                .iter()
                .map(|g| g.name.clone())
                .collect()
        } else {
            Vec::new()
        }
    } else {
        Vec::new()
    };

    ui.horizontal(|ui| {
        ui.label("Pin Group:");
        let current_pin = state
            .cloth_pin_group
            .as_deref()
            .unwrap_or("None (Unpinned)");
        egui::ComboBox::from_id_salt("cloth_pin_group")
            .selected_text(current_pin)
            .show_ui(ui, |ui| {
                if ui
                    .selectable_label(state.cloth_pin_group.is_none(), "None (Unpinned)")
                    .clicked()
                {
                    state.cloth_pin_group = None;
                }
                for gname in &vertex_groups {
                    let is_sel = state.cloth_pin_group.as_deref() == Some(gname.as_str());
                    if ui.selectable_label(is_sel, gname).clicked() {
                        state.cloth_pin_group = Some(gname.clone());
                    }
                }
            });
    });

    ui.horizontal(|ui| {
        ui.label("Wind Vector:");
        ui.add(
            egui::DragValue::new(&mut state.cloth_wind.x)
                .speed(0.1_f32)
                .prefix("X: "),
        );
        ui.add(
            egui::DragValue::new(&mut state.cloth_wind.y)
                .speed(0.1_f32)
                .prefix("Y: "),
        );
        ui.add(
            egui::DragValue::new(&mut state.cloth_wind.z)
                .speed(0.1_f32)
                .prefix("Z: "),
        );
    });

    ui.horizontal(|ui| {
        ui.label("Turbulence Gusts:");
        ui.add(egui::Slider::new(&mut state.cloth_turbulence, 0.0_f32..=5.0_f32).text("m/s²"));
    });

    ui.add_space(6.0);
    ui.horizontal(|ui| {
        if ui.button("Spawn Cloth Sheet (4x4m)").clicked() {
            let cloth_mesh = geo_kernel::Primitives::create_plane(4.0, 4.0, 8, 8);
            let node = SceneNode::new_mesh(
                "XpbdClothSheet",
                Transform::from_translation(vec3(0.0, 3.0, 0.0)),
                cloth_mesh,
            );
            let id = state.scene.add_node(node);
            state.selected_node = Some(id);
            state.sync_gpu_meshes();
            state.set_status_message("Spawned dynamic XPBD cloth plane.");
        }
        if ui.button("+ Add Cloth Modifier to Active Mesh").clicked() {
            if let Some(node) = state.scene.nodes.get_mut(sel_id) {
                if let NodeData::Mesh { modifier_stack, .. } = &mut node.data {
                    let mut modifier = ClothModifier::new();
                    modifier.wind = state.cloth_wind;
                    modifier.pin_group = state.cloth_pin_group.clone();
                    modifier_stack.add_modifier(Box::new(modifier));
                    state.scene.mark_dirty(sel_id);
                    state.set_status_message("Added Cloth modifier to active mesh.");
                }
            }
        }
    });

    ui.add_space(6.0);
    let mut step_cloth = false;
    let mut apply_cloth = false;
    let mut reset_cloth = false;

    ui.group(|ui| {
        ui.label(egui::RichText::new("Interactive XPBD Simulator").strong());
        if state.active_cloth_sim.is_none() {
            if ui
                .button("Initialize XPBD Simulator from Active Mesh")
                .clicked()
            {
                if let Some(node) = state.scene.nodes.get(sel_id) {
                    if let NodeData::Mesh { base_mesh, .. } = &node.data {
                        let mut sim = XpbdClothSimulator::new();
                        sim.stretch_compliance = state.cloth_compliance;
                        sim.wind = state.cloth_wind;
                        sim.turbulence = state.cloth_turbulence;
                        sim.pin_group = state.cloth_pin_group.clone();
                        sim.initialize(base_mesh);
                        state.active_cloth_sim = Some(sim);
                        state.set_status_message(
                            "Initialized XPBD cloth simulator with pin constraints.",
                        );
                    }
                }
            }
        } else if let Some(ref sim) = state.active_cloth_sim {
            ui.label(format!(
                "XPBD Particles: {} | Constraints: {}",
                sim.particles.len(),
                sim.distance_constraints.len()
            ));
            ui.horizontal(|ui| {
                if ui.button("Drape Step (16ms)").clicked() {
                    step_cloth = true;
                }
                if ui.button("Apply Drape to Active Mesh").clicked() {
                    apply_cloth = true;
                }
                if ui.small_button("Reset").clicked() {
                    reset_cloth = true;
                }
            });
        }
    });

    if reset_cloth {
        state.active_cloth_sim = None;
    } else if step_cloth {
        if let Some(ref mut sim) = state.active_cloth_sim {
            sim.wind = state.cloth_wind;
            sim.turbulence = state.cloth_turbulence;
            sim.stretch_compliance = state.cloth_compliance;
            sim.step(0.016);
        }
    } else if apply_cloth {
        if let Some(ref sim) = state.active_cloth_sim {
            if let Some(node) = state.scene.nodes.get_mut(sel_id) {
                if let NodeData::Mesh { base_mesh, .. } = &mut node.data {
                    sim.apply_to_mesh(base_mesh);
                    state.scene.mark_dirty(sel_id);
                    state.sync_gpu_meshes();
                    state.set_status_message("Applied simulated cloth drape to active mesh.");
                }
            }
        }
    }
}

pub(super) fn draw_catenary_cables_tab(ui: &mut Ui, state: &mut AppState, _sel_id: NodeId) {
    ui.heading("Dynamic Catenary Hydraulic Cables");
    ui.label(
        egui::RichText::new(
            "Generates physical catenary droop cables, braided harnesses, and pneumatic couplings.",
        )
        .small()
        .weak(),
    );
    ui.separator();

    ui.horizontal(|ui| {
        ui.label("Gravity Sag Factor:");
        ui.add(egui::Slider::new(&mut state.cable_slack, 0.05..=1.5).text("sag"));
    });

    ui.horizontal(|ui| {
        ui.label("Hose Radius:");
        ui.add(egui::Slider::new(&mut state.cable_radius, 0.005..=0.2).text("m"));
    });

    ui.add_space(6.0);
    ui.horizontal(|ui| {
        if ui
            .button("Drop Catenary Cable (Spanning Ports)")
            .on_hover_text("Spans hydraulic hose with industrial hex fittings")
            .clicked()
        {
            let p_a = vec3(-2.0, 2.5, 0.0);
            let p_b = vec3(2.0, 2.0, 0.0);
            let cable = CableGenerator::create_cable(
                p_a,
                p_b,
                state.cable_radius,
                state.cable_slack,
                24,
                8,
            );
            let node = SceneNode::new_mesh("HydraulicCatenaryCable", Transform::IDENTITY, cable);
            let id = state.scene.add_node(node);
            state.selected_node = Some(id);
            state.sync_gpu_meshes();
            state.set_status_message("Generated dynamic catenary hydraulic cable.");
        }
        if ui.button("High-Density Braided Cable (48 segs)").clicked() {
            let p_a = vec3(-1.5, 3.0, -1.0);
            let p_b = vec3(1.5, 1.5, 1.0);
            let cable = CableGenerator::create_cable(
                p_a,
                p_b,
                state.cable_radius * 0.75,
                state.cable_slack * 1.2,
                48,
                12,
            );
            let node = SceneNode::new_mesh("BraidedHarnessCable", Transform::IDENTITY, cable);
            let id = state.scene.add_node(node);
            state.selected_node = Some(id);
            state.sync_gpu_meshes();
            state.set_status_message("Generated high-density braided harness cable.");
        }
    });
}
