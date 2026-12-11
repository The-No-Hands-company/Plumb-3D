//! Built-in Plumb Studio 3D Asset Library Browser (`draw_asset_library`).

use crate::state::AppState;
use crate::ui::actions::spawning::spawn_primitive_node;
use geo_kernel::primitives::Primitives;
use geo_kernel::Mesh;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetCategory {
    All,
    Architecture,
    HardSurface,
    Organic,
    Nature,
    Props,
    Lighting,
}

struct BuiltinAsset {
    name: &'static str,
    category: AssetCategory,
    summary: &'static str,
    icon_color: (u8, u8, u8),
    builder: fn() -> Mesh,
}

const BUILTIN_ASSETS: &[BuiltinAsset] = &[
    // Architecture
    BuiltinAsset {
        name: "Arch Pillar",
        category: AssetCategory::Architecture,
        summary: "Fluted cylindrical column segment",
        icon_color: (120, 130, 150),
        builder: || Primitives::create_cylinder(0.45, 3.2, 20),
    },
    BuiltinAsset {
        name: "Floor Slab",
        category: AssetCategory::Architecture,
        summary: "Modular 4x4m architectural floor tile",
        icon_color: (100, 115, 135),
        builder: || Primitives::create_plane(4.0, 4.0, 8, 8),
    },
    BuiltinAsset {
        name: "Wall Panel",
        category: AssetCategory::Architecture,
        summary: "2.5m tall modular wall section",
        icon_color: (110, 120, 140),
        builder: || Primitives::create_plane(2.5, 2.5, 4, 4),
    },
    BuiltinAsset {
        name: "Stair Step",
        category: AssetCategory::Architecture,
        summary: "Single tread stair block",
        icon_color: (95, 110, 130),
        builder: || Primitives::create_box_parametric(1.2, 0.18, 0.3, 1, 1, 1),
    },
    BuiltinAsset {
        name: "Arch Dome",
        category: AssetCategory::Architecture,
        summary: "Hemispherical dome roof cap",
        icon_color: (115, 125, 145),
        builder: || Primitives::create_uv_sphere(2.0, 24, 12),
    },
    // Hard Surface
    BuiltinAsset {
        name: "Spur Gear",
        category: AssetCategory::HardSurface,
        summary: "Parametric involute mechanical gear",
        icon_color: (60, 140, 200),
        builder: || {
            geo_kernel::cad_features::generate_spur_gear_solid(
                &geo_kernel::cad_features::SpurGearParams::default(),
            )
        },
    },
    BuiltinAsset {
        name: "Knurled Knob",
        category: AssetCategory::HardSurface,
        summary: "Machined rotary control knob",
        icon_color: (55, 130, 190),
        builder: || {
            geo_kernel::cad_features::generate_knurled_knob_solid(
                &geo_kernel::cad_features::KnurledKnobParams::default(),
            )
        },
    },
    BuiltinAsset {
        name: "Hex Bolt",
        category: AssetCategory::HardSurface,
        summary: "M8 hex-head fastener",
        icon_color: (70, 150, 210),
        builder: || geo_kernel::kitbash::Kitbash::create_hex_bolt(0.05, 0.08, 0.3),
    },
    BuiltinAsset {
        name: "Pipe Segment",
        category: AssetCategory::HardSurface,
        summary: "Industrial hollow pipe section",
        icon_color: (65, 145, 205),
        builder: || Primitives::create_cylinder(0.2, 2.0, 16),
    },
    BuiltinAsset {
        name: "Panel Plate",
        category: AssetCategory::HardSurface,
        summary: "Beveled equipment housing panel",
        icon_color: (50, 125, 185),
        builder: || Primitives::create_box_parametric(1.0, 0.05, 0.6, 2, 1, 2),
    },
    // Organic
    BuiltinAsset {
        name: "Torus Knot",
        category: AssetCategory::Organic,
        summary: "Smooth sculpted ring primitive",
        icon_color: (160, 90, 200),
        builder: || Primitives::create_torus(1.2, 0.35, 32, 16),
    },
    BuiltinAsset {
        name: "Sculpt Base Sphere",
        category: AssetCategory::Organic,
        summary: "High-density quad-friendly UV sphere",
        icon_color: (170, 100, 210),
        builder: || Primitives::create_uv_sphere(1.0, 32, 24),
    },
    BuiltinAsset {
        name: "Smooth Pebble",
        category: AssetCategory::Organic,
        summary: "Irregular organic rock form",
        icon_color: (155, 85, 195),
        builder: || Primitives::create_uv_sphere(0.6, 16, 10),
    },
    BuiltinAsset {
        name: "Rounded Cube",
        category: AssetCategory::Organic,
        summary: "Softbox mesh with chamfered corners",
        icon_color: (165, 95, 205),
        builder: || Primitives::create_cube(1.0),
    },
    // Nature
    BuiltinAsset {
        name: "Ground Plane",
        category: AssetCategory::Nature,
        summary: "10m terrain base plane",
        icon_color: (60, 140, 70),
        builder: || Primitives::create_plane(10.0, 10.0, 16, 16),
    },
    BuiltinAsset {
        name: "Rock Boulder",
        category: AssetCategory::Nature,
        summary: "Irregular low-poly boulder",
        icon_color: (100, 115, 90),
        builder: || Primitives::create_uv_sphere(0.8, 10, 8),
    },
    BuiltinAsset {
        name: "Tree Trunk",
        category: AssetCategory::Nature,
        summary: "Cylindrical bark segment",
        icon_color: (100, 70, 40),
        builder: || Primitives::create_cylinder(0.3, 2.5, 8),
    },
    BuiltinAsset {
        name: "Leaf Plane",
        category: AssetCategory::Nature,
        summary: "Flat card for leaf/foliage alpha",
        icon_color: (50, 160, 60),
        builder: || Primitives::create_plane(0.3, 0.5, 2, 2),
    },
    // Props
    BuiltinAsset {
        name: "Table Surface",
        category: AssetCategory::Props,
        summary: "1.2m work table top",
        icon_color: (180, 130, 60),
        builder: || Primitives::create_box_parametric(1.2, 0.05, 0.6, 2, 1, 2),
    },
    BuiltinAsset {
        name: "Barrel",
        category: AssetCategory::Props,
        summary: "55-gallon storage barrel",
        icon_color: (160, 110, 50),
        builder: || Primitives::create_cylinder(0.3, 0.6, 16),
    },
    BuiltinAsset {
        name: "Crate",
        category: AssetCategory::Props,
        summary: "Wooden storage crate 0.8m",
        icon_color: (170, 120, 55),
        builder: || Primitives::create_cube(0.8),
    },
    BuiltinAsset {
        name: "Street Cone",
        category: AssetCategory::Props,
        summary: "Traffic cone marker",
        icon_color: (230, 90, 40),
        builder: || Primitives::create_cylinder(0.15, 0.6, 8),
    },
    // Lighting
    BuiltinAsset {
        name: "Light Card",
        category: AssetCategory::Lighting,
        summary: "Reflective light bounce card",
        icon_color: (230, 220, 100),
        builder: || Primitives::create_plane(1.5, 1.0, 2, 2),
    },
    BuiltinAsset {
        name: "Softbox Shape",
        category: AssetCategory::Lighting,
        summary: "Rectangular area light stand-in",
        icon_color: (240, 230, 110),
        builder: || Primitives::create_plane(0.6, 0.9, 1, 1),
    },
    BuiltinAsset {
        name: "Gobo Disk",
        category: AssetCategory::Lighting,
        summary: "Circular light modulator",
        icon_color: (225, 215, 95),
        builder: || Primitives::create_uv_sphere(0.4, 16, 2),
    },
];

