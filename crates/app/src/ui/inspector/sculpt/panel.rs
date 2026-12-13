use crate::ui::actions::UiActions;
use geo_kernel::{
    BrushDynamics,
    DyntopoSettings, FaceSetRegistry, RadialSymmetry, SculptBrush,
    SculptLayerStack, SculptSettings, StrokeMode,
};
use render_viewport::ViewportShadingMode;

use super::layers_and_symmetry::draw_layers_and_symmetry;

#[allow(dead_code)]
pub fn draw_sculpt_tools(
    ui: &mut egui::Ui,
    sculpt_settings: &mut SculptSettings,
    dyntopo: &mut DyntopoSettings,
    sym_x: &mut bool,
    sym_y: &mut bool,
    sym_z: &mut bool,
    sculpt_layers: &mut SculptLayerStack,
    face_sets: &mut FaceSetRegistry,
    radial_sym: &mut RadialSymmetry,
    stroke_mode: &mut StrokeMode,
    voxel_size: &mut f32,
    retopo_quads: &mut usize,
    decimate_ratio: &mut f32,
    viewport_shading: &mut ViewportShadingMode,
    bake_dialog_open: &mut bool,
    brush_dynamics: &mut BrushDynamics,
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

    // Studio LookDev & MatCap Switcher
    ui.horizontal_wrapped(|ui| {
        ui.label(egui::RichText::new("LookDev:").small().strong());
        ui.selectable_value(viewport_shading, ViewportShadingMode::MatCapClay, "Clay");
        ui.selectable_value(
            viewport_shading,
            ViewportShadingMode::MatCapRedWax,
            "Red Wax",
        );
        ui.selectable_value(
            viewport_shading,
            ViewportShadingMode::MatCapChrome,
            "Chrome",
        );
        ui.selectable_value(
            viewport_shading,
            ViewportShadingMode::NormalInspection,
            "Normal",
        );
        ui.selectable_value(viewport_shading, ViewportShadingMode::Studio, "Studio");
        if ui
            .selectable_label(
                *viewport_shading == ViewportShadingMode::MatCapCustom,
                "Custom...",
            )
            .on_hover_text("Load spherical MatCap PNG/JPG image")
            .clicked()
        {
            actions.trigger_load_custom_matcap = true;
        }
    });
    ui.add_space(2.0);

    // Stroke Mode Selector
    ui.horizontal_wrapped(|ui| {
        ui.label(egui::RichText::new("Stroke:").small().strong());
        ui.selectable_value(stroke_mode, StrokeMode::Dots, "Dots")
            .on_hover_text("Continuous stroke deposition along cursor track");
        ui.selectable_value(stroke_mode, StrokeMode::DragRect, "DragRect")
            .on_hover_text("Click and drag to scale/rotate an alpha or detail stamp");
        ui.selectable_value(stroke_mode, StrokeMode::DragDot, "DragDot")
            .on_hover_text("Drag a single stamp to exact position before placing");
        ui.selectable_value(stroke_mode, StrokeMode::Airbrush, "Airbrush")
            .on_hover_text("Accumulates deformation continuously at cursor position");
    });
    ui.add_space(2.0);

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
    ui.add(
        egui::Slider::new(&mut sculpt_settings.auto_smooth, 0.0..=1.0)
            .text("Auto-Smooth"),
    )
    .on_hover_text("Post-stroke Laplacian smoothing blend factor");
    ui.add(
        egui::Slider::new(&mut sculpt_settings.stroke_spacing, 0.05..=1.0)
            .text("Spacing"),
    )
    .on_hover_text("Dab spacing along drag strokes as a fraction of radius");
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

    // Auto-Retopology & Remeshing Panel (Pillar VII & Voxel Fusion)
    ui.collapsing("Auto-Retopology & Remesh", |ui| {
        ui.label(
            egui::RichText::new("Voxel Remeshing (DynaMesh Fusion)")
                .small()
                .strong(),
        );
        ui.horizontal(|ui| {
            ui.label("Voxel Size:");
            ui.add(
                egui::DragValue::new(voxel_size)
                    .speed(0.01)
                    .range(0.01..=1.0),
            );
            if ui
                .button("Remesh (Ctrl+R)")
                .on_hover_text("Unions and remeshes into uniform manifold geometry")
                .clicked()
            {
                actions.trigger_voxel_remesh = Some(*voxel_size);
            }
        });

        ui.separator();
        ui.label(
            egui::RichText::new("QuadriFlow 4-RoSy Retopology")
                .small()
                .strong(),
        );
        ui.horizontal(|ui| {
            ui.label("Target Quads:");
            ui.add(egui::Slider::new(retopo_quads, 500..=20000).logarithmic(true));
            if ui
                .button("Run Quad Retopo")
                .on_hover_text("Synthesizes clean production all-quad edge loops")
                .clicked()
            {
                actions.trigger_quadriflow_retopo = Some(*retopo_quads);
            }
        });

        ui.separator();
        ui.label(egui::RichText::new("Fast QEM Decimation").small().strong());
        ui.horizontal(|ui| {
            ui.label("Ratio:");
            ui.add(egui::Slider::new(decimate_ratio, 0.05..=0.95));
            if ui
                .button("Decimate")
                .on_hover_text("Reduces polygon count while preserving silhouette")
                .clicked()
            {
                actions.trigger_decimate_mesh = Some(*decimate_ratio);
            }
        });
    });

    // Production Map Baking Panel (Pillar VIII)
    ui.collapsing("Production Map Baking", |ui| {
        ui.label("Bake high-density sculpt details to low-poly UV maps:");
        ui.horizontal(|ui| {
            if ui
                .button("Open Texture Baker Dialog...")
                .on_hover_text(
                    "Bake MikkTSpace Tangent Normal, Curvature, AO, and 32-bit Height maps",
                )
                .clicked()
            {
                *bake_dialog_open = true;
            }
        });
    });


    draw_layers_and_symmetry(
        ui,
        sculpt_settings,
        dyntopo,
        sym_x,
        sym_y,
        sym_z,
        sculpt_layers,
        face_sets,
        radial_sym,
        brush_dynamics,
    );
}
