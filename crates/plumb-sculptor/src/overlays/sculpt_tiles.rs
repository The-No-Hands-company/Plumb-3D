//! Left Shelf Sculpt Tiles (Active Brush, Stroke Mode, Alpha Texture, LookDev MatCap)
//!
//! Inspired by the iconic tile architecture of ZBrush and SculptForge.

use geo_kernel::{BrushAlphaTexture, SculptBrush, StrokeMode};
use render_viewport::ViewportShadingMode;

use app::state::AppState;

pub fn render(state: &mut AppState) {
    let ctx = state.egui_ctx.clone();
    let vp = ctx.available_rect();
    let tokens = app::ui::theme::ThemeTokens::from_preset(state.current_theme);
    let left_x = vp.min.x + 12.0;
    let top_y = vp.min.y + 48.0;

    egui::Area::new(egui::Id::new("sculpt_shelf_tiles_area"))
        .fixed_pos(egui::pos2(left_x, top_y))
        .show(&ctx, |ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(0.0, 6.0);

                // 1. Brush Tile
                render_brush_tile(ui, state, &tokens);

                // 2. Stroke Mode Tile
                render_stroke_tile(ui, state, &tokens);

                // 3. Alpha Texture Tile
                render_alpha_tile(ui, state, &tokens);

                // 4. MatCap LookDev Tile
                render_matcap_tile(ui, state, &tokens);

                // 5. Stencil Projection Tile
                render_stencil_tile(ui, state, &tokens);
            });
        });
}

fn tile_frame(tokens: &app::ui::theme::ThemeTokens) -> egui::Frame {
    egui::Frame::none()
        .fill(tokens.bg_window)
        .stroke(egui::Stroke::new(1.0_f32, tokens.border_stroke))
        .rounding(egui::Rounding::same(tokens.rounding.max(6.0)))
        .inner_margin(egui::Margin::symmetric(6.0, 5.0))
}

