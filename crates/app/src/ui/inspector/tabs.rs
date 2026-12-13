//! Inspector tab catalogue: groups the inspector panels into a small number of
//! beginner-friendly categories, with a plain-language description for each panel.
//!
//! Keeping this as data (instead of one hand-written button per tab) means the tab bar,
//! the hover help, and the "needs a selection" rules all stay consistent.

use crate::types::InspectorTab;

/// Top-level inspector category shown as the first row of the tab bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabCategory {
    Object,
    Studio,
    Design,
    Manufacture,
    Advanced,
}

impl TabCategory {
    pub const ALL: [TabCategory; 5] = [
        TabCategory::Object,
        TabCategory::Studio,
        TabCategory::Design,
        TabCategory::Manufacture,
        TabCategory::Advanced,
    ];

    pub fn label(self) -> &'static str {
        match self {
            TabCategory::Object => "Object",
            TabCategory::Studio => "Studio",
            TabCategory::Design => "CAD Design",
            TabCategory::Manufacture => "Analyze & Make",
            TabCategory::Advanced => "Advanced",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            TabCategory::Object => "Position, modifiers, materials and editing tools for the selected object.",
            TabCategory::Studio => "Animation, Pose Library, Bone Dynamics, Ocean Sim, Grease Pencil and Light Groups.",
            TabCategory::Design => "Engineering parts: assemblies, drawings, sheet metal, standard parts and variables.",
            TabCategory::Manufacture => "Check and prepare parts for production: stress, CNC, molds and audits.",
            TabCategory::Advanced => "Specialist geometry kernels and research tools. Not needed for everyday modeling.",
        }
    }
}

/// Static description of a single inspector tab.
#[derive(Debug, Clone, Copy)]
pub struct TabInfo {
    pub tab: InspectorTab,
    pub category: TabCategory,
    pub label: &'static str,
    pub help: &'static str,
    /// When true the panel only makes sense with an object selected.
    pub needs_selection: bool,
}

const fn t(
    tab: InspectorTab,
    category: TabCategory,
    label: &'static str,
    help: &'static str,
    needs_selection: bool,
) -> TabInfo {
    TabInfo {
        tab,
        category,
        label,
        help,
        needs_selection,
    }
}

use TabCategory::{Advanced, Design, Manufacture, Object, Studio};

pub const TABS: &[TabInfo] = &[
    t(InspectorTab::Transform, Object, "Properties", "Name, position, rotation, scale and mesh statistics.", true),
    t(InspectorTab::Modifiers, Object, "Modifiers", "Non-destructive effects such as Subdivide, Mirror, Bevel or Boolean. They can be reordered or removed at any time.", true),
    t(InspectorTab::Materials, Object, "Material", "Surface color, roughness, metalness and textures.", true),
    t(InspectorTab::Tools, Object, "Tools", "Mesh editing operations for the current mode.", true),
    t(InspectorTab::ShapeKeys, Object, "Shape Keys", "Blend between named morph targets (shape keys) with per-key weight sliders, relative/absolute mode, mirror, and apply as basis.", true),
    t(InspectorTab::Assembly, Design, "Assembly", "Connect parts with joints (hinge, slider, fixed), check collisions and make exploded views.", false),
    t(InspectorTab::Drafting, Design, "Drawings", "Create 2D technical drawing sheets with front/top/side views and dimensions.", false),
    t(InspectorTab::SheetMetal, Design, "Sheet Metal", "Bent metal parts: flanges, bends and the flat cutting pattern.", false),
    t(InspectorTab::Mechanical, Design, "Standard Parts", "Generate bolts, nuts, washers, gears and sprockets.", false),
    t(InspectorTab::DesignTable, Design, "Variables", "Named dimensions and formulas that drive your model, plus part-family tables.", false),
    t(InspectorTab::Fea, Manufacture, "Stress (FEA)", "Simulate loads and see where a part bends or might break.", false),
    t(InspectorTab::Cam, Manufacture, "CNC (CAM)", "Generate machining toolpaths and G-code for CNC mills.", false),
    t(InspectorTab::Mold, Manufacture, "Mold", "Check draft angles and split a part into injection-mold halves.", false),
    t(InspectorTab::CadAudit, Manufacture, "Audit", "Check the part is watertight and compute mass, volume and center of gravity.", false),
    t(InspectorTab::Generative, Manufacture, "Generative", "Let the computer remove material that carries no load (topology optimization).", false),
    t(InspectorTab::Sdf, Advanced, "SDF", "Implicit distance-field modeling with smooth blends.", false),
    t(InspectorTab::OpenVdb, Advanced, "Volumes", "Sparse voxel volumes (OpenVDB-style) and level-set booleans.", false),
    t(InspectorTab::CornerTable, Advanced, "Corner Table", "Compact triangle kernel for very dense meshes.", false),
    t(InspectorTab::Fracture, Advanced, "Fracture", "Break a solid into Voronoi shards.", false),
    t(InspectorTab::Radial, Advanced, "Non-Manifold", "Inspect and repair edges shared by more than two faces.", false),
    t(InspectorTab::Differential, Advanced, "Geodesics", "Surface distances, curvature flow and smoothing (discrete differential geometry).", false),
    t(InspectorTab::GaussianSplat, Advanced, "Splats", "Import and display 3D Gaussian splat captures.", false),
    t(InspectorTab::Meshlet, Advanced, "Meshlets", "GPU cluster and level-of-detail inspection for very large meshes.", false),
    t(InspectorTab::Bridge, Advanced, "Kernel Bridge", "Convert geometry between the different modeling kernels.", false),
    t(InspectorTab::Animation, Studio, "Animation", "F-Curve actions, keyframes, and animation clip library.", false),
    t(InspectorTab::BoneDynamics, Studio, "Bone Dynamics", "Spring/damper secondary motion simulation for rig bones.", false),
    t(InspectorTab::LightGroups, Studio, "Light Groups", "Named light groups with AOV channel output for compositing.", false),
    t(InspectorTab::Ocean, Studio, "Ocean", "Gerstner wave ocean surface simulation with foam and choppiness.", false),
    t(InspectorTab::GreasePencil, Studio, "Grease Pencil", "2D/3D stroke animation layers with onion skinning.", false),
    t(InspectorTab::PoseLibrary, Studio, "Pose Library", "Capture, browse, and blend armature pose snapshots.", false),
];

