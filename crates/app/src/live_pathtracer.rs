//! Live Rendered Viewport HUD badge (`ViewportShadingMode::Rendered`).
//!
//! Progressive path-tracing execution is handled by `run_progressive_viewport_pass`
//! (`GpuPathTracerPass` / `PathTracerDelegate`) inside `render/snapshot.rs`.

use crate::state::AppState;
use render_viewport::ViewportShadingMode;

/// Retained for overlay callers; progressive stepping now runs inside `execute_passes`.
pub fn step_live_viewport_pathtracer(_state: &mut AppState) {}

/// Renders the live sample-count & backend HUD badge when `ViewportShadingMode::Rendered` is active.
pub fn render_live_pathtracer_overlay(state: &mut AppState) {
    if state.viewport_shading != ViewportShadingMode::Rendered {
        return;
    }

    let samples = state.live_rendered_samples;
    let max_s = state.live_pathtracer_max_samples.max(1);
    let backend = state.live_rendered_backend;
    let ctx = state.egui_ctx.clone();

    egui::Area::new(egui::Id::new("live_pathtracer_hud"))
        .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-290.0, 56.0))
        .order(egui::Order::Middle)
        .show(&ctx, |ui| {
            egui::Frame::window(ui.style())
                .fill(egui::Color32::from_rgba_premultiplied(18, 22, 28, 230))
                .stroke(egui::Stroke::new(
                    1.0_f32,
                    egui::Color32::from_rgb(255, 180, 50),
                ))
                .rounding(egui::Rounding::same(5.0))
                .inner_margin(egui::Margin::symmetric(10.0, 5.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let converged = samples >= max_s;
                        let status = if converged { "Converged" } else { "Tracing" };
                        let color = if converged {
                            egui::Color32::from_rgb(100, 255, 120)
                        } else {
                            egui::Color32::from_rgb(255, 200, 80)
                        };
                        ui.label(
                            egui::RichText::new(format!(
                                "{} [{}]: {}/{} SPP",
                                status, backend, samples, max_s
                            ))
                            .strong()
                            .color(color),
                        );
                    });
                });
        });
}