fn render_brush_tile(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tokens: &app::ui::theme::ThemeTokens,
) {
    let cur_brush = state.sculpt_settings.brush;
    let (icon, name, shortcut) = match cur_brush {
        SculptBrush::Draw => ("DRAW", "Draw", "D"),
        SculptBrush::Clay => ("CLAY", "Clay", "C"),
        SculptBrush::ClayBuildup => ("BLD", "Buildup", "B"),
        SculptBrush::Smooth => ("SMTH", "Smooth", "Shift"),
        SculptBrush::Inflate => ("INFL", "Inflate", "I"),
        SculptBrush::Flatten => ("FLAT", "Flatten", "F"),
        SculptBrush::Scrape => ("SCRP", "Scrape", "S"),
        SculptBrush::Polish => ("POL", "Polish", "P"),
        SculptBrush::Grab => ("GRAB", "Grab", "G"),
        SculptBrush::Pinch => ("PNCH", "Pinch", "-"),
        SculptBrush::Crease => ("CRSE", "Crease", "-"),
        SculptBrush::SnakeHook => ("SNK", "Snake", "K"),
        SculptBrush::Blob => ("BLOB", "Blob", "-"),
        SculptBrush::ElasticMove => ("ELST", "Elastic", "-"),
        SculptBrush::ClayStrips => ("STRP", "Strips", "-"),
        SculptBrush::SlideRelax => ("RELX", "Relax", "-"),
        SculptBrush::Twist => ("TWST", "Twist", "-"),
        SculptBrush::Nudge => ("NUDG", "Nudge", "-"),
        SculptBrush::Layer => ("LAYR", "Layer", "-"),
        SculptBrush::Thumb => ("THMB", "Thumb", "-"),
        SculptBrush::Fill => ("FILL", "Fill", "-"),
        SculptBrush::MultiPlaneScrape => ("MSCR", "MultiScrape", "-"),
        SculptBrush::DrawSharp => ("DSHP", "DrawSharp", "-"),
        SculptBrush::DisplaceNoise => ("NOIS", "Noise", "-"),
        SculptBrush::Fairing => ("FAIR", "Fairing", "-"),
        SculptBrush::Vortex => ("VRTX", "Vortex", "-"),
        SculptBrush::Chisel => ("CHSL", "Chisel", "-"),
        SculptBrush::Ridge => ("RIDG", "Ridge", "-"),
        SculptBrush::Terrace => ("TERR", "Terrace", "-"),
        SculptBrush::Magnet => ("MGNT", "Magnet", "-"),
        SculptBrush::Peaks => ("PEAK", "Peaks", "-"),
        SculptBrush::Crumple => ("CRMP", "Crumple", "-"),
        SculptBrush::PlanarFacet => ("PLNR", "Planar", "-"),
        SculptBrush::Wave => ("WAVE", "Wave", "-"),
        SculptBrush::Rake => ("RAKE", "Rake", "-"),
        SculptBrush::Spherize => ("SPHR", "Spherize", "-"),
        SculptBrush::Scales => ("SCAL", "Scales", "-"),
        SculptBrush::Trench => ("TRNC", "Trench", "-"),
        SculptBrush::Chamfer => ("CHMF", "Chamfer", "-"),
        SculptBrush::Pore => ("PORE", "Pore", "-"),
        SculptBrush::Cloth => ("CLTH", "Cloth", "-"),
        SculptBrush::Mask => ("MASK", "Mask", "M"),
        SculptBrush::TrimDynamic => ("TRMD", "Trim Dyn", "-"),
        SculptBrush::TrimFlat => ("TRMF", "Trim Flat", "-"),
        SculptBrush::GradientMask => ("GMSK", "Grad Mask", "-"),
        SculptBrush::FloodFillMask => ("FFMK", "Flood Mask", "-"),
        SculptBrush::VdmStamp => ("VDM", "VDM Stamp", "-"),
    };

    tile_frame(tokens).show(ui, |ui| {
        ui.set_width(62.0);
        ui.vertical_centered(|ui| {
            ui.label(
                egui::RichText::new("BRUSH")
                    .size(9.0)
                    .strong()
                    .color(tokens.text_muted),
            );

            let resp = ui
                .add_sized(
                    [58.0, 26.0],
                    egui::Button::new(
                        egui::RichText::new(icon)
                            .size(12.0)
                            .strong()
                            .color(egui::Color32::from_rgb(226, 179, 87)),
                    )
                    .fill(tokens.widget_inactive),
                )
                .on_hover_text(format!(
                    "Active Brush: {} [{}]\nClick to cycle brushes or use bottom dock.",
                    name, shortcut
                ));

            if resp.clicked() {
                state.sculpt_settings.brush = match cur_brush {
                    SculptBrush::Draw => SculptBrush::DrawSharp,
                    SculptBrush::DrawSharp => SculptBrush::Chisel,
                    SculptBrush::Chisel => SculptBrush::Ridge,
                    SculptBrush::Ridge => SculptBrush::Clay,
                    SculptBrush::Clay => SculptBrush::ClayBuildup,
                    SculptBrush::ClayBuildup => SculptBrush::ClayStrips,
                    SculptBrush::ClayStrips => SculptBrush::Layer,
                    SculptBrush::Layer => SculptBrush::Smooth,
                    SculptBrush::Smooth => SculptBrush::Fairing,
                    SculptBrush::Fairing => SculptBrush::SlideRelax,
                    SculptBrush::SlideRelax => SculptBrush::Inflate,
                    SculptBrush::Inflate => SculptBrush::Flatten,
                    SculptBrush::Flatten => SculptBrush::Fill,
                    SculptBrush::Fill => SculptBrush::Scrape,
                    SculptBrush::Scrape => SculptBrush::MultiPlaneScrape,
                    SculptBrush::MultiPlaneScrape => SculptBrush::Terrace,
                    SculptBrush::Terrace => SculptBrush::Polish,
                    SculptBrush::Polish => SculptBrush::Grab,
                    SculptBrush::Grab => SculptBrush::Magnet,
                    SculptBrush::Magnet => SculptBrush::ElasticMove,
                    SculptBrush::ElasticMove => SculptBrush::Nudge,
                    SculptBrush::Nudge => SculptBrush::Thumb,
                    SculptBrush::Thumb => SculptBrush::SnakeHook,
                    SculptBrush::SnakeHook => SculptBrush::Blob,
                    SculptBrush::Blob => SculptBrush::Twist,
                    SculptBrush::Twist => SculptBrush::Vortex,
                    SculptBrush::Vortex => SculptBrush::Crumple,
                    SculptBrush::Crumple => SculptBrush::Peaks,
                    SculptBrush::Peaks => SculptBrush::PlanarFacet,
                    SculptBrush::PlanarFacet => SculptBrush::Wave,
                    SculptBrush::Wave => SculptBrush::Rake,
                    SculptBrush::Rake => SculptBrush::Spherize,
                    SculptBrush::Spherize => SculptBrush::Scales,
                    SculptBrush::Scales => SculptBrush::Trench,
                    SculptBrush::Trench => SculptBrush::Chamfer,
                    SculptBrush::Chamfer => SculptBrush::Pore,
                    SculptBrush::Pore => SculptBrush::Cloth,
                    SculptBrush::Cloth => SculptBrush::Mask,
                    SculptBrush::Mask => SculptBrush::Draw,
                    _ => SculptBrush::Draw,
                };
            }

            ui.label(
                egui::RichText::new(name)
                    .size(10.0)
                    .color(tokens.text_primary),
            );
        });
    });
}

