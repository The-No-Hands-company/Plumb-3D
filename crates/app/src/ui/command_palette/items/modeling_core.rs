use crate::types::*;
use super::{PaletteAction, PaletteItem};

pub const MODELING_COMMANDS: &[PaletteItem] = &[
    // --- Direct Modeling Operators ---
    PaletteItem {
        name: "Extrude Region / Faces",
        category: "Modeling",
        shortcut: "E",
        keywords: &["extrude", "push", "pull", "expand", "faces"],
        action: PaletteAction::TriggerAction(|state, actions| {
            state.interaction_mode = InteractionMode::Edit;
            actions.trigger_extrude = true;
        }),
    },
    PaletteItem {
        name: "Push-Pull: Modal Carve (Boss/Cavity)",
        category: "Modeling",
        shortcut: "P",
        keywords: &[
            "push",
            "pull",
            "carve",
            "boss",
            "cavity",
            "pocket",
            "plasticity",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.interaction_mode = InteractionMode::Edit;
            if !state.selected_faces.is_empty() {
                let mouse_pos = (
                    state.surface_config.width as f64 * 0.5,
                    state.surface_config.height as f64 * 0.5,
                );
                crate::modals::push_pull::start(state, mouse_pos);
            }
        }),
    },
    PaletteItem {
        name: "Radial Pie Menu: Quick Actions",
        category: "Modeling",
        shortcut: "V",
        keywords: &[
            "pie", "radial", "menu", "quick", "gesture", "flick", "speed", "blender", "maya",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            let mouse_pos = (
                state.surface_config.width as f64 * 0.5,
                state.surface_config.height as f64 * 0.5,
            );
            crate::modals::pie_menu::open(state, mouse_pos);
        }),
    },
    PaletteItem {
        name: "Bevel Edges / Vertices",
        category: "Modeling",
        shortcut: "Ctrl+B",
        keywords: &[
            "bevel",
            "chamfer",
            "round",
            "fillet",
            "smooth corners",
            "edges",
        ],
        action: PaletteAction::TriggerAction(|state, actions| {
            state.interaction_mode = InteractionMode::Edit;
            actions.trigger_bevel = true;
        }),
    },
    PaletteItem {
        name: "Inset Faces",
        category: "Modeling",
        shortcut: "I",
        keywords: &["inset", "inner face", "offset", "border"],
        action: PaletteAction::TriggerAction(|state, actions| {
            state.interaction_mode = InteractionMode::Edit;
            actions.trigger_inset = true;
        }),
    },
    PaletteItem {
        name: "Loop Cut and Slide",
        category: "Modeling",
        shortcut: "Ctrl+R",
        keywords: &["loop cut", "ring cut", "insert edge", "split loop", "slice"],
        action: PaletteAction::TriggerAction(|state, actions| {
            state.interaction_mode = InteractionMode::Edit;
            actions.trigger_loop_cut = true;
        }),
    },
    PaletteItem {
        name: "Knife Topology Cut",
        category: "Modeling",
        shortcut: "K",
        keywords: &["knife", "cut", "slice", "polygon cut", "multi-cut"],
        action: PaletteAction::TriggerAction(|state, _| {
            state.interaction_mode = InteractionMode::Edit;
            state.knife_active = true;
        }),
    },
    PaletteItem {
        name: "Bridge Edge Loops",
        category: "Modeling",
        shortcut: "Alt+B / Edge Menu",
        keywords: &[
            "bridge",
            "edge loops",
            "connect loops",
            "loft quads",
            "bridge rings",
        ],
        action: PaletteAction::TriggerAction(|state, actions| {
            state.interaction_mode = InteractionMode::Edit;
            actions.trigger_bridge_edge_loops = true;
        }),
    },
    PaletteItem {
        name: "Subdivide Mesh / Faces",
        category: "Modeling",
        shortcut: "W -> Subd",
        keywords: &[
            "subdivide",
            "subdiv",
            "smooth",
            "increase density",
            "resolution",
        ],
        action: PaletteAction::TriggerAction(|state, actions| {
            state.interaction_mode = InteractionMode::Edit;
            actions.add_subdivide_to_selected = true;
        }),
    },
    PaletteItem {
        name: "Merge Vertices at Center",
        category: "Modeling",
        shortcut: "M",
        keywords: &["merge", "weld", "collapse", "center", "join vertices"],
        action: PaletteAction::TriggerAction(|state, actions| {
            state.interaction_mode = InteractionMode::Edit;
            actions.trigger_merge_vertices = true;
        }),
    },
    PaletteItem {
        name: "Relax / Smooth Vertices (Laplacian)",
        category: "Modeling",
        shortcut: "Alt+R",
        keywords: &[
            "relax",
            "smooth",
            "laplacian",
            "straighten",
            "distribute evenly",
        ],
        action: PaletteAction::TriggerAction(|state, actions| {
            state.interaction_mode = InteractionMode::Edit;
            actions.trigger_relax_vertices = true;
        }),
    },
    PaletteItem {
        name: "Spin / Revolve Geometry 360 deg",
        category: "Modeling",
        shortcut: "Alt+S",
        keywords: &["spin", "revolve", "lathe", "turn", "radial extrude"],
        action: PaletteAction::TriggerAction(|state, actions| {
            state.interaction_mode = InteractionMode::Edit;
            actions.trigger_spin = true;
        }),
    },
    PaletteItem {
        name: "Bisect Mesh Along Plane",
        category: "Modeling",
        shortcut: "Shift+B",
        keywords: &["bisect", "slice", "plane cut", "half", "cross section"],
        action: PaletteAction::TriggerAction(|state, actions| {
            state.interaction_mode = InteractionMode::Edit;
            actions.trigger_bisect = true;
        }),
    },
    PaletteItem {
        name: "Connect Selected Vertices",
        category: "Modeling",
        shortcut: "J",
        keywords: &["connect", "join vertices", "split face", "cut path"],
        action: PaletteAction::TriggerAction(|state, actions| {
            state.interaction_mode = InteractionMode::Edit;
            actions.trigger_connect_vertices = true;
        }),
    },
    PaletteItem {
        name: "Selection Mode: Marquee Box Select",
        category: "Select",
        shortcut: "B",
        keywords: &["select", "box", "marquee", "rectangle", "window"],
        action: PaletteAction::TriggerAction(|state, _| {
            state.selection_tool_mode = SelectionToolMode::Box;
            state.is_box_selecting = true;
            state.set_status_message("Box Select Mode Activated");
        }),
    },
    PaletteItem {
        name: "Selection Mode: Freehand Lasso Select",
        category: "Select",
        shortcut: "Alt+B",
        keywords: &["select", "lasso", "freehand", "polygon", "outline"],
        action: PaletteAction::TriggerAction(|state, _| {
            state.selection_tool_mode = SelectionToolMode::Lasso;
            state.is_box_selecting = true;
            state.set_status_message("Lasso Select Mode Activated (Drag to outline)");
        }),
    },
    PaletteItem {
        name: "Selection Mode: Circle Paint Select",
        category: "Select",
        shortcut: "Shift+C",
        keywords: &["select", "circle", "paint", "brush", "drag"],
        action: PaletteAction::TriggerAction(|state, _| {
            state.selection_tool_mode = SelectionToolMode::CirclePaint;
            state.is_box_selecting = true;
            state.set_status_message("Circle Paint Select Activated (Drag to paint)");
        }),
    },
    PaletteItem {
        name: "Grid Fill Hole",
        category: "Modeling",
        shortcut: "Alt+F",
        keywords: &["grid fill", "fill hole", "cap loop", "quad fill"],
        action: PaletteAction::TriggerAction(|state, actions| {
            state.interaction_mode = InteractionMode::Edit;
            actions.trigger_grid_fill = true;
        }),
    },
    PaletteItem {
        name: "Symmetrize Mesh (+X to -X)",
        category: "Modeling",
        shortcut: "Alt+M",
        keywords: &["symmetrize", "mirror mesh", "symmetry", "half copy"],
        action: PaletteAction::TriggerAction(|state, actions| {
            state.interaction_mode = InteractionMode::Edit;
            actions.trigger_symmetrize = true;
        }),
    },
    PaletteItem {
        name: "Project Floating Decal & Stamp Normals",
        category: "Modeling",
        shortcut: "Alt+D",
        keywords: &["decal", "project decal", "stamp normal", "floating mesh"],
        action: PaletteAction::TriggerAction(|state, _| {
            state.set_status_message("Press Alt+D to project selected decal onto scene hull");
        }),
    },
    PaletteItem {
        name: "Hardware Kitbash Drop Tool",
        category: "Modeling",
        shortcut: "K / Shift+K",
        keywords: &[
            "kitbash",
            "bolt",
            "screw",
            "vent",
            "latch",
            "insert hardware",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            crate::modals::kitbash::start(state);
        }),
    },
    // --- CAD & Precision Inspection ---
    PaletteItem {
        name: "Toggle CAD Caliper / 3D Measure",
        category: "CAD",
        shortcut: "M (Measure)",
        keywords: &[
            "measure",
            "caliper",
            "dimension",
            "distance",
            "cad",
            "distance between",
        ],
        action: PaletteAction::ToggleMeasure,
    },
    PaletteItem {
        name: "Recalculate Surface Normals Outside",
        category: "CAD",
        shortcut: "Shift+N",
        keywords: &[
            "recalculate normals",
            "flip",
            "facing",
            "outside",
            "inverted faces",
        ],
        action: PaletteAction::TriggerAction(|_, actions| {
            actions.trigger_recalculate_normals = Some(true);
        }),
    },
];
