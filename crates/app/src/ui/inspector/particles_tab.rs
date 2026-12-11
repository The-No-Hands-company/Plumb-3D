use crate::state::AppState;
use egui::Ui;
use graph_engine::EmitterShape;

pub fn draw_particles_tab(ui: &mut Ui, state: &mut AppState) {
    ui.heading("Particle System");
    ui.label(
        egui::RichText::new(
            "Emitter-based particle simulation with effectors (gravity, wind, turbulence, vortex).",
        )
        .small()
        .weak(),
    );
    ui.separator();

    let em = &mut state.particle_system.emitter;

    // ── Emitter shape ──────────────────────────────────────────────────────
    egui::CollapsingHeader::new("Emitter").default_open(true).show(ui, |ui| {
        // Shape ComboBox
        let shape_label = emitter_shape_label(&em.shape);
        egui::ComboBox::from_label("Shape")
            .selected_text(shape_label)
            .show_ui(ui, |ui| {
                if ui.selectable_label(matches!(em.shape, EmitterShape::Point), "Point").clicked() {
                    em.shape = EmitterShape::Point;
                }
                if ui.selectable_label(matches!(em.shape, EmitterShape::Sphere { .. }), "Sphere").clicked() {
                    em.shape = EmitterShape::Sphere { radius: 0.5 };
                }
                if ui.selectable_label(matches!(em.shape, EmitterShape::Disc { .. }), "Disc").clicked() {
                    em.shape = EmitterShape::Disc { radius: 0.5 };
                }
                if ui.selectable_label(matches!(em.shape, EmitterShape::Box { .. }), "Box").clicked() {
                    em.shape = EmitterShape::Box { half_extents: [0.5; 3] };
                }
            });

        // Shape-specific radius / extents
        match &mut em.shape {
            EmitterShape::Sphere { radius } => {
                ui.add(egui::Slider::new(radius, 0.01..=5.0).text("Radius"));
            }
            EmitterShape::Disc { radius } => {
                ui.add(egui::Slider::new(radius, 0.01..=5.0).text("Radius"));
            }
            EmitterShape::Box { half_extents } => {
                ui.horizontal(|ui| {
                    ui.label("Half-extents:");
                    ui.add(egui::DragValue::new(&mut half_extents[0]).speed(0.01).prefix("X: "));
                    ui.add(egui::DragValue::new(&mut half_extents[1]).speed(0.01).prefix("Y: "));
                    ui.add(egui::DragValue::new(&mut half_extents[2]).speed(0.01).prefix("Z: "));
                });
            }
            EmitterShape::Point => {}
        }

        ui.add(egui::Slider::new(&mut em.rate, 1.0..=1000.0).text("Rate (particles/s)"));
        ui.horizontal(|ui| {
            ui.label("Lifetime:");
            ui.add(egui::DragValue::new(&mut em.lifetime_range[0]).speed(0.1).prefix("min ").suffix("s"));
            ui.add(egui::DragValue::new(&mut em.lifetime_range[1]).speed(0.1).prefix("max ").suffix("s"));
        });
        ui.horizontal(|ui| {
            ui.label("Speed:");
            ui.add(egui::DragValue::new(&mut em.speed_range[0]).speed(0.1).prefix("min "));
            ui.add(egui::DragValue::new(&mut em.speed_range[1]).speed(0.1).prefix("max "));
        });
        ui.add(egui::Slider::new(&mut em.spread_angle, 0.0..=std::f32::consts::PI).text("Spread (rad)"));
        ui.add(egui::Slider::new(&mut em.size, 0.001..=0.5).text("Particle Size"));

        ui.horizontal(|ui| {
            ui.label("Start:");
            ui.add(egui::DragValue::new(&mut em.start_time).speed(0.1).suffix("s"));
            ui.label("End:");
            ui.add(egui::DragValue::new(&mut em.end_time).speed(0.1).suffix("s (0=∞)"));
        });
    });

    // ── Gravity ────────────────────────────────────────────────────────────
    egui::CollapsingHeader::new("Global Gravity").default_open(false).show(ui, |ui| {
        let g = &mut state.particle_system.gravity;
        ui.horizontal(|ui| {
            ui.add(egui::DragValue::new(&mut g.x).speed(0.1).prefix("X: "));
            ui.add(egui::DragValue::new(&mut g.y).speed(0.1).prefix("Y: "));
            ui.add(egui::DragValue::new(&mut g.z).speed(0.1).prefix("Z: "));
        });
        if ui.button("Reset to Earth (-9.81 Y)").clicked() {
            *g = core_math::vec3(0.0, -9.81, 0.0);
        }
    });

    // ── Simulation controls ────────────────────────────────────────────────
    ui.separator();
    ui.horizontal(|ui| {
        if ui.button("▶  Step (1/60 s)").clicked() {
            state.particle_system.step(1.0 / 60.0);
        }
        if ui.button("Reset").clicked() {
            state.particle_system.reset();
        }
    });
    ui.label(format!(
        "Live particles: {}   |   Time: {:.2} s",
        state.particle_system.particles.len(),
        state.particle_system.current_time,
    ));
}

fn emitter_shape_label(shape: &EmitterShape) -> &'static str {
    match shape {
        EmitterShape::Point => "Point",
        EmitterShape::Sphere { .. } => "Sphere",
        EmitterShape::Disc { .. } => "Disc",
        EmitterShape::Box { .. } => "Box",
    }
}
