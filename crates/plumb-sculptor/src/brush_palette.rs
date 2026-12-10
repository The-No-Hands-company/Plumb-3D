//! Categorized Sculptor Brush Palette & 1-Click Workflow Presets.

use app::state::AppState;
use geo_kernel::{BrushAlphaTexture, BrushFalloff, SculptBrush};

#[derive(Clone, Copy)]
pub struct BrushEntry {
    pub brush: SculptBrush,
    pub label: &'static str,
}

pub const CLAY_FORM_BRUSHES: &[BrushEntry] = &[
    BrushEntry { brush: SculptBrush::Draw, label: "Draw" },
    BrushEntry { brush: SculptBrush::Clay, label: "Clay" },
    BrushEntry { brush: SculptBrush::ClayBuildup, label: "Buildup" },
    BrushEntry { brush: SculptBrush::ClayStrips, label: "Strips" },
    BrushEntry { brush: SculptBrush::Layer, label: "Layer" },
    BrushEntry { brush: SculptBrush::Blob, label: "Blob" },
    BrushEntry { brush: SculptBrush::Inflate, label: "Inflate" },
    BrushEntry { brush: SculptBrush::Spherize, label: "Spherize" },
    BrushEntry { brush: SculptBrush::Magnet, label: "Magnet" },
];

pub const CREASE_HARD_BRUSHES: &[BrushEntry] = &[
    BrushEntry { brush: SculptBrush::DrawSharp, label: "DrawSharp" },
    BrushEntry { brush: SculptBrush::Crease, label: "Crease" },
    BrushEntry { brush: SculptBrush::Chisel, label: "Chisel" },
    BrushEntry { brush: SculptBrush::Ridge, label: "Ridge" },
    BrushEntry { brush: SculptBrush::Flatten, label: "Flatten" },
    BrushEntry { brush: SculptBrush::Scrape, label: "Scrape" },
    BrushEntry { brush: SculptBrush::MultiPlaneScrape, label: "MultiScrape" },
    BrushEntry { brush: SculptBrush::TrimDynamic, label: "TrimDyn" },
    BrushEntry { brush: SculptBrush::TrimFlat, label: "TrimFlat" },
    BrushEntry { brush: SculptBrush::PlanarFacet, label: "Planar" },
    BrushEntry { brush: SculptBrush::Chamfer, label: "Chamfer" },
    BrushEntry { brush: SculptBrush::Terrace, label: "Terrace" },
    BrushEntry { brush: SculptBrush::Trench, label: "Trench" },
    BrushEntry { brush: SculptBrush::Polish, label: "Polish" },
];

pub const DETAIL_ORGANIC_BRUSHES: &[BrushEntry] = &[
    BrushEntry { brush: SculptBrush::Smooth, label: "Smooth" },
    BrushEntry { brush: SculptBrush::Fairing, label: "Fairing" },
    BrushEntry { brush: SculptBrush::SlideRelax, label: "Relax" },
    BrushEntry { brush: SculptBrush::Fill, label: "Fill" },
    BrushEntry { brush: SculptBrush::Peaks, label: "Peaks" },
    BrushEntry { brush: SculptBrush::Crumple, label: "Crumple" },
    BrushEntry { brush: SculptBrush::DisplaceNoise, label: "Noise" },
    BrushEntry { brush: SculptBrush::Wave, label: "Wave" },
    BrushEntry { brush: SculptBrush::Rake, label: "Rake" },
    BrushEntry { brush: SculptBrush::Scales, label: "Scales" },
    BrushEntry { brush: SculptBrush::Pore, label: "Pore" },
    BrushEntry { brush: SculptBrush::Cloth, label: "Cloth" },
    BrushEntry { brush: SculptBrush::VdmStamp, label: "VDM" },
];

pub const DEFORM_MASK_BRUSHES: &[BrushEntry] = &[
    BrushEntry { brush: SculptBrush::Grab, label: "Grab" },
    BrushEntry { brush: SculptBrush::ElasticMove, label: "Elastic" },
    BrushEntry { brush: SculptBrush::SnakeHook, label: "Snake" },
    BrushEntry { brush: SculptBrush::Nudge, label: "Nudge" },
    BrushEntry { brush: SculptBrush::Thumb, label: "Thumb" },
    BrushEntry { brush: SculptBrush::Twist, label: "Twist" },
    BrushEntry { brush: SculptBrush::Vortex, label: "Vortex" },
    BrushEntry { brush: SculptBrush::Pinch, label: "Pinch" },
    BrushEntry { brush: SculptBrush::Mask, label: "Mask" },
    BrushEntry { brush: SculptBrush::GradientMask, label: "GradMask" },
    BrushEntry { brush: SculptBrush::FloodFillMask, label: "FloodMask" },
];

/// Draws 1-click workflow presets + categorized brush sections in the Sculpt Studio panel.
pub fn draw_brush_palette(state: &mut AppState, ui: &mut egui::Ui) {
    ui.label(egui::RichText::new("Workflow Presets").small().strong());
    ui.horizontal_wrapped(|ui| {
        if ui.small_button("Blockout").clicked() {
            state.sculpt_settings.brush = SculptBrush::ClayBuildup;
            state.sculpt_settings.radius = 0.65;
            state.sculpt_settings.strength = 0.55;
            state.sculpt_settings.falloff = BrushFalloff::Smooth;
            state.sculpt_settings.alpha = BrushAlphaTexture::None;
        }
        if ui.small_button("Hard Trim").clicked() {
            state.sculpt_settings.brush = SculptBrush::PlanarFacet;
            state.sculpt_settings.radius = 0.5;
            state.sculpt_settings.strength = 0.7;
            state.sculpt_settings.falloff = BrushFalloff::Constant;
            state.sculpt_settings.alpha = BrushAlphaTexture::None;
        }
        if ui.small_button("Skin Pores").clicked() {
            state.sculpt_settings.brush = SculptBrush::Pore;
            state.sculpt_settings.radius = 0.35;
            state.sculpt_settings.strength = 0.4;
            state.sculpt_settings.falloff = BrushFalloff::Gaussian;
            state.sculpt_settings.alpha = BrushAlphaTexture::Pores;
        }
        if ui.small_button("Dragon Scales").clicked() {
            state.sculpt_settings.brush = SculptBrush::Scales;
            state.sculpt_settings.radius = 0.45;
            state.sculpt_settings.strength = 0.6;
            state.sculpt_settings.falloff = BrushFalloff::Spherical;
            state.sculpt_settings.alpha = BrushAlphaTexture::None;
        }
    });
    ui.separator();

    for (title, default_open, entries) in [
        ("Clay & Form", true, CLAY_FORM_BRUSHES),
        ("Crease & Hard-Surface", false, CREASE_HARD_BRUSHES),
        ("Detail & Organic", false, DETAIL_ORGANIC_BRUSHES),
        ("Deform & Mask", false, DEFORM_MASK_BRUSHES),
    ] {
        egui::CollapsingHeader::new(title)
            .default_open(default_open)
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for entry in entries {
                        ui.selectable_value(&mut state.sculpt_settings.brush, entry.brush, entry.label);
                    }
                });
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_brushes_present_in_palette() {
        let total = CLAY_FORM_BRUSHES.len()
            + CREASE_HARD_BRUSHES.len()
            + DETAIL_ORGANIC_BRUSHES.len()
            + DEFORM_MASK_BRUSHES.len();
        assert_eq!(total, 47);
    }
}
