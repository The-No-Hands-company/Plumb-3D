use crate::state::AppState;
use egui::Ui;
use graph_engine::{
    BlurFilter, CompBlendMode, CompositorGraph, CompositorNodeKind, GlareType,
};

pub fn draw_compositor_editor(state: &mut AppState) {
    if !state.show_compositor {
        return;
    }
    let ctx = state.egui_ctx.clone();
    let mut open = state.show_compositor;
    egui::Window::new("Compositor")
        .default_size([900.0, 500.0])
        .resizable(true)
        .collapsible(true)
        .open(&mut open)
        .show(&ctx, |ui| {
            draw_compositor_inner(ui, state);
        });
    state.show_compositor = open;
}

fn draw_compositor_inner(ui: &mut Ui, state: &mut AppState) {
    ui.horizontal(|ui| {
        ui.checkbox(&mut state.compositor_graph.is_active, "Use Compositor");
        ui.separator();
        // Add node palette
        ui.menu_button("Add Node", |ui| {
            draw_add_node_menu(ui, &mut state.compositor_graph);
        });
        if ui.button("Reset").clicked() {
            state.compositor_graph = CompositorGraph::default();
        }
    });
    ui.separator();

    // Node list panel (left side)
    ui.columns(2, |cols| {
        cols[0].heading("Nodes");
        let graph = &mut state.compositor_graph;
        let mut to_remove: Option<u32> = None;

        egui::ScrollArea::vertical().id_salt("comp_node_list").show(&mut cols[0], |ui| {
            for node in graph.nodes.iter_mut() {
                let name = CompositorGraph::node_display_name(&node.kind);
                let header = egui::CollapsingHeader::new(format!("{} ({})", name, node.id))
                    .id_salt(node.id)
                    .default_open(false)
                    .show(ui, |ui| {
                        ui.checkbox(&mut node.is_muted, "Mute");
                        draw_node_controls(ui, &mut node.kind);
                    });
                if header.header_response.secondary_clicked() {
                    to_remove = Some(node.id);
                }
            }
        });

        if let Some(id) = to_remove {
            state.compositor_graph.remove_node(id);
        }

        // Links / connection list (right column)
        cols[1].heading("Links");
        egui::ScrollArea::vertical().id_salt("comp_links").show(&mut cols[1], |ui| {
            for link in &state.compositor_graph.links {
                ui.label(format!(
                    "Node {} port {} → Node {} port {}",
                    link.from_node, link.from_port, link.to_node, link.to_port
                ));
            }
            if state.compositor_graph.links.is_empty() {
                ui.label(egui::RichText::new("No connections yet.").weak().italics());
            }
        });
    });
}

