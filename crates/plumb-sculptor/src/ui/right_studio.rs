use geo_kernel::{BrushAlphaTexture, BrushFalloff, DyntopoMode};
use graph_engine::NodeData;
use render_viewport::ViewportShadingMode;

use app::state::AppState;
use app::ui::actions::UiActions;

use super::top_bar::reset_sculpt_canvas;


pub(super) fn draw_sculptor_right_studio(state: &mut AppState, actions: &mut UiActions) {
    if !state.show_inspector {
        return;
    }
    let ctx = state.egui_ctx.clone();
    egui::SidePanel::right("sculptor_studio_panel")
        .resizable(true)
        .default_width(270.0)
        .min_width(240.0)
        .show(&ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Sculpt Studio");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button(">").clicked() {
                        state.show_inspector = false;
                    }
                });
            });
            ui.horizontal_wrapped(|ui| {
                for (idx, lbl) in [
                    (0, "Brush"),
                    (1, "Stroke"),
                    (2, "DynTopo"),
                    (3, "Layers"),
                    (4, "Mask/Paint"),
                    (5, "Clay"),
                ] {
                    if ui.selectable_label(state.outliner_tab == idx, lbl).clicked() {
                        state.outliner_tab = idx;
                    }
                }
            });
            ui.separator();

            egui::ScrollArea::vertical().show(ui, |ui| match state.outliner_tab {
                0 => draw_tab_brush(state, ui),
                1 => draw_tab_alpha_stroke(state, ui),
                2 => draw_tab_dyntopo(state, actions, ui),
                3 => crate::studio_tabs::draw_tab_layers_morph(state, ui),
                4 => crate::studio_tabs::draw_tab_mask_paint(state, ui),
                _ => draw_tab_clay(state, ui),
            });
        });
}

fn draw_tab_brush(state: &mut AppState, ui: &mut egui::Ui) {
    ui.label(egui::RichText::new(format!("Active: {:?}", state.sculpt_settings.brush)).strong());
    crate::brush_palette::draw_brush_palette(state, ui);
    if state.sculpt_settings.brush == geo_kernel::SculptBrush::VdmStamp {
        ui.separator();
        ui.label(egui::RichText::new("VDM Stamp Preset").strong());
        ui.horizontal_wrapped(|ui| {
            for (preset, lbl) in [
                (geo_kernel::VdmPreset::Horn, "Horn"),
                (geo_kernel::VdmPreset::Scale, "Scale"),
                (geo_kernel::VdmPreset::Ear, "Ear"),
                (geo_kernel::VdmPreset::Crater, "Crater"),
            ] {
                ui.selectable_value(&mut state.active_vdm_preset, preset, lbl);
            }
        });
    }
    ui.separator();
    ui.add(
        egui::Slider::new(&mut state.sculpt_settings.radius, 0.05..=3.0)
            .text("Radius")
            .logarithmic(true),
    );
    ui.add(
        egui::Slider::new(&mut state.sculpt_settings.strength, 0.01..=1.5)
            .text("Strength")
            .logarithmic(true),
    );
    ui.add(egui::Slider::new(&mut state.sculpt_settings.auto_smooth, 0.0..=1.0).text("Auto-Smooth"));
    ui.add(egui::Slider::new(&mut state.sculpt_settings.stroke_spacing, 0.05..=1.0).text("Spacing"));
    ui.checkbox(&mut state.sculpt_settings.invert, "Invert Stroke (Ctrl)");
    ui.separator();
    ui.label(egui::RichText::new("Falloff Curve").strong());
    ui.horizontal_wrapped(|ui| {
        for (f, lbl) in [
            (BrushFalloff::Smooth, "Smooth"),
            (BrushFalloff::Spherical, "Spherical"),
            (BrushFalloff::Linear, "Linear"),
            (BrushFalloff::Sharp, "Sharp"),
            (BrushFalloff::Constant, "Constant"),
            (BrushFalloff::Gaussian, "Gaussian"),
            (BrushFalloff::Root, "Root"),
        ] {
            ui.selectable_value(&mut state.sculpt_settings.falloff, f, lbl);
        }
    });
    ui.separator();
    ui.label(egui::RichText::new("Automasking").strong());
    ui.checkbox(&mut state.sculpt_settings.automask_backface, "Backface Automasking");
    ui.checkbox(&mut state.sculpt_settings.automask_cavity, "Cavity Automasking");
}