/// Look up the catalogue entry for a tab. Tabs not in the catalogue (decoupled
/// future-generation tabs) fall back to the Properties entry.
pub fn info(tab: InspectorTab) -> &'static TabInfo {
    TABS.iter().find(|i| i.tab == tab).unwrap_or(&TABS[0])
}

pub fn tabs_in(category: TabCategory) -> impl Iterator<Item = &'static TabInfo> {
    TABS.iter().filter(move |i| i.category == category)
}

/// Draws the two-row category + tab selector and updates `current` when clicked.
pub fn draw_tab_bar(
    ui: &mut egui::Ui,
    current: &mut InspectorTab,
    tools_label: Option<&'static str>,
) {
    let mut show_pro = true;
    draw_tab_bar_with_pro(ui, current, tools_label, &mut show_pro);
}

/// Draws the category + tab selector, optionally collapsing Engineering/Advanced categories.
pub fn draw_tab_bar_with_pro(
    ui: &mut egui::Ui,
    current: &mut InspectorTab,
    tools_label: Option<&'static str>,
    show_pro: &mut bool,
) {
    draw_tab_bar_filtered(ui, current, tools_label, show_pro, true);
}

pub fn draw_tab_bar_filtered(
    ui: &mut egui::Ui,
    current: &mut InspectorTab,
    tools_label: Option<&'static str>,
    show_pro: &mut bool,
    allow_pro: bool,
) {
    let active_cat = info(*current).category;
    if allow_pro && active_cat != TabCategory::Object {
        *show_pro = true;
    }
    if !allow_pro && active_cat == TabCategory::Studio {
        *show_pro = true;
    }

    ui.horizontal_wrapped(|ui| {
        for cat in TabCategory::ALL {
            let visible = match cat {
                TabCategory::Object => true,
                TabCategory::Studio => *show_pro,
                TabCategory::Design | TabCategory::Manufacture | TabCategory::Advanced => {
                    allow_pro && *show_pro
                }
            };
            if !visible {
                continue;
            }
            let resp = ui
                .selectable_label(cat == active_cat, egui::RichText::new(cat.label()).strong())
                .on_hover_text(cat.description());
            if resp.clicked() && cat != active_cat {
                if let Some(first) = tabs_in(cat).next() {
                    *current = first.tab;
                }
            }
        }
        let toggle_label = if allow_pro { "+ Pro" } else { "+ Studio" };
        let toggle_tip = if allow_pro {
            "Show Studio, CAD Design, Analyze & Make, and Advanced engineering tabs"
        } else {
            "Show Animation, Ocean, Grease Pencil, Pose Library, Light Groups & Bone Dynamics"
        };
        if !*show_pro {
            if ui.small_button(toggle_label).on_hover_text(toggle_tip).clicked() {
                *show_pro = true;
            }
        } else if active_cat == TabCategory::Object
            && ui
                .small_button("Simple")
                .on_hover_text("Hide extra tabs for clean modeling")
                .clicked()
        {
            *show_pro = false;
        }
    });

    ui.add_space(2.0);
    ui.horizontal_wrapped(|ui| {
        for entry in tabs_in(active_cat) {
            let label = if entry.tab == InspectorTab::Tools {
                match tools_label {
                    Some(l) => l,
                    None => continue,
                }
            } else {
                entry.label
            };
            if ui
                .selectable_label(*current == entry.tab, label)
                .on_hover_text(entry.help)
                .clicked()
            {
                *current = entry.tab;
            }
        }
    });

    let entry = info(*current);
    ui.label(egui::RichText::new(entry.help).small().weak());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_every_category_has_tabs_and_tabs_are_unique() {
        for cat in TabCategory::ALL {
            assert!(tabs_in(cat).count() > 0, "{:?} has no tabs", cat);
        }
        for (i, a) in TABS.iter().enumerate() {
            for b in &TABS[i + 1..] {
                assert_ne!(a.tab, b.tab, "duplicate tab entry");
                assert_ne!(a.label, b.label, "duplicate tab label");
            }
        }
    }

    #[test]
    fn test_object_tabs_require_selection_and_engineering_tabs_do_not() {
        for entry in tabs_in(TabCategory::Object) {
            assert!(entry.needs_selection);
        }
        assert!(!info(InspectorTab::Mechanical).needs_selection);
        assert!(!info(InspectorTab::DesignTable).needs_selection);
    }

    #[test]
    fn test_decoupled_tabs_fall_back_to_properties() {
        assert_eq!(info(InspectorTab::Physics).tab, InspectorTab::Transform);
        assert_eq!(info(InspectorTab::Constraints).tab, InspectorTab::Transform);
    }
}
