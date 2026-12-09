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
}

struct BuiltinAsset {
    name: &'static str,
    category: AssetCategory,
    summary: &'static str,
    builder: fn() -> Mesh,
}

const BUILTIN_ASSETS: &[BuiltinAsset] = &[
    BuiltinAsset {
        name: "Arch Pillar",
        category: AssetCategory::Architecture,
        summary: "Fluted cylindrical column segment",
        builder: || Primitives::create_cylinder(0.45, 3.2, 20),
    },
    BuiltinAsset {
        name: "Floor Slab",
        category: AssetCategory::Architecture,
        summary: "Modular 4x4m architectural floor tile",
        builder: || Primitives::create_plane(4.0, 4.0, 8, 8),
    },
    BuiltinAsset {
        name: "Spur Gear",
        category: AssetCategory::HardSurface,
        summary: "Parametric involute mechanical gear",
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
        builder: || {
            geo_kernel::cad_features::generate_knurled_knob_solid(
                &geo_kernel::cad_features::KnurledKnobParams::default(),
            )
        },
    },
    BuiltinAsset {
        name: "Torus Knot",
        category: AssetCategory::Organic,
        summary: "Smooth sculpted ring primitive",
        builder: || Primitives::create_torus(1.2, 0.35, 32, 16),
    },
    BuiltinAsset {
        name: "Sculpt Base Sphere",
        category: AssetCategory::Organic,
        summary: "High-density quad-friendly UV sphere",
        builder: || Primitives::create_uv_sphere(1.0, 32, 24),
    },
];

/// Persistent UI state for the Asset Library panel.
#[derive(Debug, Clone)]
pub struct AssetLibraryState {
    pub show_window: bool,
    pub category: AssetCategory,
    pub filter: String,
}

impl Default for AssetLibraryState {
    fn default() -> Self {
        Self {
            show_window: false,
            category: AssetCategory::All,
            filter: String::new(),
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
        .default_size([380.0, 360.0])
        .show(&ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(&mut state.asset_library.category, AssetCategory::All, "All");
                ui.selectable_value(
                    &mut state.asset_library.category,
                    AssetCategory::Architecture,
                    "Arch",
                );
                ui.selectable_value(
                    &mut state.asset_library.category,
                    AssetCategory::HardSurface,
                    "Hard-Surface",
                );
                ui.selectable_value(
                    &mut state.asset_library.category,
                    AssetCategory::Organic,
                    "Organic",
                );
            });
            ui.horizontal(|ui| {
                ui.label("Search:");
                ui.text_edit_singleline(&mut state.asset_library.filter);
            });
            ui.separator();

            let q = state.asset_library.filter.to_lowercase();
            egui::ScrollArea::vertical().show(ui, |ui| {
                for asset in BUILTIN_ASSETS {
                    if state.asset_library.category != AssetCategory::All
                        && asset.category != state.asset_library.category
                    {
                        continue;
                    }
                    if !q.is_empty() && !asset.name.to_lowercase().contains(&q) {
                        continue;
                    }
                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.strong(asset.name);
                                ui.label(egui::RichText::new(asset.summary).small());
                            });
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.button("Spawn").clicked() {
                                        spawn_req = Some((asset.name, (asset.builder)()));
                                    }
                                },
                            );
                        });
                    });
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
