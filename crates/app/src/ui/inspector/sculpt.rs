use crate::ui::actions::UiActions;
use geo_kernel::{
    AccumulateMode, Axis3D, BrushAlphaTexture, BrushDynamics, BrushFalloff, DyntopoMode,
    DyntopoSettings, FaceSetRegistry, RadialSymmetry, SculptBrush, SculptLayerBlendMode,
    SculptLayerStack, SculptSettings, StrokeMode,
};
use render_viewport::ViewportShadingMode;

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

    // Non-Destructive Sculpt Layers Panel
    ui.collapsing("Non-Destructive Sculpt Layers", |ui| {
        ui.horizontal(|ui| {
            if ui.button("+ Add Layer").clicked() {
                let count = sculpt_layers.len() + 1;
                sculpt_layers.add_layer(&format!("Layer {}", count));
            }
            if sculpt_layers.len() > 1 && ui.button("Flatten All").clicked() {
                sculpt_layers.flatten_all("Consolidated Base");
            }
        });

        let active_id = sculpt_layers.active_layer_id();
        let layers = sculpt_layers.layers_mut();
        if layers.is_empty() {
            ui.label(
                egui::RichText::new(
                    "No sculpt layers. Click + Add Layer to sculpt non-destructively.",
                )
                .small()
                .weak(),
            );
        } else {
            let mut remove_id = None;
            for layer in layers.iter_mut() {
                let is_active = Some(layer.id) == active_id;
                ui.horizontal(|ui| {
                    let mark = if is_active { "●" } else { "○" };
                    ui.label(format!("{} {}", mark, layer.name));
                    ui.toggle_value(&mut layer.is_muted, "M")
                        .on_hover_text("Mute layer");
                    ui.toggle_value(&mut layer.is_solo, "S")
                        .on_hover_text("Solo layer");
                    if ui.small_button("×").on_hover_text("Delete layer").clicked() {
                        remove_id = Some(layer.id);
                    }
                });
                ui.horizontal(|ui| {
                    ui.add(egui::Slider::new(&mut layer.opacity, 0.0..=2.0).text("Opacity"));
                    egui::ComboBox::from_id_salt(format!("blend_{}", layer.id))
                        .selected_text(format!("{:?}", layer.blend_mode))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut layer.blend_mode,
                                SculptLayerBlendMode::Additive,
                                "Additive",
                            );
                            ui.selectable_value(
                                &mut layer.blend_mode,
                                SculptLayerBlendMode::Subtractive,
                                "Subtractive",
                            );
                            ui.selectable_value(
                                &mut layer.blend_mode,
                                SculptLayerBlendMode::Multiply,
                                "Multiply",
                            );
                            ui.selectable_value(
                                &mut layer.blend_mode,
                                SculptLayerBlendMode::Replace,
                                "Replace",
                            );
                        });
                });
                ui.separator();
            }
            if let Some(id) = remove_id {
                sculpt_layers.remove_layer(id);
            }
        }
    });

    // Face Sets & Polygroups Panel
    ui.collapsing("Face Sets & Polygroups", |ui| {
        ui.horizontal(|ui| {
            if ui.button("+ New FaceSet").clicked() {
                let count = face_sets.sets.len() + 1;
                face_sets.create_set(&format!("FaceSet {}", count), None);
            }
            if ui.button("Show All").clicked() {
                face_sets.show_all();
            }
            if ui.button("Invert Vis").clicked() {
                face_sets.invert_visibility();
            }
        });

        if face_sets.sets.is_empty() {
            ui.label(
                egui::RichText::new(
                    "No FaceSets defined. Create sets to isolate sculpting regions.",
                )
                .small()
                .weak(),
            );
        } else {
            let active_set_id = face_sets.active_set_id;
            for set in &mut face_sets.sets {
                let is_active = Some(set.id) == active_set_id;
                ui.horizontal(|ui| {
                    let mark = if is_active { "★" } else { "☆" };
                    ui.label(format!("{} {}", mark, set.name));
                    ui.toggle_value(&mut set.is_visible, "Vis")
                        .on_hover_text("Toggle FaceSet visibility");
                    ui.toggle_value(&mut set.is_masked, "Lock")
                        .on_hover_text("Lock FaceSet from sculpting");
                });
            }
        }
    });

    // Falloff & Alpha Texture
    egui::ComboBox::from_label("Falloff")
        .selected_text(format!("{:?}", sculpt_settings.falloff))
        .show_ui(ui, |ui| {
            for (v, lbl) in [
                (BrushFalloff::Smooth, "Smooth"), (BrushFalloff::Spherical, "Spherical"),
                (BrushFalloff::Linear, "Linear"), (BrushFalloff::Sharp, "Sharp"),
                (BrushFalloff::Constant, "Constant"), (BrushFalloff::Gaussian, "Gaussian"),
                (BrushFalloff::Root, "Root"),
            ] {
                ui.selectable_value(&mut sculpt_settings.falloff, v, lbl);
            }
        });

    egui::ComboBox::from_label("Alpha Texture")
        .selected_text(format!("{:?}", sculpt_settings.alpha))
        .show_ui(ui, |ui| {
            for (v, lbl) in [
                (BrushAlphaTexture::None, "None"), (BrushAlphaTexture::Tile, "Tile / Grid"),
                (BrushAlphaTexture::Scales, "Scales"), (BrushAlphaTexture::Noise, "Micro Noise"),
                (BrushAlphaTexture::Leather, "Leather Grain"), (BrushAlphaTexture::ChippedStone, "Chipped Stone"),
                (BrushAlphaTexture::Knurl, "Knurling"), (BrushAlphaTexture::Pores, "Skin Pores"),
                (BrushAlphaTexture::Bark, "Bark Ridges"), (BrushAlphaTexture::HexGrid, "Hex Grid"),
            ] {
                ui.selectable_value(&mut sculpt_settings.alpha, v, lbl);
            }
        });

    // Symmetry Controls (Cartesian Mirror & Radial Symmetry)
    ui.collapsing("Symmetry & Radial Engine", |ui| {
        ui.horizontal(|ui| {
            ui.label("Mirror:");
            ui.toggle_value(sym_x, "X");
            ui.toggle_value(sym_y, "Y");
            ui.toggle_value(sym_z, "Z");
        });
        ui.separator();
        ui.checkbox(&mut radial_sym.enabled, "Enable Radial Symmetry");
        if radial_sym.enabled {
            ui.horizontal(|ui| {
                ui.label("Axis:");
                ui.selectable_value(&mut radial_sym.axis, Axis3D::X, "X");
                ui.selectable_value(&mut radial_sym.axis, Axis3D::Y, "Y");
                ui.selectable_value(&mut radial_sym.axis, Axis3D::Z, "Z");
            });
            ui.horizontal(|ui| {
                ui.label("Count:");
                ui.add(egui::Slider::new(&mut radial_sym.count, 2..=64).text("Points"));
            });
        }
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

    // Brush Stroke Dynamics Panel (v2.5.0)
    ui.collapsing("Brush Stroke Dynamics", |ui| {
        ui.horizontal(|ui| {
            ui.checkbox(&mut brush_dynamics.pressure_strength, "Pressure → Strength")
                .on_hover_text("Scale brush strength by stylus Force pressure");
            ui.checkbox(&mut brush_dynamics.pressure_radius, "Pressure → Radius")
                .on_hover_text("Scale brush radius by stylus Force pressure");
        });
        ui.checkbox(&mut brush_dynamics.velocity.enabled, "Velocity → Radius")
            .on_hover_text("Scale brush radius with stroke velocity for natural taper");
        if brush_dynamics.velocity.enabled {
            ui.add(
                egui::Slider::new(&mut brush_dynamics.velocity.max_scale, 1.0..=3.0)
                    .text("Max Scale"),
            );
        }
        ui.separator();
        ui.checkbox(&mut brush_dynamics.jitter.enabled, "Stroke Jitter")
            .on_hover_text("Add random positional scatter to each brush stamp");
        if brush_dynamics.jitter.enabled {
            ui.add(
                egui::Slider::new(&mut brush_dynamics.jitter.amount, 0.0..=0.5)
                    .text("Amount"),
            );
        }
        ui.separator();
        ui.add(
            egui::Slider::new(&mut brush_dynamics.spacing.fraction, 0.02..=1.0)
                .text("Spacing")
                .logarithmic(true),
        )
        .on_hover_text("Minimum arc-length distance between brush stamps (fraction of radius)");
        ui.separator();
        ui.add(egui::Slider::new(&mut brush_dynamics.fade.fade_in, 0.0..=0.3).text("Fade In"))
            .on_hover_text("Stroke start fade-in length (normalized)");
        ui.add(egui::Slider::new(&mut brush_dynamics.fade.fade_out, 0.0..=0.3).text("Fade Out"))
            .on_hover_text("Stroke end fade-out length (normalized)");
        ui.separator();
        ui.label(egui::RichText::new("Accumulation:").small().strong());
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut brush_dynamics.accumulate, AccumulateMode::Incremental, "Incremental");
            ui.selectable_value(&mut brush_dynamics.accumulate, AccumulateMode::Max, "Max");
            ui.selectable_value(&mut brush_dynamics.accumulate, AccumulateMode::Smooth, "Smooth");
        });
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

    #[test]
    fn test_expanded_alpha_textures_instantiation() {
        let alphas = [
            BrushAlphaTexture::Leather,
            BrushAlphaTexture::ChippedStone,
            BrushAlphaTexture::Knurl,
            BrushAlphaTexture::Pores,
        ];
        for a in alphas {
            let v = a.evaluate(0.3, 0.4);
            assert!((0.0..=1.0).contains(&v));
        }
    }
}
