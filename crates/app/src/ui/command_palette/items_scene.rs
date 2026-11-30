use super::items::{PaletteAction, PaletteItem};
use crate::ui::theme::ThemePreset;
use crate::ui::workspaces::WorkspaceTemplate;
use render_viewport::ViewportShadingMode;

pub const SCENE_COMMANDS: &[PaletteItem] = &[
    PaletteItem {
        name: "Toggle OpenXR Spatial Computing (VR 6-DoF)",
        category: "View",
        shortcut: "Window > OpenXR",
        keywords: &[
            "xr",
            "openxr",
            "vr",
            "spatial",
            "headset",
            "immersive",
            "vision pro",
            "quest",
        ],
        action: PaletteAction::TriggerAction(|s, _| {
            s.xr_session.is_active = !s.xr_session.is_active;
        }),
    },
    PaletteItem {
        name: "Step Inertial Motion Matching Locomotion",
        category: "Animation",
        shortcut: "Animation > Motion",
        keywords: &[
            "motion matching",
            "locomotion",
            "sprint",
            "run",
            "walk",
            "inertialization",
        ],
        action: PaletteAction::TriggerAction(|s, _| {
            s.motion_matching
                .step(0.016, core_math::Vec2::new(0.0, 1.0));
        }),
    },
    PaletteItem {
        name: "Welcome & Quick-Start Hub",
        category: "App",
        shortcut: "F2",
        keywords: &[
            "welcome",
            "splash",
            "start",
            "templates",
            "new project",
            "hub",
        ],
        action: PaletteAction::OpenWelcomeHub,
    },
    PaletteItem {
        name: "Preferences & UI Density",
        category: "App",
        shortcut: "Ctrl+,",
        keywords: &[
            "preferences",
            "settings",
            "density",
            "keymap",
            "options",
            "configure",
        ],
        action: PaletteAction::OpenPreferences,
    },
    // --- Workspaces ---
    PaletteItem {
        name: "Switch to Layout Workspace",
        category: "Workspace",
        shortcut: "1",
        keywords: &["workspace", "layout"],
        action: PaletteAction::SetWorkspace(WorkspaceTemplate::General),
    },
    PaletteItem {
        name: "Switch to Hard-Surface Workspace",
        category: "Workspace",
        shortcut: "2",
        keywords: &["workspace", "hard-surface"],
        action: PaletteAction::SetWorkspace(WorkspaceTemplate::HardSurface),
    },
    PaletteItem {
        name: "Switch to CAD Precision Workspace",
        category: "Workspace",
        shortcut: "3",
        keywords: &["workspace", "cad"],
        action: PaletteAction::SetWorkspace(WorkspaceTemplate::CadPrecision),
    },
    PaletteItem {
        name: "Switch to Digital Sculpting Workspace",
        category: "Workspace",
        shortcut: "4",
        keywords: &["workspace", "sculpt"],
        action: PaletteAction::SetWorkspace(WorkspaceTemplate::Sculpting),
    },
    PaletteItem {
        name: "Switch to UV & Retopo Workspace",
        category: "Workspace",
        shortcut: "5",
        keywords: &["workspace", "uv"],
        action: PaletteAction::SetWorkspace(WorkspaceTemplate::UvRetopo),
    },
    PaletteItem {
        name: "Switch to LookDev Workspace",
        category: "Workspace",
        shortcut: "6",
        keywords: &["workspace", "lookdev"],
        action: PaletteAction::SetWorkspace(WorkspaceTemplate::LookDev),
    },
    // --- Procedural Generation & Bio ---
    PaletteItem {
        name: "Spawn Procedural Oak Tree (L-System)",
        category: "Add",
        shortcut: "Add > Bio",
        keywords: &[
            "tree",
            "lsystem",
            "plant",
            "organic",
            "foliage",
            "procedural",
        ],
        action: PaletteAction::TriggerAction(|_, a| {
            if let Ok(m) =
                geo_kernel::LSystem::from_preset(geo_kernel::LSystemPreset::OakTree).generate_mesh()
            {
                a.spawn_mesh = Some(("OakTree", m));
            }
        }),
    },
    PaletteItem {
        name: "Spawn Biomechanical Conduit (L-System)",
        category: "Add",
        shortcut: "Add > Bio",
        keywords: &[
            "conduit",
            "pipe",
            "cable",
            "biomechanical",
            "sci-fi",
            "lsystem",
        ],
        action: PaletteAction::TriggerAction(|_, a| {
            if let Ok(m) = geo_kernel::LSystem::from_preset(
                geo_kernel::LSystemPreset::SciFiBiomechanicalConduit,
            )
            .generate_mesh()
            {
                a.spawn_mesh = Some(("BioConduit", m));
            }
        }),
    },
    PaletteItem {
        name: "Spawn Geodesic Dome",
        category: "Add",
        shortcut: "Add > Mesh",
        keywords: &["geodesic", "dome", "hemisphere", "sphere", "architecture"],
        action: PaletteAction::TriggerAction(|_, a| {
            a.spawn_mesh = Some((
                "GeodesicDome",
                geo_kernel::Primitives::create_geodesic_dome(2.0, 2),
            ));
        }),
    },
    PaletteItem {
        name: "Spawn Pipe / Screw Thread",
        category: "Add",
        shortcut: "Add > Mesh",
        keywords: &["pipe", "thread", "screw", "helix", "cad", "mechanical"],
        action: PaletteAction::TriggerAction(|_, a| {
            a.spawn_mesh = Some((
                "PipeThread",
                geo_kernel::Primitives::create_pipe_thread(1.2, 0.3, 2.0, 16),
            ));
        }),
    },
    // --- Themes ---
    PaletteItem {
        name: "Theme: Plumb Slate (Default Gold)",
        category: "Theme",
        shortcut: "",
        keywords: &["theme", "slate", "dark", "gold", "default"],
        action: PaletteAction::SetTheme(ThemePreset::PlumbSlate),
    },
    PaletteItem {
        name: "Theme: Blender Charcoal",
        category: "Theme",
        shortcut: "",
        keywords: &["theme", "blender", "charcoal", "cyan"],
        action: PaletteAction::SetTheme(ThemePreset::BlenderDark),
    },
    PaletteItem {
        name: "Theme: Maya Neutral Gray",
        category: "Theme",
        shortcut: "",
        keywords: &["theme", "maya", "gray", "orange"],
        action: PaletteAction::SetTheme(ThemePreset::MayaGray),
    },
    PaletteItem {
        name: "Theme: CAD Blueprint Navy",
        category: "Theme",
        shortcut: "",
        keywords: &["theme", "cad", "blueprint", "navy", "cyan"],
        action: PaletteAction::SetTheme(ThemePreset::CadBlueprint),
    },
    PaletteItem {
        name: "Theme: Paper Light Drafting",
        category: "Theme",
        shortcut: "",
        keywords: &["theme", "light", "white", "paper", "drafting", "daylight"],
        action: PaletteAction::SetTheme(ThemePreset::PaperLight),
    },
    // --- Viewport Toggles ---
    PaletteItem {
        name: "Toggle Viewport Wireframe Overlay",
        category: "Viewport",
        shortcut: "Shift+Z",
        keywords: &["wireframe", "edges", "overlay", "lines"],
        action: PaletteAction::ToggleWireframe,
    },
    PaletteItem {
        name: "Toggle Construction Grid",
        category: "Viewport",
        shortcut: "G",
        keywords: &["grid", "ground plane", "axes", "floor"],
        action: PaletteAction::ToggleGrid,
    },
    PaletteItem {
        name: "Toggle Transform Snapping",
        category: "Viewport",
        shortcut: "Shift+Tab",
        keywords: &["snap", "grid snap", "magnet", "align to vertex"],
        action: PaletteAction::ToggleSnap,
    },
    PaletteItem {
        name: "Viewport Shading: MatCap Clay",
        category: "Shading",
        shortcut: "",
        keywords: &["matcap", "clay", "sculpt", "shading"],
        action: PaletteAction::SetShading(ViewportShadingMode::MatCapClay),
    },
    PaletteItem {
        name: "Viewport Shading: Studio",
        category: "Shading",
        shortcut: "",
        keywords: &["studio", "default shading", "smooth"],
        action: PaletteAction::SetShading(ViewportShadingMode::Studio),
    },
    PaletteItem {
        name: "Viewport Shading: Zebra Surfacing",
        category: "Shading",
        shortcut: "",
        keywords: &[
            "zebra",
            "reflection lines",
            "class-a",
            "surfacing",
            "continuity",
        ],
        action: PaletteAction::SetShading(ViewportShadingMode::Zebra),
    },
    PaletteItem {
        name: "Viewport Shading: Gaussian Curvature Heatmap",
        category: "Shading",
        shortcut: "",
        keywords: &[
            "gaussian",
            "curvature",
            "heatmap",
            "diagnostics",
            "inflection",
            "class-a",
        ],
        action: PaletteAction::SetShading(ViewportShadingMode::GaussianCurvature),
    },
    PaletteItem {
        name: "Viewport Shading: Mean Curvature Heatmap",
        category: "Shading",
        shortcut: "",
        keywords: &[
            "mean",
            "curvature",
            "heatmap",
            "diagnostics",
            "laplacian",
            "class-a",
        ],
        action: PaletteAction::SetShading(ViewportShadingMode::MeanCurvature),
    },
    // --- Advanced Retopology & Pixar SubD Limit ---
    PaletteItem {
        name: "Mesh: Field-Aligned Quad Remesh",
        category: "Modeling",
        shortcut: "Mesh > Remesh",
        keywords: &[
            "quad",
            "remesh",
            "retopology",
            "field",
            "curvature",
            "zremesher",
            "instant meshes",
            "flow",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            if let Some(sel_id) = state.selected_node {
                let settings = geo_kernel::FieldRemeshSettings {
                    target_edge_length: state.field_remesh_edge_len,
                    curvature_influence: state.field_remesh_curvature_influence,
                    smooth_passes: 4,
                };
                let cmd = Box::new(crate::commands::FieldRemeshCommand::new(sel_id, settings));
                let _ = state.history.execute(cmd, &mut state.scene);
                state.sync_gpu_meshes();
                state.set_status_message("Mesh remeshed to field-aligned quads.");
            }
        }),
    },
    PaletteItem {
        name: "Mesh: Evaluate SubD Limit Surface",
        category: "Modeling",
        shortcut: "Mesh > SubD",
        keywords: &[
            "subd",
            "subdivision",
            "limit",
            "surface",
            "pixar",
            "opensubdiv",
            "stencil",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            if let Some(sel_id) = state.selected_node {
                let cmd = Box::new(crate::commands::SubdLimitCommand::new(sel_id));
                let _ = state.history.execute(cmd, &mut state.scene);
                state.sync_gpu_meshes();
                state.set_status_message("Mesh projected to exact Pixar SubD limit surface.");
            }
        }),
    },
    PaletteItem {
        name: "Viewport Shading: Live Path Tracer",
        category: "Shading",
        shortcut: "F12",
        keywords: &[
            "render",
            "path tracer",
            "raytracing",
            "production renderer",
            "global illumination",
        ],
        action: PaletteAction::SetShading(ViewportShadingMode::Rendered),
    },
    PaletteItem {
        name: "Direct PBR Snapshot Render",
        category: "Rendering",
        shortcut: "F11",
        keywords: &[
            "render", "snapshot", "pbr", "instant", "hardware", "viewport",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.production_render.engine = crate::ui::render_dialog::RenderEngine::DirectPbr;
            state.production_render.show_dialog = true;
            crate::ui::render_dialog::start_production_render(state);
        }),
    },
    // --- Help ---
    PaletteItem {
        name: "User Manual & Shortcuts Guide",
        category: "Help",
        shortcut: "F1",
        keywords: &["help", "manual", "guide", "documentation", "shortcuts"],
        action: PaletteAction::OpenHelp(0),
    },
    PaletteItem {
        name: "Beginner Interactive Tutorials",
        category: "Help",
        shortcut: "F1 -> Tab 1",
        keywords: &["beginner", "tutorial", "first time", "learning", "start"],
        action: PaletteAction::OpenHelp(1),
    },
    // --- Sheet Metal & CNC Manufacturing ---
    PaletteItem {
        name: "Sheet Metal: DIN 6935 K-Factor Flanges",
        category: "CAD",
        shortcut: "Inspector > Sheet Metal",
        keywords: &[
            "sheet metal",
            "flange",
            "k-factor",
            "bend",
            "din 6935",
            "cad",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::SheetMetal;
            state.set_status_message("Switched to Sheet Metal & CNC Manufacturing Inspector");
        }),
    },
    PaletteItem {
        name: "Sheet Metal: 1-Click Flat-Pattern Unfolding (DXF/SVG)",
        category: "CAD",
        shortcut: "Inspector > Sheet Metal",
        keywords: &[
            "unfold",
            "flat pattern",
            "cnc",
            "sheet metal",
            "dxf",
            "svg",
            "laser cut",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::SheetMetal;
            state.set_status_message("Unfold Sheet Metal Flat Pattern for CNC fabrication");
        }),
    },
    // --- Mechanical Parts & Fasteners ---
    PaletteItem {
        name: "Mechanical: Parametric Fasteners (Bolts, Nuts, Washers)",
        category: "CAD",
        shortcut: "Inspector > Mechanical",
        keywords: &[
            "bolt", "screw", "nut", "washer", "fastener", "metric", "iso", "shcs",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::Mechanical;
            state.set_status_message("Switched to Mechanical Fasteners Inspector");
        }),
    },
    PaletteItem {
        name: "Mechanical: Involute Gears (Spur, Helical, Bevel)",
        category: "CAD",
        shortcut: "Inspector > Mechanical",
        keywords: &[
            "gear",
            "involute",
            "spur",
            "helical",
            "bevel",
            "transmission",
            "teeth",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::Mechanical;
            state.set_status_message("Switched to Involute Gear Generator Inspector");
        }),
    },
    PaletteItem {
        name: "Mechanical: Roller Chain Sprockets (ANSI #25-#60)",
        category: "CAD",
        shortcut: "Inspector > Mechanical",
        keywords: &[
            "sprocket",
            "roller chain",
            "ansi",
            "chain drive",
            "transmission",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::Mechanical;
            state.set_status_message("Switched to Roller Chain Sprocket Generator Inspector");
        }),
    },
    // --- FEA Structural Analysis ---
    PaletteItem {
        name: "FEA: Linear Elasticity & Von Mises Stress Simulation",
        category: "Simulation",
        shortcut: "Inspector > FEA",
        keywords: &[
            "fea",
            "stress",
            "von mises",
            "finite element",
            "elasticity",
            "deflection",
            "safety",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::Fea;
            state.set_status_message("Switched to FEA Structural Simulation Inspector");
        }),
    },
    // --- CAM & CNC G-Code Toolpath Generator ---
    PaletteItem {
        name: "CAM: CNC G-Code Toolpath Generator",
        category: "Manufacturing",
        shortcut: "Inspector > CAM",
        keywords: &[
            "cam",
            "cnc",
            "gcode",
            "g-code",
            "toolpath",
            "mill",
            "milling",
            "router",
            "post-processor",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::Cam;
            state.set_status_message("Switched to CAM & CNC Toolpath Inspector");
        }),
    },
    PaletteItem {
        name: "CAM: 3D Contoured Ball-End Surfacing",
        category: "Manufacturing",
        shortcut: "Inspector > CAM",
        keywords: &[
            "surfacing",
            "ball mill",
            "3d surfacing",
            "scallop",
            "contour",
            "finish pass",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::Cam;
            state.set_status_message("Switched to CAM 3D Contoured Surfacing");
        }),
    },
    PaletteItem {
        name: "CAM: 2.5D Adaptive Clearing Roughing",
        category: "Manufacturing",
        shortcut: "Inspector > CAM",
        keywords: &[
            "adaptive", "clearing", "roughing", "pocket", "stepdown", "stepover",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::Cam;
            state.set_status_message("Switched to CAM 2.5D Adaptive Roughing");
        }),
    },
    PaletteItem {
        name: "CAM: Peck Drilling Canned Cycle",
        category: "Manufacturing",
        shortcut: "Inspector > CAM",
        keywords: &["drill", "drilling", "peck", "canned cycle", "g83", "hole"],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::Cam;
            state.set_status_message("Switched to CAM Peck Drilling");
        }),
    },
    // --- Parametric Design Tables & Global Expression Variables ---
    PaletteItem {
        name: "Design Tables: Parametric Part Configurations & Variables",
        category: "CAD",
        shortcut: "Inspector > Variables",
        keywords: &[
            "variables",
            "design table",
            "expressions",
            "parameters",
            "formulas",
            "configurations",
            "variants",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::DesignTable;
            state.set_status_message("Switched to Design Tables & Variables Inspector");
        }),
    },
    PaletteItem {
        name: "Design Tables: Import CSV Part Family Table",
        category: "CAD",
        shortcut: "Inspector > Variables",
        keywords: &[
            "csv",
            "import",
            "design table",
            "part family",
            "configurations",
            "excel",
            "sheets",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::DesignTable;
            state.set_status_message("Switched to Design Table CSV Import");
        }),
    },
    // --- Generative Design & Topology Optimization ---
    PaletteItem {
        name: "Generative: SIMP Topology Optimization",
        category: "Generative",
        shortcut: "Inspector > Generative",
        keywords: &[
            "generative",
            "topology optimization",
            "simp",
            "compliance",
            "lightweight",
            "weight reduction",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::Generative;
            state.set_status_message("Switched to Generative Design Inspector");
        }),
    },
    PaletteItem {
        name: "Generative: Extract Organic Solid Mesh",
        category: "Generative",
        shortcut: "Inspector > Generative",
        keywords: &[
            "reconstruct",
            "organic",
            "solid",
            "iso-surface",
            "smooth",
            "bracket",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::Generative;
            state.set_status_message("Switched to Generative Solid Mesh Extraction");
        }),
    },
    PaletteItem {
        name: "Generative: Extract Organic Lattice Struts",
        category: "Generative",
        shortcut: "Inspector > Generative",
        keywords: &[
            "lattice",
            "infill",
            "struts",
            "gyroid",
            "porous",
            "lightweight",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::Generative;
            state.set_status_message("Switched to Generative Lattice Extraction");
        }),
    },
    // --- CAD Certification & Quality Audit ---
    PaletteItem {
        name: "CAD: Solid Certification & Watertightness Audit",
        category: "CAD Audit",
        shortcut: "Inspector > Audit",
        keywords: &[
            "cad",
            "audit",
            "certify",
            "watertight",
            "manifold",
            "quality",
            "sliver",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::CadAudit;
            state.set_status_message("Switched to CAD Solid Certification Inspector");
        }),
    },
    PaletteItem {
        name: "CAD: Physical Mass Properties & Inertia Tensor",
        category: "CAD Audit",
        shortcut: "Inspector > Audit",
        keywords: &[
            "mass",
            "volume",
            "inertia",
            "center of mass",
            "cog",
            "weight",
            "density",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::CadAudit;
            state.set_status_message("Switched to CAD Mass Properties Inspector");
        }),
    },
    PaletteItem {
        name: "CAD: Analyze Assembly Kinematic Mobility",
        category: "Assembly",
        shortcut: "Inspector > Audit",
        keywords: &[
            "mobility",
            "grubler",
            "kutzbach",
            "dof",
            "degrees of freedom",
            "mechanism",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::CadAudit;
            state.set_status_message("Switched to Kinematic Mobility Analysis");
        }),
    },
    PaletteItem {
        name: "CAD: Run Geometric Kernel Benchmark Telemetry",
        category: "Diagnostics",
        shortcut: "Inspector > Audit",
        keywords: &[
            "benchmark",
            "telemetry",
            "performance",
            "speed",
            "fea",
            "cam",
            "simp",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::CadAudit;
            state.set_status_message("Switched to Kernel Benchmark Telemetry");
        }),
    },
    // --- Mold & Die Tooling Design ---
    PaletteItem {
        name: "Mold: Draft Angle Analysis & Diagnostics",
        category: "Tooling",
        shortcut: "Inspector > Mold",
        keywords: &[
            "mold",
            "draft",
            "angle",
            "die",
            "undercut",
            "tooling",
            "injection",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::Mold;
            state.set_status_message("Switched to Mold Draft Angle Inspector");
        }),
    },
    PaletteItem {
        name: "Mold: Extract Silhouette Parting Lines",
        category: "Tooling",
        shortcut: "Inspector > Mold",
        keywords: &["parting", "line", "silhouette", "split", "mold", "loop"],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::Mold;
            state.set_status_message("Switched to Parting Line Extractor");
        }),
    },
    PaletteItem {
        name: "Mold: Generate Core & Cavity Mold Plates",
        category: "Tooling",
        shortcut: "Inspector > Mold",
        keywords: &[
            "core",
            "cavity",
            "mold",
            "plates",
            "shrinkage",
            "ejection",
            "die",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::Mold;
            state.set_status_message("Switched to Core & Cavity Mold Block Splitter");
        }),
    },
    // --- SDF Implicit Modeling & Dual Contouring ---
    PaletteItem {
        name: "SDF: Implicit Distance Field Modeler",
        category: "Modeling",
        shortcut: "Inspector > SDF",
        keywords: &[
            "sdf", "implicit", "distance", "field", "csg", "smooth", "boolean",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::Sdf;
            state.set_status_message("Switched to SDF Implicit Modeler");
        }),
    },
    PaletteItem {
        name: "SDF: Dual Contouring Isosurface Extraction",
        category: "Modeling",
        shortcut: "Inspector > SDF",
        keywords: &[
            "dual",
            "contouring",
            "qef",
            "sharp",
            "features",
            "isosurface",
            "mesh",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::Sdf;
            state.set_status_message("Switched to Dual Contouring Settings");
        }),
    },
    // --- Corner-Table Sculpting & DynTopo ---
    PaletteItem {
        name: "Sculpt: Corner-Table DynTopo Clay",
        category: "Sculpting",
        shortcut: "Inspector > Clay",
        keywords: &[
            "corner", "table", "dyntopo", "clay", "sculpt", "dense", "remesh",
        ],
        action: PaletteAction::TriggerAction(|state, _| {
            state.inspector_tab = crate::types::InspectorTab::CornerTable;
            state.set_status_message("Switched to Corner-Table DynTopo Sculpting");
        }),
    },
];
