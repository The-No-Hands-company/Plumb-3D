use super::super::items::{PaletteAction, PaletteItem};

pub(super) const PART_B: &[PaletteItem] = &[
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
