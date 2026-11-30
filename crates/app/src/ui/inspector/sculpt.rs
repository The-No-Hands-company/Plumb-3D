use crate::ui::actions::UiActions;
use geo_kernel::{
    BrushAlphaTexture, BrushFalloff, DyntopoMode, DyntopoSettings, SculptBrush, SculptSettings,
};

#[allow(dead_code)]
pub fn draw_sculpt_tools(
    ui: &mut egui::Ui,
    sculpt_settings: &mut SculptSettings,
    dyntopo: &mut DyntopoSettings,
    sym_x: &mut bool,
    sym_y: &mut bool,
    sym_z: &mut bool,
    actions: &mut UiActions,
) {
    ui.heading("Sculpt Brushes (Digital Clay)");
    ui.label(
        egui::RichText::new("Generation 2: Digital Sculpting & Organic Modeling Studio")
            .small()
            .italics()
            .color(egui::Color32::from_rgb(140, 180, 240)),
    );
    ui.add_space(4.0);

    // Primary Brush Grid with informative tooltips
    ui.label(egui::RichText::new("Clay & Form Brushes").small().strong());
    ui.horizontal_wrapped(|ui| {
        let b = sculpt_settings.brush;
        if ui
            .selectable_label(b == SculptBrush::Draw, "Draw")
            .on_hover_text("Displaces vertices outward along surface normals")
            .clicked()
        {
            sculpt_settings.brush = SculptBrush::Draw;
        }
        if ui
            .selectable_label(b == SculptBrush::Clay, "Clay")
            .on_hover_text("Builds up volume clamped to an offset plane like physical clay")
            .clicked()
        {
            sculpt_settings.brush = SculptBrush::Clay;
        }
        if ui
            .selectable_label(b == SculptBrush::ClayBuildup, "Clay Buildup")
            .on_hover_text(
                "Layered clay buildup with sharp rectangular chisel borders (ZBrush ClayBuildup)",
            )
            .clicked()
        {
            sculpt_settings.brush = SculptBrush::ClayBuildup;
        }
        if ui
            .selectable_label(b == SculptBrush::Inflate, "Inflate")
            .on_hover_text("Expands surface uniformly along normal direction")
            .clicked()
        {
            sculpt_settings.brush = SculptBrush::Inflate;
        }
    });

    ui.label(
        egui::RichText::new("Hard Surface & Polish")
            .small()
            .strong(),
    );
    ui.horizontal_wrapped(|ui| {
        let b = sculpt_settings.brush;
        if ui
            .selectable_label(b == SculptBrush::Flatten, "Flatten")
            .on_hover_text("Projects vertices toward average tangent plane")
            .clicked()
        {
            sculpt_settings.brush = SculptBrush::Flatten;
        }
        if ui
            .selectable_label(b == SculptBrush::Scrape, "Scrape")
            .on_hover_text("Aggressively planes off surface peaks toward an angular facet")
            .clicked()
        {
            sculpt_settings.brush = SculptBrush::Scrape;
        }
        if ui
            .selectable_label(b == SculptBrush::Polish, "Polish")
            .on_hover_text("Bilateral surface smoothing preserving feature edges")
            .clicked()
        {
            sculpt_settings.brush = SculptBrush::Polish;
        }
    });

    ui.label(
        egui::RichText::new("Detail, Deform & Cloth")
            .small()
            .strong(),
    );
    ui.horizontal_wrapped(|ui| {
        let b = sculpt_settings.brush;
        if ui
            .selectable_label(b == SculptBrush::Smooth, "Smooth")
            .on_hover_text("Relaxes surface tension and smooths high frequencies (Shift)")
            .clicked()
        {
            sculpt_settings.brush = SculptBrush::Smooth;
        }
        if ui
            .selectable_label(b == SculptBrush::Grab, "Grab")
            .on_hover_text("Translates vertices within radius along stroke motion")
            .clicked()
        {
            sculpt_settings.brush = SculptBrush::Grab;
        }
        if ui
            .selectable_label(b == SculptBrush::Pinch, "Pinch")
            .on_hover_text("Contracts vertices toward brush center")
            .clicked()
        {
            sculpt_settings.brush = SculptBrush::Pinch;
        }
        if ui
            .selectable_label(b == SculptBrush::Crease, "Crease")
            .on_hover_text("Pinches and sharpens valleys and folds")
            .clicked()
        {
            sculpt_settings.brush = SculptBrush::Crease;
        }
        if ui
            .selectable_label(b == SculptBrush::SnakeHook, "Snake")
            .on_hover_text("Pulls geometry along cursor motion, dynamically extruding forms")
            .clicked()
        {
            sculpt_settings.brush = SculptBrush::SnakeHook;
        }
        if ui
            .selectable_label(b == SculptBrush::Cloth, "Cloth")
            .on_hover_text("Simulates localized cloth wrinkles and compression folds")
            .clicked()
        {
            sculpt_settings.brush = SculptBrush::Cloth;
        }
        if ui
            .selectable_label(b == SculptBrush::Mask, "Mask (M)")
            .on_hover_text("Paints an immutable mask pinning vertices from deformation")
            .clicked()
        {
            sculpt_settings.brush = SculptBrush::Mask;
        }
    });

    ui.horizontal(|ui| {
        if ui
            .button("Invert Mask (Ctrl+I)")
            .on_hover_text("Inverts the current mask selection")
            .clicked()
        {
            actions.trigger_invert_sculpt_mask = true;
        }
        if ui
            .button("Clear Mask (Alt+M)")
            .on_hover_text("Unmasks all vertices on the mesh")
            .clicked()
        {
            actions.trigger_clear_sculpt_mask = true;
        }
        if ui
            .button("Smooth Mask")
            .on_hover_text("Blurs and softens mask boundaries")
            .clicked()
        {
            actions.trigger_smooth_sculpt_mask = true;
        }
    });

    ui.add_space(2.0);
    ui.add(
        egui::Slider::new(&mut sculpt_settings.radius, 0.05..=3.0)
            .text("Radius")
            .logarithmic(true),
    );
    ui.add(
        egui::Slider::new(&mut sculpt_settings.strength, 0.01..=1.5)
            .text("Strength")
            .logarithmic(true),
    );
    ui.checkbox(&mut sculpt_settings.invert, "Invert Stroke (Ctrl)");

    // Precision Automasking Controls
    ui.collapsing("Precision Automasking", |ui| {
        ui.checkbox(
            &mut sculpt_settings.automask_backface,
            "Backface Automasking",
        )
        .on_hover_text("Ignores back-facing surfaces to prevent distorting thin geometry (ZBrush BackfaceMask)");
        ui.checkbox(&mut sculpt_settings.automask_cavity, "Cavity Automasking")
            .on_hover_text("Damps deformation in deep crevices and concavities");
    });

    egui::ComboBox::from_label("Falloff")
        .selected_text(format!("{:?}", sculpt_settings.falloff))
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut sculpt_settings.falloff, BrushFalloff::Smooth, "Smooth");
            ui.selectable_value(
                &mut sculpt_settings.falloff,
                BrushFalloff::Spherical,
                "Spherical",
            );
            ui.selectable_value(&mut sculpt_settings.falloff, BrushFalloff::Linear, "Linear");
            ui.selectable_value(&mut sculpt_settings.falloff, BrushFalloff::Sharp, "Sharp");
        });

    egui::ComboBox::from_label("Alpha Texture")
        .selected_text(format!("{:?}", sculpt_settings.alpha))
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut sculpt_settings.alpha, BrushAlphaTexture::None, "None");
            ui.selectable_value(
                &mut sculpt_settings.alpha,
                BrushAlphaTexture::Tile,
                "Tile / Grid",
            );
            ui.selectable_value(
                &mut sculpt_settings.alpha,
                BrushAlphaTexture::Scales,
                "Scales / Cells",
            );
            ui.selectable_value(
                &mut sculpt_settings.alpha,
                BrushAlphaTexture::Noise,
                "Micro Noise",
            );
        });

    ui.horizontal(|ui| {
        ui.label("Symmetry:");
        ui.toggle_value(sym_x, "X");
        ui.toggle_value(sym_y, "Y");
        ui.toggle_value(sym_z, "Z");
    });

    ui.separator();

    // Dynamic Topology (DynTopo) Section
    ui.collapsing("Dynamic Topology (DynTopo)", |ui| {
        ui.checkbox(&mut dyntopo.enabled, "Enable Live DynTopo");
        if dyntopo.enabled {
            ui.horizontal(|ui| {
                ui.label("Detail Size:");
                ui.add(
                    egui::DragValue::new(&mut dyntopo.detail_size)
                        .speed(0.01)
                        .range(0.01..=2.0),
                );
            });
            ui.horizontal(|ui| {
                ui.label("Refine Mode:");
                ui.selectable_value(
                    &mut dyntopo.mode,
                    DyntopoMode::SubdivideCollapse,
                    "Subdivide & Collapse",
                );
                ui.selectable_value(
                    &mut dyntopo.mode,
                    DyntopoMode::SubdivideOnly,
                    "Subdivide Only",
                );
                ui.selectable_value(
                    &mut dyntopo.mode,
                    DyntopoMode::CollapseOnly,
                    "Collapse Only",
                );
            });
            ui.horizontal(|ui| {
                ui.label("Collapse Ratio:");
                ui.add(egui::Slider::new(&mut dyntopo.collapse_ratio, 0.1..=0.8));
            });
        }
    });

    ui.separator();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sculpt_inspector_defaults() {
        let sculpt_settings = SculptSettings::default();
        let dyntopo = DyntopoSettings::default();
        assert_eq!(sculpt_settings.brush, SculptBrush::Draw);
        assert_eq!(dyntopo.mode, DyntopoMode::SubdivideCollapse);
        assert!(dyntopo.detail_size > 0.0);
        assert!(!sculpt_settings.automask_backface);
        assert!(!sculpt_settings.automask_cavity);
    }

    #[test]
    fn test_new_v2_brushes_instantiation() {
        let mut s = SculptSettings::default();
        s.brush = SculptBrush::ClayBuildup;
        assert_eq!(s.brush, SculptBrush::ClayBuildup);
        s.brush = SculptBrush::Scrape;
        assert_eq!(s.brush, SculptBrush::Scrape);
        s.brush = SculptBrush::Polish;
        assert_eq!(s.brush, SculptBrush::Polish);
        s.brush = SculptBrush::Cloth;
        assert_eq!(s.brush, SculptBrush::Cloth);
    }
}
