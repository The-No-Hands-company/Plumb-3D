use super::primitive_params::PrimitiveParams;

/// Selects which standalone Plumb Studio application profile is running on top of the shared shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AppProfile {
    /// Complete unified suite (all modes and tools).
    #[default]
    CompleteSuite,
    /// Standalone Plumb Modeler (`v1.x` line: Object, Edit, Curve, SubD, UVs).
    Modeler,
    /// Standalone Plumb CAD (`v1.x` line: Parametric Sketcher, Assemblies, Drafting, FEA, CAM, Mold).
    Cad,
    /// Standalone Plumb Sculptor (`v2.x` line: Clay Sculpting, DynTopo, MatCap, Object).
    Sculptor,
}

/// Interaction modes for the DCC Suite viewport (Blender / Maya style).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum InteractionMode {
    Object,
    Edit,
    Sculpt,
    WeightPaint,
    VertexPaint,
    TexturePaint,
    Pose,
    CurveEdit,
    Sketch,
}

/// Sub-element selection level in Mesh Edit Mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubElementLevel {
    Vertex,
    Edge,
    Face,
}

/// Interactive snapping targets for 3D element alignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SnapTarget {
    #[default]
    Grid,
    Vertex,
    EdgeMidpoint,
    FaceCenter,
    Perpendicular,
    Tangent,
    ObjectCenter,
    FaceProject,
}

/// Active drafting tool in 2D CAD Constraint Sketcher mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SketchTool {
    #[default]
    Select,
    Line,
    Rectangle,
    Circle,
    Arc,
    Dimension,
}

/// Spline knot and tangent handle selection component.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CurveHandleSelection {
    Knot,
    HandleIn,
    HandleOut,
}

/// Animation timeline visualization mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TimelineViewMode {
    #[default]
    DopeSheet,
    FCurve,
    NlaEditor,
}

/// Weight paint tool modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeightPaintTool {
    Brush,
    LinearGradient,
    NormalizeBrush,
}

/// Reference point alignment mode for Object Align Dialog (3ds Max / Maya).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AlignPosMode {
    Pivot,
    #[default]
    Center,
    Minimum,
    Maximum,
}

/// UV projection mapping algorithms.
#[derive(Debug, Clone, Copy)]
pub enum UVProjectionType {
    Planar(geo_kernel::ProjectionAxis),
    Box,
    Cylindrical(geo_kernel::ProjectionAxis),
    Spherical,
}

/// Side placement for dockable side panels when not using Free-Form Docking.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum PanelSide {
    #[default]
    Left,
    Right,
}

/// Blending mode for shape keys (morph targets).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum ShapeKeyMode {
    /// Each key stores a delta from the Basis shape (Blender default).
    #[default]
    Relative,
    /// Each key stores an absolute vertex position; weights blend between them.
    Absolute,
}

/// Active tab in the right-hand Inspector panel (Blender / Cinema4D style).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum InspectorTab {
    #[default]
    Transform,
    Modifiers,
    Materials,
    Tools,
    ShapeKeys,
    Constraints,
    Physics,
    Assembly,
    Drafting,
    SheetMetal,
    Mechanical,
    Fea,
    Cam,
    DesignTable,
    Generative,
    CadAudit,
    Mold,
    Sdf,
    CornerTable,
    GaussianSplat,
    Meshlet,
    Fracture,
    Radial,
    OpenVdb,
    Differential,
    Bridge,
    Animation,
    BoneDynamics,
    LightGroups,
    Ocean,
    GreasePencil,
    PoseLibrary,
}

/// Recorded parameters of the most recent modeling operation for the interactive "Adjust Last Operation" panel (Blender F9).
#[derive(Debug, Clone)]
pub enum LastOperatorInfo {
    Inset {
        faces: Vec<geo_kernel::FaceKey>,
        thickness: f32,
        factor: f32,
        individual: bool,
        initial_radius: f32,
    },
    Extrude {
        faces: Vec<geo_kernel::FaceKey>,
        distance: f32,
        axis: Option<render_viewport::GizmoAxis>,
    },
    Bevel {
        edges: Vec<geo_kernel::EdgeKey>,
        width: f32,
        segments: usize,
        profile_type: u8,
        tension: f32,
    },
    LoopCut {
        edge: geo_kernel::EdgeKey,
        num_cuts: usize,
        factor: f32,
    },
    AddPrimitive {
        node_id: graph_engine::NodeId,
        params: PrimitiveParams,
    },
    Bridge {
        edges: Vec<geo_kernel::EdgeKey>,
        twist: i32,
        cuts: usize,
    },
}