/// Persistent UI state for the Asset Library panel.
#[derive(Debug, Clone)]
pub struct AssetLibraryState {
    pub show_window: bool,
    pub category: AssetCategory,
    pub filter: String,
    pub hovered_asset: Option<&'static str>,
}

impl Default for AssetLibraryState {
    fn default() -> Self {
        Self {
            show_window: false,
            category: AssetCategory::All,
            filter: String::new(),
            hovered_asset: None,
        }
    }
}

/// Draws the floating Asset Library browser window.
pub fn draw_asset_library(state: &mut AppState) {
    if !state.asset_library.show_window {
        return;
    }
    let mut open = state.asset_library.show_window;
    let mut spawn_req: Option<(&'static str, Mesh)> = None;
    let ctx = state.egui_ctx.clone();

    egui::Window::new("Asset Library")
        .open(&mut open)
        .default_size([400.0, 480.0])
        .show(&ctx, |ui| {
            // Category tab bar
            egui::ScrollArea::horizontal().id_salt("asset_cat_scroll").max_height(28.0).show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (cat, label) in [
                        (AssetCategory::All, "All"),
                        (AssetCategory::Architecture, "Architecture"),
                        (AssetCategory::HardSurface, "Hard-Surface"),
                        (AssetCategory::Organic, "Organic"),
                        (AssetCategory::Nature, "Nature"),
                        (AssetCategory::Props, "Props"),
                        (AssetCategory::Lighting, "Lighting"),
                    ] {
                        ui.selectable_value(&mut state.asset_library.category, cat, label);
                    }
                });
            });

            ui.horizontal(|ui| {
                ui.label("🔍");
                let resp = ui.add_sized(
                    [ui.available_width(), 20.0],
                    egui::TextEdit::singleline(&mut state.asset_library.filter).hint_text("Search assets…"),
                );
                if resp.changed() {
                    state.asset_library.hovered_asset = None;
                }
            });
            ui.separator();

            let q = state.asset_library.filter.to_lowercase();
            let visible: Vec<&BuiltinAsset> = BUILTIN_ASSETS
                .iter()
                .filter(|a| {
                    (state.asset_library.category == AssetCategory::All || a.category == state.asset_library.category)
                        && (q.is_empty() || a.name.to_lowercase().contains(&q) || a.summary.to_lowercase().contains(&q))
                })
                .collect();

            ui.label(egui::RichText::new(format!("{} asset{}", visible.len(), if visible.len() == 1 { "" } else { "s" })).small().weak());
            ui.separator();

            egui::ScrollArea::vertical().show(ui, |ui| {
                for asset in &visible {
                    let is_hovered = state.asset_library.hovered_asset == Some(asset.name);
                    let (r, g, b) = asset.icon_color;
                    let bg = if is_hovered {
                        egui::Color32::from_rgb(45, 50, 65)
                    } else {
                        egui::Color32::from_rgb(32, 35, 45)
                    };

                    let card = egui::Frame::none()
                        .fill(bg)
                        .rounding(egui::Rounding::same(4.0))
                        .inner_margin(egui::Margin::same(6.0))
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.horizontal(|ui| {
                                // Color swatch / icon
                                let (swatch_rect, _) = ui.allocate_exact_size(egui::Vec2::splat(32.0), egui::Sense::hover());
                                ui.painter().rect_filled(swatch_rect, 4.0, egui::Color32::from_rgb(r, g, b));
                                ui.painter().rect_stroke(swatch_rect, 4.0, egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(255, 255, 255).linear_multiply(0.15)));

                                ui.vertical(|ui| {
                                    ui.strong(asset.name);
                                    ui.label(egui::RichText::new(asset.summary).small().weak());
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.button("  Spawn  ").clicked() {
                                        spawn_req = Some((asset.name, (asset.builder)()));
                                    }
                                });
                            });
                        });

                    let card_resp = ui.interact(card.response.rect, ui.id().with(asset.name), egui::Sense::click_and_drag());
                    if card_resp.hovered() {
                        state.asset_library.hovered_asset = Some(asset.name);
                    }
                    // Double-click to spawn
                    if card_resp.double_clicked() {
                        spawn_req = Some((asset.name, (asset.builder)()));
                    }

                    ui.add_space(2.0);
                }
            });
        });

    state.asset_library.show_window = open;
    if let Some((name, mesh)) = spawn_req {
        spawn_primitive_node(state, name, mesh);
        state.sync_gpu_meshes();
        state.set_status_message(format!("Spawned '{}' from Asset Library", name));
    }
}