fn draw_tab_alpha_stroke(state: &mut AppState, ui: &mut egui::Ui) {
    ui.label(egui::RichText::new("Procedural Alpha").strong());
    ui.horizontal_wrapped(|ui| {
        for (a, lbl) in [
            (BrushAlphaTexture::None, "None"),
            (BrushAlphaTexture::Tile, "Tile"),
            (BrushAlphaTexture::Scales, "Scales"),
            (BrushAlphaTexture::Noise, "Noise"),
            (BrushAlphaTexture::Leather, "Leather"),
            (BrushAlphaTexture::ChippedStone, "Stone"),
            (BrushAlphaTexture::Knurl, "Knurl"),
            (BrushAlphaTexture::Pores, "Pores"),
            (BrushAlphaTexture::Bark, "Bark"),
            (BrushAlphaTexture::HexGrid, "HexGrid"),
        ] {
            ui.selectable_value(&mut state.sculpt_settings.alpha, a, lbl);
        }
    });
    ui.separator();
    ui.label(egui::RichText::new("LazyMouse Stabilizer").strong());
    ui.checkbox(&mut state.sculpt_lazy_mouse.enabled, "Enable LazyMouse (Shift+L)");
    ui.add(egui::Slider::new(&mut state.sculpt_lazy_mouse.radius, 0.05..=1.0).text("Leash"));
    ui.add(
        egui::Slider::new(&mut state.sculpt_lazy_mouse.elasticity, 0.05..=1.0).text("Elasticity"),
    );
    ui.separator();
    ui.label(egui::RichText::new("Radial Symmetry").strong());
    ui.checkbox(&mut state.radial_symmetry.enabled, "Enable Radial");
    ui.add(egui::Slider::new(&mut state.radial_symmetry.count, 2..=32).text("Segments"));
    ui.separator();
    ui.checkbox(&mut state.sculpt_stencil_enabled, "Screen-Space Stencil (Shift+S)");
}

fn draw_tab_dyntopo(state: &mut AppState, actions: &mut UiActions, ui: &mut egui::Ui) {
    ui.label(egui::RichText::new("Live VDB Volumetric Clay (Sparse SDF)").strong());
    ui.checkbox(&mut state.vdb_sculpt_enabled, "Enable VDB Volumetric Clay");
    ui.add(egui::Slider::new(&mut state.vdb_voxel_size, 0.04..=0.25).text("VDB Voxel Size"));
    if ui.button("Rebuild VDB Grid").clicked() {
        state.vdb_sculpt_grids.clear();
        state.set_status_message("VDB grid cache cleared — next stroke rebuilds from clay.");
    }
    crate::vdb_studio::draw_vdb_studio(state, ui);
    ui.separator();
    ui.label(egui::RichText::new("Live Dynamic Topology").strong());
    ui.checkbox(&mut state.dyntopo.enabled, "Enable DynTopo");
    ui.add(egui::Slider::new(&mut state.dyntopo.detail_size, 0.02..=0.5).text("Detail Size"));
    ui.add(egui::Slider::new(&mut state.dyntopo.collapse_ratio, 0.1..=0.8).text("Collapse"));
    ui.horizontal_wrapped(|ui| {
        ui.selectable_value(&mut state.dyntopo.mode, DyntopoMode::SubdivideCollapse, "Sub+Col");
        ui.selectable_value(&mut state.dyntopo.mode, DyntopoMode::SubdivideOnly, "Subdivide");
        ui.selectable_value(&mut state.dyntopo.mode, DyntopoMode::CollapseOnly, "Collapse");
    });
    ui.separator();
    ui.label(egui::RichText::new("Voxel Remesh (DynaMesh)").strong());
    ui.add(egui::Slider::new(&mut state.voxel_remesh_resolution, 8u32..=64).text("Resolution"));
    if ui.button("Remesh Clay").clicked() {
        let voxel_size = (2.0 / state.voxel_remesh_resolution.max(1) as f32).clamp(0.02, 0.5);
        actions.trigger_voxel_remesh = Some(voxel_size);
    }
    crate::studio_tabs::draw_topology_tools(state, ui);
    ui.separator();
    ui.label(egui::RichText::new("Masking").strong());
    ui.horizontal(|ui| {
        if ui.button("Invert Mask").clicked() {
            if let Some(id) = state.selected_node {
                if let Some(NodeData::Mesh { base_mesh, .. }) =
                    state.scene.nodes.get_mut(id).map(|n| &mut n.data)
                {
                    base_mesh.invert_sculpt_mask();
                    state.scene.mark_dirty(id);
                }
            }
        }
        if ui.button("Clear Mask").clicked() {
            if let Some(id) = state.selected_node {
                if let Some(NodeData::Mesh { base_mesh, .. }) =
                    state.scene.nodes.get_mut(id).map(|n| &mut n.data)
                {
                    base_mesh.clear_sculpt_mask();
                    state.scene.mark_dirty(id);
                }
            }
        }
    });
}

fn draw_tab_clay(state: &mut AppState, ui: &mut egui::Ui) {
    ui.label(egui::RichText::new("Clay & MatCap Shading").strong());
    for (mode, lbl) in [
        (ViewportShadingMode::MatCapClay, "Terracotta Clay"),
        (ViewportShadingMode::MatCapRedWax, "ZBrush Red Wax"),
        (ViewportShadingMode::MatCapChrome, "Sculpt Chrome"),
        (ViewportShadingMode::Studio, "Studio Clay"),
        (ViewportShadingMode::Pbr, "PBR Lit"),
    ] {
        ui.selectable_value(&mut state.viewport_shading, mode, lbl);
    }
    ui.separator();
    ui.checkbox(&mut state.show_wireframe, "Optional Wireframe Overlay");
    ui.separator();
    ui.label(egui::RichText::new("Standard Sculpt Primitives").strong());
    if ui.button("Reset to Clay Sphere").clicked() {
        reset_sculpt_canvas(state, false);
    }
    if ui.button("Reset to Plumb Bob").clicked() {
        reset_sculpt_canvas(state, true);
    }
    crate::subtools::draw_subtools_panel(state, ui);
}