fn draw_node_controls(ui: &mut Ui, kind: &mut CompositorNodeKind) {
    match kind {
        CompositorNodeKind::AlphaOver { factor, convert_premul } => {
            ui.add(egui::Slider::new(factor, 0.0..=1.0).text("Factor"));
            ui.checkbox(convert_premul, "Convert Premul");
        }
        CompositorNodeKind::Mix { blend_mode, factor, clamp } => {
            egui::ComboBox::from_label("Mode")
                .selected_text(blend_mode_label(*blend_mode))
                .show_ui(ui, |ui| {
                    for m in ALL_BLEND_MODES {
                        ui.selectable_value(blend_mode, *m, blend_mode_label(*m));
                    }
                });
            ui.add(egui::Slider::new(factor, 0.0..=1.0).text("Factor"));
            ui.checkbox(clamp, "Clamp");
        }
        CompositorNodeKind::ColorBalance { lift, gamma, gain } => {
            ui.label("Lift:");
            ui.color_edit_button_rgb(lift);
            ui.label("Gamma:");
            ui.color_edit_button_rgb(gamma);
            ui.label("Gain:");
            ui.color_edit_button_rgb(gain);
        }
        CompositorNodeKind::HueSatValue { hue, saturation, value } => {
            ui.add(egui::Slider::new(hue, 0.0..=1.0).text("Hue"));
            ui.add(egui::Slider::new(saturation, 0.0..=2.0).text("Saturation"));
            ui.add(egui::Slider::new(value, 0.0..=2.0).text("Value"));
        }
        CompositorNodeKind::BrightContrast { bright, contrast } => {
            ui.add(egui::Slider::new(bright, -1.0..=1.0).text("Bright"));
            ui.add(egui::Slider::new(contrast, -1.0..=1.0).text("Contrast"));
        }
        CompositorNodeKind::GammaCorrect { gamma } => {
            ui.add(egui::Slider::new(gamma, 0.1..=4.0).text("Gamma").logarithmic(true));
        }
        CompositorNodeKind::Exposure { exposure } => {
            ui.add(egui::Slider::new(exposure, -6.0..=6.0).text("Exposure EV"));
        }
        CompositorNodeKind::Blur { size_x, size_y, filter_type } => {
            ui.add(egui::Slider::new(size_x, 0.0..=64.0).text("Size X"));
            ui.add(egui::Slider::new(size_y, 0.0..=64.0).text("Size Y"));
            egui::ComboBox::from_label("Filter")
                .selected_text(blur_filter_label(*filter_type))
                .show_ui(ui, |ui| {
                    for f in ALL_BLUR_FILTERS {
                        ui.selectable_value(filter_type, *f, blur_filter_label(*f));
                    }
                });
        }
        CompositorNodeKind::Glare { glare_type, threshold, mix, size } => {
            egui::ComboBox::from_label("Type")
                .selected_text(glare_type_label(*glare_type))
                .show_ui(ui, |ui| {
                    for g in ALL_GLARE_TYPES {
                        ui.selectable_value(glare_type, *g, glare_type_label(*g));
                    }
                });
            ui.add(egui::Slider::new(threshold, 0.0..=4.0).text("Threshold"));
            ui.add(egui::Slider::new(mix, -1.0..=1.0).text("Mix"));
            ui.add(egui::Slider::new(size, 1..=9).text("Size"));
        }
        CompositorNodeKind::LensDist { distort, dispersion } => {
            ui.add(egui::Slider::new(distort, -1.0..=1.0).text("Distort"));
            ui.add(egui::Slider::new(dispersion, 0.0..=1.0).text("Dispersion"));
        }
        CompositorNodeKind::Vignette { amount, midpoint } => {
            ui.add(egui::Slider::new(amount, 0.0..=2.0).text("Amount"));
            ui.add(egui::Slider::new(midpoint, 0.0..=1.0).text("Midpoint"));
        }
        CompositorNodeKind::FilmGrain { strength, size } => {
            ui.add(egui::Slider::new(strength, 0.0..=1.0).text("Strength"));
            ui.add(egui::Slider::new(size, 0.1..=4.0).text("Size"));
        }
        CompositorNodeKind::Value { value } => {
            ui.add(egui::DragValue::new(value).speed(0.01).prefix("Value: "));
        }
        CompositorNodeKind::RenderLayers { scene_name } => {
            ui.label(format!("Scene: {scene_name}"));
        }
        _ => {}
    }
}

fn draw_add_node_menu(ui: &mut Ui, graph: &mut CompositorGraph) {
    ui.label(egui::RichText::new("Input").strong());
    if ui.button("Render Layers").clicked() {
        graph.add_node(CompositorNodeKind::RenderLayers { scene_name: "Scene".into() }, [300.0, 100.0]);
        ui.close_menu();
    }
    if ui.button("Image").clicked() {
        graph.add_node(CompositorNodeKind::Image { path: String::new() }, [300.0, 150.0]);
        ui.close_menu();
    }
    if ui.button("Value").clicked() {
        graph.add_node(CompositorNodeKind::Value { value: 1.0 }, [300.0, 200.0]);
        ui.close_menu();
    }

    ui.separator();
    ui.label(egui::RichText::new("Color").strong());
    if ui.button("Alpha Over").clicked() {
        graph.add_node(CompositorNodeKind::AlphaOver { factor: 1.0, convert_premul: false }, [400.0, 100.0]);
        ui.close_menu();
    }
    if ui.button("Mix").clicked() {
        graph.add_node(CompositorNodeKind::Mix { blend_mode: CompBlendMode::Mix, factor: 0.5, clamp: false }, [400.0, 150.0]);
        ui.close_menu();
    }
    if ui.button("Color Balance").clicked() {
        graph.add_node(CompositorNodeKind::ColorBalance { lift: [1.0; 3], gamma: [1.0; 3], gain: [1.0; 3] }, [400.0, 200.0]);
        ui.close_menu();
    }
    if ui.button("Hue/Sat/Value").clicked() {
        graph.add_node(CompositorNodeKind::HueSatValue { hue: 0.5, saturation: 1.0, value: 1.0 }, [400.0, 250.0]);
        ui.close_menu();
    }
    if ui.button("Bright/Contrast").clicked() {
        graph.add_node(CompositorNodeKind::BrightContrast { bright: 0.0, contrast: 0.0 }, [400.0, 300.0]);
        ui.close_menu();
    }
    if ui.button("Gamma").clicked() {
        graph.add_node(CompositorNodeKind::GammaCorrect { gamma: 1.0 }, [400.0, 350.0]);
        ui.close_menu();
    }
    if ui.button("Exposure").clicked() {
        graph.add_node(CompositorNodeKind::Exposure { exposure: 0.0 }, [400.0, 400.0]);
        ui.close_menu();
    }

    ui.separator();
    ui.label(egui::RichText::new("Filter").strong());
    if ui.button("Blur").clicked() {
        graph.add_node(CompositorNodeKind::Blur { size_x: 2.0, size_y: 2.0, filter_type: BlurFilter::Gaussian }, [500.0, 100.0]);
        ui.close_menu();
    }
    if ui.button("Glare").clicked() {
        graph.add_node(CompositorNodeKind::Glare { glare_type: GlareType::Streaks, threshold: 1.0, mix: 0.0, size: 8 }, [500.0, 150.0]);
        ui.close_menu();
    }
    if ui.button("Lens Distortion").clicked() {
        graph.add_node(CompositorNodeKind::LensDist { distort: 0.0, dispersion: 0.0 }, [500.0, 200.0]);
        ui.close_menu();
    }
    if ui.button("Vignette").clicked() {
        graph.add_node(CompositorNodeKind::Vignette { amount: 0.5, midpoint: 0.5 }, [500.0, 250.0]);
        ui.close_menu();
    }
    if ui.button("Film Grain").clicked() {
        graph.add_node(CompositorNodeKind::FilmGrain { strength: 0.1, size: 1.0 }, [500.0, 300.0]);
        ui.close_menu();
    }

    ui.separator();
    ui.label(egui::RichText::new("Output").strong());
    if ui.button("Composite").clicked() {
        graph.add_node(CompositorNodeKind::Composite, [650.0, 200.0]);
        ui.close_menu();
    }
    if ui.button("Viewer").clicked() {
        graph.add_node(CompositorNodeKind::Viewer, [650.0, 250.0]);
        ui.close_menu();
    }
}