fn render_stroke_tile(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tokens: &app::ui::theme::ThemeTokens,
) {
    let mode = state.stroke_mode;
    let (icon, label) = match mode {
        StrokeMode::Dots => ("...", "Dots"),
        StrokeMode::DragRect => ("[ ]", "DragRect"),
        StrokeMode::DragDot => ("(*)", "DragDot"),
        StrokeMode::Airbrush => ("~~~", "Airbrush"),
        StrokeMode::Anchored => ("<+>", "Anchored"),
    };

    tile_frame(tokens).show(ui, |ui| {
        ui.set_width(62.0);
        ui.vertical_centered(|ui| {
            ui.label(
                egui::RichText::new("STROKE")
                    .size(9.0)
                    .strong()
                    .color(tokens.text_muted),
            );

            let resp = ui.add_sized(
                [58.0, 22.0],
                egui::Button::new(
                    egui::RichText::new(icon)
                        .size(11.0)
                        .strong()
                        .color(egui::Color32::from_rgb(100, 180, 255)),
                )
                .fill(tokens.widget_inactive),
            )
            .on_hover_text(format!("Stroke Mode: {}\nClick to cycle (Dots, DragRect, DragDot, Airbrush, Anchored).", label));

            if resp.clicked() {
                state.stroke_mode = match mode {
                    StrokeMode::Dots => StrokeMode::DragRect,
                    StrokeMode::DragRect => StrokeMode::DragDot,
                    StrokeMode::DragDot => StrokeMode::Airbrush,
                    StrokeMode::Airbrush => StrokeMode::Anchored,
                    StrokeMode::Anchored => StrokeMode::Dots,
                };
            }

            ui.label(
                egui::RichText::new(label)
                    .size(9.5)
                    .color(tokens.text_primary),
            );
        });
    });
}

fn render_alpha_tile(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tokens: &app::ui::theme::ThemeTokens,
) {
    let alpha = state.sculpt_settings.alpha;
    let (icon, label) = match alpha {
        BrushAlphaTexture::None => ("NONE", "None"),
        BrushAlphaTexture::Tile => ("TILE", "Tile"),
        BrushAlphaTexture::Scales => ("SCAL", "Scales"),
        BrushAlphaTexture::Noise => ("NOIS", "Noise"),
        BrushAlphaTexture::Leather => ("LTHR", "Leather"),
        BrushAlphaTexture::ChippedStone => ("STNE", "Stone"),
        BrushAlphaTexture::Knurl => ("KNRL", "Knurl"),
        BrushAlphaTexture::Pores => ("PORE", "Pores"),
        BrushAlphaTexture::Bark => ("BARK", "Bark"),
        BrushAlphaTexture::HexGrid => ("HEXG", "HexGrid"),
    };

    tile_frame(tokens).show(ui, |ui| {
        ui.set_width(62.0);
        ui.vertical_centered(|ui| {
            ui.label(
                egui::RichText::new("ALPHA")
                    .size(9.0)
                    .strong()
                    .color(tokens.text_muted),
            );

            let resp = ui.add_sized(
                [58.0, 22.0],
                egui::Button::new(
                    egui::RichText::new(icon)
                        .size(11.0)
                        .strong()
                        .color(egui::Color32::from_rgb(220, 140, 255)),
                )
                .fill(tokens.widget_inactive),
            )
            .on_hover_text(format!("Alpha Texture: {}\nClick to cycle procedural surface alphas (Leather, Stone, Knurl, Pores).", label));

            if resp.clicked() {
                state.sculpt_settings.alpha = match alpha {
                    BrushAlphaTexture::None => BrushAlphaTexture::Leather,
                    BrushAlphaTexture::Leather => BrushAlphaTexture::ChippedStone,
                    BrushAlphaTexture::ChippedStone => BrushAlphaTexture::Knurl,
                    BrushAlphaTexture::Knurl => BrushAlphaTexture::Pores,
                    BrushAlphaTexture::Pores => BrushAlphaTexture::Noise,
                    BrushAlphaTexture::Noise => BrushAlphaTexture::Scales,
                    BrushAlphaTexture::Scales => BrushAlphaTexture::Bark,
                    BrushAlphaTexture::Bark => BrushAlphaTexture::HexGrid,
                    BrushAlphaTexture::HexGrid => BrushAlphaTexture::None,
                    _ => BrushAlphaTexture::None,
                };
            }

            ui.label(
                egui::RichText::new(label)
                    .size(9.5)
                    .color(tokens.text_primary),
            );
        });
    });
}

