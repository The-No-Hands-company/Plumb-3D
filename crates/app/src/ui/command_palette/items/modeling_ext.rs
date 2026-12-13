use super::{PaletteAction, PaletteItem};

pub const MODELING_EXT_COMMANDS: &[PaletteItem] = &[
    PaletteItem {
        name: "3D Print & CAD Quality Inspector",
        category: "CAD",
        shortcut: "File > Print",
        keywords: &[
            "3d print",
            "slicer",
            "stl",
            "manifold",
            "watertight check",
            "wall thickness",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.print_inspector.show_dialog = true;
        }),
    },
    PaletteItem {
        name: "Fillet Spline Corners (G2 Curvature)",
        category: "CAD",
        shortcut: "Curve > Fillet",
        keywords: &[
            "fillet",
            "curvature",
            "g2",
            "spline",
            "smooth corners",
            "plasticity",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            if let Some(id) = state.selected_node {
                let cmd = Box::new(crate::commands::FilletCurveCommand::with_continuity(
                    id,
                    0.5,
                    None,
                    geo_kernel::FilletContinuity::G2Curvature,
                ));
                state.execute_command(cmd);
                state.set_status_message("Fillet G2 Curvature Applied to Spline");
            }
        }),
    },
    PaletteItem {
        name: "B-Rep Rolling-Ball Fillet (G1/G2 Blend)",
        category: "CAD",
        shortcut: "Ctrl+Shift+B",
        keywords: &[
            "fillet",
            "rolling ball",
            "chordal",
            "brep",
            "blend",
            "bevel",
            "cad",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            if let Some(id) = state.selected_node {
                let edges: Vec<_> = state.selected_edges.iter().copied().collect();
                if !edges.is_empty() {
                    let cmd = Box::new(crate::commands::RollingBallFilletCommand::new(
                        id,
                        edges,
                        geo_kernel::RollingBallFilletSettings::default(),
                    ));
                    state.execute_command(cmd);
                    state.sync_gpu_meshes();
                    state.set_status_message("Applied Rolling-Ball B-Rep Fillet to edges");
                }
            }
        }),
    },
    PaletteItem {
        name: "N-Sided Coons Patch Surface Fill",
        category: "CAD",
        shortcut: "Shift+F",
        keywords: &[
            "coons", "patch", "n-sided", "fill", "surface", "gordon", "cad",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            if let Some(id) = state.selected_node {
                let verts: Vec<_> = state.selected_vertices.iter().copied().collect();
                if verts.len() >= 3 {
                    let cmd = Box::new(crate::commands::PatchFillCoonsCommand::new(
                        id,
                        verts,
                        2,
                        geo_kernel::CoonsPatchType::BicubicHermite,
                    ));
                    state.execute_command(cmd);
                    state.sync_gpu_meshes();
                    state.set_status_message("Filled N-sided hole with Coons surface network");
                }
            }
        }),
    },
    PaletteItem {
        name: "Shell / Hollow Solid with Wall Thickness",
        category: "CAD",
        shortcut: "Alt+S",
        keywords: &[
            "shell",
            "hollow",
            "thicken",
            "wall thickness",
            "solid",
            "cad",
            "miter",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            if let Some(id) = state.selected_node {
                let faces: Vec<_> = state.selected_faces.iter().copied().collect();
                let cmd = Box::new(crate::commands::ShellSolidCommand::new(
                    id,
                    geo_kernel::ShellSettings {
                        thickness: 0.1,
                        direction: geo_kernel::ShellDirection::Inward,
                        open_faces: faces,
                        miter_corners: true,
                    },
                ));
                state.execute_command(cmd);
                state.sync_gpu_meshes();
                state.set_status_message("Shelled solid body with uniform wall thickness");
            }
        }),
    },
    PaletteItem {
        name: "Spawn CAD 3-Point Circular Arc",
        category: "Add",
        shortcut: "Add > Curve",
        keywords: &["arc", "3-point", "circular", "cad", "spline", "curve"],
        action: PaletteAction::TriggerAction(|state, _| {
            let p1 = core_math::Vec3::new(-1.0, 0.0, 0.0);
            let p2 = core_math::Vec3::new(0.0, 1.0, 0.0);
            let p3 = core_math::Vec3::new(1.0, 0.0, 0.0);
            if let Some(arc) = geo_kernel::Spline::arc_3point(p1, p2, p3) {
                let cmd = Box::new(crate::commands::CreateCurveNodeCommand {
                    name: "Arc3Point".into(),
                    spline: arc,
                    created_node_id: None,
                });
                state.execute_command(cmd);
                state.set_status_message("CAD 3-Point Circular Arc Created");
            }
        }),
    },
    // --- File & Project ---
    PaletteItem {
        name: "Save Plumb Project (.plmb)",
        category: "File",
        shortcut: "Ctrl+S",
        keywords: &["save", "plmb", "project", "store", "export plmb"],
        action: PaletteAction::TriggerAction(|_, a| {
            a.export_plmb = true;
        }),
    },
    PaletteItem {
        name: "Export Active Mesh as glTF 2.0 (.gltf)",
        category: "File",
        shortcut: "Ctrl+E",
        keywords: &["export", "gltf", "web 3d", "game engine"],
        action: PaletteAction::TriggerAction(|_, a| {
            a.export_gltf = true;
        }),
    },
    PaletteItem {
        name: "Export Active Mesh as Binary glTF (.glb)",
        category: "File",
        shortcut: "Ctrl+Shift+G",
        keywords: &["export", "glb", "binary gltf", "unreal", "unity", "godot"],
        action: PaletteAction::TriggerAction(|_, a| {
            a.export_glb = true;
        }),
    },
    PaletteItem {
        name: "Export Active Mesh as Autodesk FBX (.fbx)",
        category: "File",
        shortcut: "File > Export",
        keywords: &["export", "fbx", "autodesk", "maya", "unreal", "unity"],
        action: PaletteAction::TriggerAction(|_, a| {
            a.export_fbx = true;
        }),
    },
    PaletteItem {
        name: "Export Active Mesh as Alembic Cache (.abc)",
        category: "File",
        shortcut: "File > Export",
        keywords: &["export", "alembic", "abc", "cache", "vfx"],
        action: PaletteAction::TriggerAction(|_, a| {
            a.export_abc = true;
        }),
    },
    PaletteItem {
        name: "Export Scene as USD ASCII (.usda)",
        category: "File",
        shortcut: "File > Export",
        keywords: &["export", "usd", "usda", "pixar", "scene"],
        action: PaletteAction::TriggerAction(|_, a| {
            a.export_usda = true;
        }),
    },
    PaletteItem {
        name: "Export Active Mesh as STL for 3D Printing",
        category: "File",
        shortcut: "Ctrl+Shift+S",
        keywords: &["stl", "3d print", "export stl", "slicer", "bambu", "prusa"],
        action: PaletteAction::TriggerAction(|_, a| {
            a.export_stl = true;
        }),
    },
    PaletteItem {
        name: "Export Active Mesh as CAD STEP Solid (.step)",
        category: "File",
        shortcut: "File > Export",
        keywords: &[
            "step",
            "stp",
            "cad solid",
            "brep",
            "solidworks",
            "cnc",
            "cam",
        ],
        action: PaletteAction::TriggerAction(|_, a| {
            a.export_step = true;
        }),
    },
    PaletteItem {
        name: "Export Active Mesh as CAD IGES Solid (.igs)",
        category: "File",
        shortcut: "File > Export",
        keywords: &[
            "iges",
            "igs",
            "cad solid",
            "brep",
            "surface",
            "cnc",
            "cam",
            "aerospace",
        ],
        action: PaletteAction::TriggerAction(|_, a| {
            a.export_iges = true;
        }),
    },
    PaletteItem {
        name: "Export Full Scene as Pixar OpenUSD (.usda)",
        category: "File",
        shortcut: "File > Export",
        keywords: &[
            "usd",
            "usda",
            "openusd",
            "pixar",
            "houdini",
            "unreal",
            "materialx",
        ],
        action: PaletteAction::TriggerAction(|_, a| {
            a.export_usd = true;
        }),
    },
    PaletteItem {
        name: "Import Pixar OpenUSD Scene (.usda)",
        category: "File",
        shortcut: "File > Import",
        keywords: &["usd", "usda", "import", "openusd", "pixar"],
        action: PaletteAction::TriggerAction(|_, a| {
            a.import_usd = true;
        }),
    },
    PaletteItem {
        name: "Export Sliced 3D Print G-code (.gcode)",
        category: "File",
        shortcut: "File > Export",
        keywords: &[
            "gcode", "slicer", "toolpath", "3d print", "bambu", "prusa", "creality",
        ],
        action: PaletteAction::TriggerAction(|_, a| {
            a.export_gcode = true;
        }),
    },
    // --- Assembly & Kinematics ---
    PaletteItem {
        name: "Assembly: Check 3D Interference & Clash",
        category: "Assembly",
        shortcut: "Alt+A C",
        keywords: &[
            "assembly",
            "clash",
            "interference",
            "collision",
            "clearance",
            "overlap",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::Assembly;
            state.set_status_message("Switched to Assembly & Clash Detection Inspector");
        }),
    },
    PaletteItem {
        name: "Assembly: Add Kinematic Mate Joint",
        category: "Assembly",
        shortcut: "Alt+A M",
        keywords: &[
            "assembly",
            "mate",
            "joint",
            "revolute",
            "prismatic",
            "hinge",
            "slider",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::Assembly;
            state.set_status_message("Configure Kinematic Mate in Assembly Panel");
        }),
    },
    PaletteItem {
        name: "Assembly: Exploded View Disassembly",
        category: "Assembly",
        shortcut: "Alt+A E",
        keywords: &[
            "assembly",
            "exploded",
            "disassembly",
            "animation",
            "trail lines",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::Assembly;
            state.set_status_message("Exploded View Disassembly Active");
        }),
    },
    // --- Technical Drafting & GD&T ---
    PaletteItem {
        name: "Drafting: 2D Multi-View Sheet & GD&T",
        category: "Drafting",
        shortcut: "Alt+D S",
        keywords: &[
            "drafting",
            "drawing",
            "sheet",
            "multi-view",
            "orthographic",
            "hlr",
            "gdt",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::Drafting;
            state.set_status_message("Switched to 2D Technical Drafting Inspector");
        }),
    },
    PaletteItem {
        name: "Drafting: Export Drawing as Vector SVG / DXF",
        category: "Drafting",
        shortcut: "Alt+D E",
        keywords: &[
            "drafting", "export", "svg", "dxf", "vector", "autocad", "drawing",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::Drafting;
            state.set_status_message("Export Technical Drawing Sheet from Drafting Panel");
        }),
    },
];