// ── Label helpers ─────────────────────────────────────────────────────────────

fn blend_mode_label(m: CompBlendMode) -> &'static str {
    match m {
        CompBlendMode::Mix => "Mix", CompBlendMode::Add => "Add",
        CompBlendMode::Subtract => "Subtract", CompBlendMode::Multiply => "Multiply",
        CompBlendMode::Screen => "Screen", CompBlendMode::Overlay => "Overlay",
        CompBlendMode::Dodge => "Dodge", CompBlendMode::Burn => "Burn",
        CompBlendMode::HardLight => "Hard Light", CompBlendMode::SoftLight => "Soft Light",
        CompBlendMode::Difference => "Difference", CompBlendMode::Darken => "Darken",
        CompBlendMode::Lighten => "Lighten", CompBlendMode::Hue => "Hue",
        CompBlendMode::Saturation => "Saturation", CompBlendMode::Color => "Color",
        CompBlendMode::Value => "Value",
    }
}

fn blur_filter_label(f: BlurFilter) -> &'static str {
    match f {
        BlurFilter::Box => "Box", BlurFilter::Gaussian => "Gaussian",
        BlurFilter::Tent => "Tent", BlurFilter::Quadratic => "Quadratic",
        BlurFilter::Cubic => "Cubic",
    }
}

fn glare_type_label(g: GlareType) -> &'static str {
    match g {
        GlareType::GhostStreaks => "Ghost Streaks", GlareType::Streaks => "Streaks",
        GlareType::Fog => "Fog Glow", GlareType::SimpleStars => "Simple Star",
    }
}

const ALL_BLEND_MODES: &[CompBlendMode] = &[
    CompBlendMode::Mix, CompBlendMode::Add, CompBlendMode::Subtract, CompBlendMode::Multiply,
    CompBlendMode::Screen, CompBlendMode::Overlay, CompBlendMode::Dodge, CompBlendMode::Burn,
    CompBlendMode::HardLight, CompBlendMode::SoftLight, CompBlendMode::Difference,
    CompBlendMode::Darken, CompBlendMode::Lighten, CompBlendMode::Hue, CompBlendMode::Saturation,
    CompBlendMode::Color, CompBlendMode::Value,
];

const ALL_BLUR_FILTERS: &[BlurFilter] = &[
    BlurFilter::Box, BlurFilter::Gaussian, BlurFilter::Tent,
    BlurFilter::Quadratic, BlurFilter::Cubic,
];

const ALL_GLARE_TYPES: &[GlareType] = &[
    GlareType::GhostStreaks, GlareType::Streaks, GlareType::Fog, GlareType::SimpleStars,
];