fn render_matcap_tile(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tokens: &app::ui::theme::ThemeTokens,
) {
    let shading = state.viewport_shading;
    let (icon, label, col) = match shading {
        ViewportShadingMode::MatCapClay => ("CLAY", "Clay", egui::Color32::from_rgb(210, 130, 80)),
        ViewportShadingMode::MatCapRedWax => {
            ("WAX", "Red Wax", egui::Color32::from_rgb(215, 60, 60))
        }
        ViewportShadingMode::MatCapChrome => {
            ("CHRM", "Chrome", egui::Color32::from_rgb(220, 225, 240))
        }
        ViewportShadingMode::NormalInspection => {
            ("NORM", "Normal", egui::Color32::from_rgb(80, 200, 180))
        }
        _ => ("STD", "Studio", egui::Color32::from_rgb(180, 180, 190)),
    };

    tile_frame(tokens).show(ui, |ui| {
        ui.set_width(62.0);
        ui.vertical_centered(|ui| {
            ui.label(
                egui::RichText::new("MATCAP")
                    .size(9.0)
                    .strong()
                    .color(tokens.text_muted),
            );

            let resp = ui.add_sized(
                [58.0, 22.0],
                egui::Button::new(
                    egui::RichText::new(icon)
                        .size(11.0)
                        .strong()
                        .color(col),
                )
                .fill(tokens.widget_inactive),
            )
            .on_hover_text(format!("MatCap LookDev: {}\nClick to cycle studio MatCaps (Clay, Red Wax, Chrome, Normals).", label));

            if resp.clicked() {
                state.viewport_shading = match shading {
                    ViewportShadingMode::MatCapClay => ViewportShadingMode::MatCapRedWax,
                    ViewportShadingMode::MatCapRedWax => ViewportShadingMode::MatCapChrome,
                    ViewportShadingMode::MatCapChrome => ViewportShadingMode::NormalInspection,
                    ViewportShadingMode::NormalInspection => ViewportShadingMode::Studio,
                    _ => ViewportShadingMode::MatCapClay,
                };
            }

            ui.label(
                egui::RichText::new(label)
                    .size(9.5)
                    .color(tokens.text_primary),
            );
        });
    });
}

fn render_stencil_tile(
    ui: &mut egui::Ui,
    state: &mut AppState,
    tokens: &app::ui::theme::ThemeTokens,
) {
    let is_active = state.sculpt_stencil_enabled;
    let (icon, label, col) = if is_active {
        ("🎯 ON", "Active", egui::Color32::from_rgb(255, 140, 70))
    } else {
        ("🎯 OFF", "Disabled", egui::Color32::from_rgb(140, 150, 165))
    };

    tile_frame(tokens).show(ui, |ui| {
        ui.set_width(62.0);
        ui.vertical_centered(|ui| {
            ui.label(
                egui::RichText::new("STENCIL")
                    .size(9.0)
                    .strong()
                    .color(tokens.text_muted),
            );

            let resp = ui.add_sized(
                [58.0, 22.0],
                egui::Button::new(
                    egui::RichText::new(icon)
                        .size(10.0)
                        .strong()
                        .color(col),
                )
                .fill(tokens.widget_inactive),
            )
            .on_hover_text("Screen-Space Stencil Projection (Shift+S)\nClick to toggle viewport stencil mask.");

            if resp.clicked() {
                state.sculpt_stencil_enabled = !state.sculpt_stencil_enabled;
            }

            ui.label(
                egui::RichText::new(label)
                    .size(9.5)
                    .color(tokens.text_primary),
            );
        });
    });
}
