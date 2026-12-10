//! Render Layers — Blender-parity view-layer system for the production renderer.
//!
//! Each `RenderLayer` is an independently enabled composition slot: it names
//! which scene objects contribute and carries per-layer settings that are
//! composited together at the end of a production render pass.

use egui::{Color32, RichText, Ui};

/// A single named render layer (view layer).
#[derive(Debug, Clone)]
pub struct RenderLayer {
    pub id: u32,
    pub name: String,
    /// When false this layer is skipped during rendering.
    pub enabled: bool,
    /// Include all scene objects in this layer (true = match Blender default).
    pub include_all: bool,
    /// Light contribution multiplier for this layer (1.0 = normal).
    pub light_intensity: f32,
    /// Shadow catcher plane enabled for this layer.
    pub shadow_catcher: bool,
}

impl RenderLayer {
    #[must_use]
    pub fn new(id: u32, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            enabled: true,
            include_all: true,
            light_intensity: 1.0,
            shadow_catcher: false,
        }
    }
}

/// Stack of named render layers for multi-layer EXR composition.
#[derive(Debug, Clone)]
pub struct RenderLayerStack {
    pub layers: Vec<RenderLayer>,
    pub active_idx: usize,
    next_id: u32,
}

impl Default for RenderLayerStack {
    fn default() -> Self {
        Self {
            layers: vec![RenderLayer::new(0, "ViewLayer")],
            active_idx: 0,
            next_id: 1,
        }
    }
}

impl RenderLayerStack {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_layer(&mut self, name: impl Into<String>) {
        let id = self.next_id;
        self.next_id += 1;
        self.layers.push(RenderLayer::new(id, name));
        self.active_idx = self.layers.len() - 1;
    }

    pub fn remove_active(&mut self) {
        if self.layers.len() <= 1 {
            return;
        }
        self.layers.remove(self.active_idx);
        if self.active_idx >= self.layers.len() {
            self.active_idx = self.layers.len() - 1;
        }
    }

    #[must_use]
    pub fn active(&self) -> Option<&RenderLayer> {
        self.layers.get(self.active_idx)
    }

    #[must_use]
    pub fn active_mut(&mut self) -> Option<&mut RenderLayer> {
        self.layers.get_mut(self.active_idx)
    }

    #[must_use]
    pub fn enabled_count(&self) -> usize {
        self.layers.iter().filter(|l| l.enabled).count()
    }
}

/// Draw the render layers side-panel.
pub fn draw_render_layers_panel(ui: &mut Ui, stack: &mut RenderLayerStack) {
    ui.heading("Render Layers");
    ui.separator();

    let enabled = stack.enabled_count();
    ui.label(
        RichText::new(format!("{} of {} layers enabled", enabled, stack.layers.len()))
            .color(Color32::from_rgb(120, 130, 145))
            .small(),
    );
    ui.add_space(4.0);

    // ── Layer list ────────────────────────────────────────────────────────────
    let mut activate_idx: Option<usize> = None;
    for (idx, layer) in stack.layers.iter_mut().enumerate() {
        let is_active = idx == stack.active_idx;
        egui::Frame::none()
            .fill(if is_active {
                Color32::from_rgb(45, 55, 70)
            } else {
                Color32::from_rgb(28, 32, 40)
            })
            .rounding(egui::Rounding::same(4.0))
            .inner_margin(egui::Margin::symmetric(6.0, 3.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut layer.enabled, "");
                    let lbl = ui.selectable_label(is_active, RichText::new(&layer.name).strong());
                    if lbl.clicked() {
                        activate_idx = Some(idx);
                    }
                });
            });
        ui.add_space(2.0);
    }
    if let Some(idx) = activate_idx {
        stack.active_idx = idx;
    }

    // ── Layer action buttons ───────────────────────────────────────────────────
    ui.horizontal(|ui| {
        if ui.button("+ Layer").clicked() {
            let n = stack.layers.len() + 1;
            stack.add_layer(format!("ViewLayer.{n:03}"));
        }
        if ui
            .add_enabled(stack.layers.len() > 1, egui::Button::new("− Remove"))
            .clicked()
        {
            stack.remove_active();
        }
    });

    // ── Active layer settings ─────────────────────────────────────────────────
    if let Some(layer) = stack.active_mut() {
        ui.separator();
        ui.label(RichText::new(layer.name.clone()).strong());

        ui.checkbox(&mut layer.include_all, "Include all scene objects");
        ui.horizontal(|ui| {
            ui.label("Light Intensity:");
            ui.add(
                egui::Slider::new(&mut layer.light_intensity, 0.0_f32..=4.0_f32)
                    .fixed_decimals(2),
            );
        });
        ui.checkbox(&mut layer.shadow_catcher, "Shadow catcher plane");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_render_layer_stack_default_has_one_layer() {
        let stack = RenderLayerStack::default();
        assert_eq!(stack.layers.len(), 1);
        assert_eq!(stack.layers[0].name, "ViewLayer");
        assert!(stack.layers[0].enabled);
    }

    #[test]
    fn test_add_and_remove_render_layer() {
        let mut stack = RenderLayerStack::new();
        stack.add_layer("Background");
        assert_eq!(stack.layers.len(), 2);
        assert_eq!(stack.active_idx, 1);
        stack.remove_active();
        assert_eq!(stack.layers.len(), 1);
        assert_eq!(stack.active_idx, 0);
    }

    #[test]
    fn test_remove_last_layer_is_a_noop() {
        let mut stack = RenderLayerStack::new();
        stack.remove_active();
        assert_eq!(stack.layers.len(), 1);
    }

    #[test]
    fn test_enabled_count() {
        let mut stack = RenderLayerStack::new();
        stack.add_layer("BG");
        stack.layers[0].enabled = false;
        assert_eq!(stack.enabled_count(), 1);
    }
}
