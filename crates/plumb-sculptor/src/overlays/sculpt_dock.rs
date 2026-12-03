//! Bottom Shelf Horizontal Sculpt Brush Dock
//!
//! Inspired by the quick brush shelf of SculptForge, ZBrush, and Nomad Sculpt.

use geo_kernel::SculptBrush;

use app::state::AppState;

pub fn render(state: &mut AppState) {
    let ctx = state.egui_ctx.clone();
    let vp = ctx.available_rect();
    let tokens = app::ui::theme::ThemeTokens::from_preset(state.current_theme);
    let center_x = vp.center().x;
    let bottom_y = vp.max.y - 52.0;

    egui::Area::new(egui::Id::new("sculpt_bottom_brush_dock_area"))
        .pivot(egui::Align2::CENTER_BOTTOM)
        .fixed_pos(egui::pos2(center_x, bottom_y))
        .show(&ctx, |ui| {
            tokens
                .floating_frame(&ctx, egui::Margin::symmetric(10.0, 5.0))
                .show(ui, |ui| {
                    egui::ScrollArea::horizontal()
                        .id_salt("sculpt_dock_scroll")
                        .max_width((vp.width() - 32.0).max(200.0))
                        .auto_shrink([true, true])
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(4.0, 0.0);

                        let brushes = [
                            (
                                SculptBrush::Draw,
                                "Draw",
                                "D",
                                "Draw (D): Displaces along hit normal",
                            ),
                            (
                                SculptBrush::Clay,
                                "Clay",
                                "C",
                                "Clay (C): Builds physical clay volume",
                            ),
                            (
                                SculptBrush::ClayBuildup,
                                "Buildup",
                                "B",
                                "Clay Buildup (B): Chisel layered strips",
                            ),
                            (
                                SculptBrush::Smooth,
                                "Smooth",
                                "Shift",
                                "Smooth (Shift+LMB): Laplacian relaxation",
                            ),
                            (
                                SculptBrush::Inflate,
                                "Inflate",
                                "I",
                                "Inflate (I): Volumetric balloon expansion",
                            ),
                            (
                                SculptBrush::Flatten,
                                "Flatten",
                                "F",
                                "Flatten (F): Planar cutting bevels",
                            ),
                            (
                                SculptBrush::Scrape,
                                "Scrape",
                                "S",
                                "Scrape (S): High-angle peak shaving",
                            ),
                            (
                                SculptBrush::Polish,
                                "Polish",
                                "P",
                                "Polish (P): Bilateral boundary polish",
                            ),
                            (
                                SculptBrush::Grab,
                                "Grab",
                                "G",
                                "Grab (G): Direct silhouette translation",
                            ),
                            (
                                SculptBrush::Pinch,
                                "Pinch",
                                "",
                                "Pinch: Pulls geometry radially inward",
                            ),
                            (
                                SculptBrush::Crease,
                                "Crease",
                                "",
                                "Crease: Carves deep sharp seams",
                            ),
                            (
                                SculptBrush::SnakeHook,
                                "Snake",
                                "K",
                                "Snake (K): Dynamic organic extrusion",
                            ),
                            (
                                SculptBrush::Blob,
                                "Blob",
                                "",
                                "Blob: Spherical subsurface dome bulge",
                            ),
                            (
                                SculptBrush::ElasticMove,
                                "Elastic",
                                "",
                                "Elastic Move: Volume-preserving Kelvinlets drag",
                            ),
                            (
                                SculptBrush::ClayStrips,
                                "Strips",
                                "",
                                "Clay Strips: Directional square-tipped clay buildup",
                            ),
                            (
                                SculptBrush::SlideRelax,
                                "Relax",
                                "",
                                "Slide Relax: Tangential topology relaxation without volume loss",
                            ),
                            (
                                SculptBrush::Twist,
                                "Twist",
                                "",
                                "Twist: Spiral/swirl rotation around the surface normal",
                            ),
                            (
                                SculptBrush::Nudge,
                                "Nudge",
                                "",
                                "Nudge: Tangentially slides vertices along the surface",
                            ),
                            (
                                SculptBrush::Layer,
                                "Layer",
                                "",
                                "Layer: Uniform bounded-height clay layer",
                            ),
                            (
                                SculptBrush::Thumb,
                                "Thumb",
                                "",
                                "Thumb: Directional smear and smudge",
                            ),
                            (
                                SculptBrush::Fill,
                                "Fill",
                                "",
                                "Fill: Raises concave valleys up to the tangent plane",
                            ),
                            (
                                SculptBrush::MultiPlaneScrape,
                                "MultiScrape",
                                "",
                                "Multi-Plane Scrape: Dual-angle faceted bevels",
                            ),
                            (
                                SculptBrush::DrawSharp,
                                "DrawSharp",
                                "",
                                "Draw Sharp: Razor-sharp crease & panel-line carving",
                            ),
                            (
                                SculptBrush::DisplaceNoise,
                                "Noise",
                                "",
                                "Displace Noise: Procedural 3D spatial surface relief",
                            ),
                            (
                                SculptBrush::Fairing,
                                "Fairing",
                                "",
                                "Fairing: Volume-preserving two-pass Taubin smoothing",
                            ),
                            (
                                SculptBrush::Vortex,
                                "Vortex",
                                "",
                                "Vortex: Combined spiral twist, radial pinch & lift",
                            ),
                            (
                                SculptBrush::Chisel,
                                "Chisel",
                                "",
                                "Chisel: Stylized V-bevel groove along the stroke",
                            ),
                            (
                                SculptBrush::Ridge,
                                "Ridge",
                                "",
                                "Ridge: Builds raised sharp stylized ridges",
                            ),
                            (
                                SculptBrush::Terrace,
                                "Terrace",
                                "",
                                "Terrace: Stepped height quantization along surface normal",
                            ),
                            (
                                SculptBrush::Magnet,
                                "Magnet",
                                "",
                                "Magnet: Smoothly pulls vertices toward the brush center",
                            ),
                            (
                                SculptBrush::Peaks,
                                "Peaks",
                                "",
                                "Peaks: Amplifies height contrast relative to local mean",
                            ),
                            (
                                SculptBrush::Crumple,
                                "Crumple",
                                "",
                                "Crumple: 3D organic foil/stone wrinkling",
                            ),
                            (
                                SculptBrush::PlanarFacet,
                                "Planar",
                                "",
                                "PlanarFacet: Adaptive local plane flattening for stylized facets",
                            ),
                            (
                                SculptBrush::Wave,
                                "Wave",
                                "",
                                "Wave: Concentric radial ripple along surface normal",
                            ),
                            (
                                SculptBrush::Rake,
                                "Rake",
                                "",
                                "Rake: Parallel claw/tooth striations along stroke",
                            ),
                            (
                                SculptBrush::Spherize,
                                "Spherize",
                                "",
                                "Spherize: Smoothly rounds geometry into a local sphere",
                            ),
                            (
                                SculptBrush::Scales,
                                "Scales",
                                "",
                                "Scales: Overlapping shingle/dragon-scale displacement",
                            ),
                            (
                                SculptBrush::Trench,
                                "Trench",
                                "",
                                "Trench: Flat-bottomed carved moat with raised border rim",
                            ),
                            (
                                SculptBrush::Chamfer,
                                "Chamfer",
                                "",
                                "Chamfer: Curvature-selective beveling of sharp edges",
                            ),
                            (
                                SculptBrush::Pore,
                                "Pore",
                                "",
                                "Pore: Cellular organic skin-pore & weathered micro-pitting",
                            ),
                            (
                                SculptBrush::Cloth,
                                "Cloth",
                                "",
                                "Cloth: Real-time physical wrinkles",
                            ),
                            (
                                SculptBrush::Mask,
                                "Mask",
                                "M",
                                "Mask (M): Pinning freeze weights",
                            ),
                        ];

                        let active = state.sculpt_settings.brush;

                        for (b, label, shortcut, tip) in brushes {
                            let is_active = active == b;
                            let btn_text = if shortcut.is_empty() {
                                label.to_string()
                            } else {
                                format!("{} ({})", label, shortcut)
                            };

                            let (bg_color, text_color, stroke_color) = if is_active {
                                (
                                    tokens.accent,
                                    if tokens.is_dark {
                                        egui::Color32::from_rgb(18, 20, 26)
                                    } else {
                                        egui::Color32::WHITE
                                    },
                                    tokens.accent,
                                )
                            } else {
                                (
                                    tokens.widget_inactive,
                                    tokens.text_primary,
                                    tokens.border_stroke,
                                )
                            };

                            let btn = egui::Button::new(
                                egui::RichText::new(btn_text)
                                    .size(11.0)
                                    .strong()
                                    .color(text_color),
                            )
                            .fill(bg_color)
                            .stroke(egui::Stroke::new(1.0_f32, stroke_color))
                            .rounding(egui::Rounding::same(tokens.rounding));

                            if ui.add(btn).on_hover_text(tip).clicked() {
                                state.sculpt_settings.brush = b;
                            }
                        }
                            });
                        });
                });
        });
}
