//! Inspector panel for Ocean Wave Simulation settings and mesh generation.

use crate::state::AppState;
use geo_kernel::{GerstnerWave, OceanSettings};

pub fn draw_ocean_panel(ui: &mut egui::Ui, state: &mut AppState) {
    ui.heading("Ocean Wave Simulation");
    ui.separator();

    ui.horizontal(|ui| {
        if ui.button("Calm").on_hover_text("Gentle ocean preset").clicked() {
            state.ocean_settings = OceanSettings::calm();
        }
        if ui.button("Choppy").on_hover_text("Moderate ocean with chop preset").clicked() {
            state.ocean_settings = OceanSettings::choppy();
        }
        if ui.button("Storm").on_hover_text("Heavy storm ocean preset").clicked() {
            state.ocean_settings = OceanSettings::storm();
        }
    });

    ui.separator();
    ui.add(egui::Slider::new(&mut state.ocean_settings.resolution, 8..=256).text("Resolution"))
        .on_hover_text("Grid vertex count along each axis");
    ui.add(egui::Slider::new(&mut state.ocean_settings.scale, 1.0_f32..=200.0).text("Scale (m)"))
        .on_hover_text("World-space tile size in metres");
    ui.add(
        egui::Slider::new(&mut state.ocean_settings.foam_threshold, 0.0_f32..=1.0)
            .text("Foam Threshold"),
    )
    .on_hover_text("Jacobian threshold for foam — 0 disables foam computation");

    ui.separator();
    ui.label(egui::RichText::new("Wave Components").strong());

    let mut to_remove: Option<usize> = None;
    for (i, wave) in state.ocean_settings.waves.iter_mut().enumerate() {
        ui.collapsing(format!("Wave {}", i + 1), |ui| {
            ui.add(egui::Slider::new(&mut wave.amplitude, 0.01..=5.0).text("Amplitude (m)"));
            ui.add(egui::Slider::new(&mut wave.wavelength, 0.5..=100.0).text("Wavelength (m)"));
            ui.add(egui::Slider::new(&mut wave.steepness, 0.0..=1.0).text("Steepness"));
            ui.add(egui::Slider::new(&mut wave.speed, 0.1..=10.0).text("Speed (m/s)"));
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(&mut wave.direction[0]).speed(0.01).range(-1.0..=1.0).prefix("Dir X "));
                ui.add(egui::DragValue::new(&mut wave.direction[1]).speed(0.01).range(-1.0..=1.0).prefix("Z "));
            });
            if ui.small_button("Remove").clicked() {
                to_remove = Some(i);
            }
        });
    }
    if let Some(idx) = to_remove {
        state.ocean_settings.waves.remove(idx);
    }

    if state.ocean_settings.waves.len() < 8 {
        if ui.button("+ Add Wave").clicked() {
            state.ocean_settings.waves.push(GerstnerWave::new(
                [1.0, 0.0], 0.1, 8.0, 0.5, 1.5,
            ));
        }
    }

    ui.separator();
    if ui
        .add_sized([ui.available_width(), 24.0], egui::Button::new("Apply Ocean Mesh"))
        .on_hover_text("Generate a displaced ocean mesh and add it to the scene")
        .clicked()
    {
        apply_ocean_mesh(state);
    }
    if state.ocean_state.is_some() {
        if ui
            .add_sized([ui.available_width(), 24.0], egui::Button::new("Step Simulation"))
            .on_hover_text("Advance the ocean simulation by one frame step")
            .clicked()
        {
            step_ocean(state);
        }
    }
}

fn apply_ocean_mesh(state: &mut AppState) {
    let ocean_state = geo_kernel::simulate_ocean_step(&state.ocean_settings, 0.0, 0.0);
    let mesh = geo_kernel::generate_ocean_mesh(&ocean_state);
    state.ocean_state = Some(ocean_state);
    crate::ui::actions::spawning::spawn_primitive_node(state, "Ocean", mesh);
    state.set_status_message("Ocean mesh added to scene.");
}

fn step_ocean(state: &mut AppState) {
    let prev_time = state.ocean_state.as_ref().map_or(0.0, |s| s.time);
    let new_state = geo_kernel::simulate_ocean_step(&state.ocean_settings, prev_time, 1.0 / 24.0);
    let mesh = geo_kernel::generate_ocean_mesh(&new_state);
    state.ocean_state = Some(new_state);
    let ocean_id = state
        .selected_node
        .filter(|&id| {
            state
                .scene
                .nodes
                .get(id)
                .is_some_and(|n| n.name.starts_with("Ocean"))
        })
        .or_else(|| {
            state
                .scene
                .nodes
                .iter()
                .find_map(|(id, n)| n.name.starts_with("Ocean").then_some(id))
        });
    if let Some(id) = ocean_id {
        if let Some(node) = state.scene.nodes.get_mut(id) {
            if let graph_engine::NodeData::Mesh {
                base_mesh,
                cached_render_mesh,
                ..
            } = &mut node.data
            {
                *base_mesh = mesh;
                *cached_render_mesh = None;
                state.scene.mark_dirty(id);
            }
        }
        state.sync_gpu_meshes();
        state.window.request_redraw();
    }
    state.set_status_message("Ocean simulation stepped.");
}
