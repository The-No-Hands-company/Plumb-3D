pub use render_viewport::TransformOrientation;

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

/// Parametric definitions for live primitive adjustment in the F9 operator panel.
#[derive(Debug, Clone)]
pub enum PrimitiveParams {
    Box {
        width: f32,
        height: f32,
        depth: f32,
        seg_x: u32,
        seg_y: u32,
        seg_z: u32,
    },
    Plane {
        width: f32,
        length: f32,
        sub_x: u32,
        sub_z: u32,
    },
    UvSphere {
        radius: f32,
        segments: u32,
        rings: u32,
    },
    Cylinder {
        radius: f32,
        height: f32,
        segments: u32,
        cap_fill: geo_kernel::CapFillType,
    },
    Cone {
        radius_bottom: f32,
        radius_top: f32,
        height: f32,
        segments: u32,
        cap_fill: geo_kernel::CapFillType,
    },
    Torus {
        major_radius: f32,
        minor_radius: f32,
        major_segments: u32,
        minor_segments: u32,
    },
    Pyramid {
        base_width: f32,
        base_depth: f32,
        height: f32,
    },
    Capsule {
        radius: f32,
        cylinder_height: f32,
        segments: u32,
        hemisphere_rings: u32,
    },
    IcoSphere {
        radius: f32,
        subdivisions: u32,
    },
    PlumbBob {
        segments: usize,
    },
    GeodesicDome {
        radius: f32,
        frequency: u32,
    },
    PipeThread {
        major_diameter: f32,
        pitch: f32,
        thread_length: f32,
        segments_per_turn: u32,
    },
}

impl PrimitiveParams {
    pub fn name(&self) -> &str {
        match self {
            Self::Box { .. } => "Add Box / Cube",
            Self::Plane { .. } => "Add Plane Grid",
            Self::UvSphere { .. } => "Add UV Sphere",
            Self::Cylinder { .. } => "Add Cylinder",
            Self::Cone { .. } => "Add Cone / Frustum",
            Self::Torus { .. } => "Add Torus / Donut",
            Self::Pyramid { .. } => "Add Pyramid",
            Self::Capsule { .. } => "Add Capsule / Pill",
            Self::IcoSphere { .. } => "Add IcoSphere",
            Self::PlumbBob { .. } => "Add Plumb Bob",
            Self::GeodesicDome { .. } => "Add Geodesic Dome",
            Self::PipeThread { .. } => "Add Pipe / Screw Thread",
        }
    }

    pub fn generate_mesh(&self) -> geo_kernel::Mesh {
        match self {
            Self::Box {
                width,
                height,
                depth,
                seg_x,
                seg_y,
                seg_z,
            } => geo_kernel::Primitives::create_box_parametric(
                *width, *height, *depth, *seg_x, *seg_y, *seg_z,
            ),
            Self::Plane {
                width,
                length,
                sub_x,
                sub_z,
            } => geo_kernel::Primitives::create_plane(*width, *length, *sub_x, *sub_z),
            Self::UvSphere {
                radius,
                segments,
                rings,
            } => geo_kernel::Primitives::create_uv_sphere(*radius, *segments, *rings),
            Self::Cylinder {
                radius,
                height,
                segments,
                cap_fill,
            } => geo_kernel::Primitives::create_cylinder_parametric(
                *radius, *height, *segments, *cap_fill,
            ),
            Self::Cone {
                radius_bottom,
                radius_top,
                height,
                segments,
                cap_fill,
            } => geo_kernel::Primitives::create_cone_parametric(
                *radius_bottom,
                *radius_top,
                *height,
                *segments,
                *cap_fill,
            ),
            Self::Torus {
                major_radius,
                minor_radius,
                major_segments,
                minor_segments,
            } => geo_kernel::Primitives::create_torus(
                *major_radius,
                *minor_radius,
                *major_segments,
                *minor_segments,
            ),
            Self::Pyramid {
                base_width,
                base_depth,
                height,
            } => {
                geo_kernel::Primitives::create_pyramid_parametric(*base_width, *base_depth, *height)
            }
            Self::Capsule {
                radius,
                cylinder_height,
                segments,
                hemisphere_rings,
            } => geo_kernel::Primitives::create_capsule(
                *radius,
                *cylinder_height,
                *segments,
                *hemisphere_rings,
            ),
            Self::IcoSphere {
                radius,
                subdivisions,
            } => geo_kernel::Primitives::create_icosphere(*radius, *subdivisions),
            Self::PlumbBob { segments } => {
                geo_kernel::Primitives::create_plumb_bob_detailed(*segments)
            }
            Self::GeodesicDome { radius, frequency } => {
                geo_kernel::Primitives::create_geodesic_dome(*radius, *frequency)
            }
            Self::PipeThread {
                major_diameter,
                pitch,
                thread_length,
                segments_per_turn,
            } => geo_kernel::Primitives::create_pipe_thread(
                *major_diameter,
                *pitch,
                *thread_length,
                *segments_per_turn,
            ),
        }
    }
}

/// Interface layout density setting for screen real estate optimization.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum UiDensity {
    /// Condensed margins and smaller padding for high-density power modeling on laptops.
    Compact,
    /// Ergonomic spacing and legible typography for standard drafting and 4K displays.
    #[default]
    Comfortable,
}

/// Input keymap style preset across 3D navigation and transform operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum KeymapStyle {
    /// Modern Plumb 3D native workflow (W/E/R transforms, Tab toggle, F3 search).
    #[default]
    PlumbStandard,
    /// Industry classic Blender workflow (G Grab, S Scale, R Rotate, Shift+A Add).
    BlenderVeteran,
    /// Studio production Maya workflow (Alt+LMB Orbit, Alt+MMB Pan, W/E/R).
    MayaStudio,
}

/// Multi-element viewport selection tool mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SelectionToolMode {
    /// Rectangular marquee bounding box (Hotkey B).
    #[default]
    Box,
    /// Freehand polygonal lasso lassoing sub-elements (Hotkey Alt+B).
    Lasso,
    /// Continuous circular paint brush selection (Hotkey C / Drag).
    CirclePaint,
}

/// User-defined custom transform orientation (from selected face/edge/normal).
#[derive(Debug, Clone)]
pub struct CustomOrientation {
    pub name: String,
    pub rotation: core_math::Quat,
}

/// Most recently picked Edit-Mode element, used by `TransformPivotMode::ActiveElement`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveSubElement {
    Vertex(geo_kernel::VertexKey),
    Edge(geo_kernel::EdgeKey),
    Face(geo_kernel::FaceKey),
}

/// Transform pivot origin mode in Object and Edit modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TransformPivotMode {
    #[default]
    Median,
    ActiveElement,
    IndividualOrigins,
    Cursor3D,
}

impl TransformPivotMode {
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Median => "Median",
            Self::ActiveElement => "Active",
            Self::IndividualOrigins => "Origins",
            Self::Cursor3D => "3D Cursor",
        }
    }
}

/// Orientation preset for viewport-only orthographic/perspective reference image planes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ReferenceImagePreset {
    #[default]
    Front,
    Back,
    Right,
    Left,
    Top,
    Bottom,
    Custom,
}

impl ReferenceImagePreset {
    #[must_use]
    pub fn default_rotation_deg(self) -> [f32; 3] {
        match self {
            Self::Front => [0.0, 0.0, 0.0],
            Self::Back => [0.0, 180.0, 0.0],
            Self::Right => [0.0, 90.0, 0.0],
            Self::Left => [0.0, -90.0, 0.0],
            Self::Top => [-90.0, 0.0, 0.0],
            Self::Bottom => [90.0, 0.0, 0.0],
            Self::Custom => [0.0, 0.0, 0.0],
        }
    }

    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Front => "Front (+Z)",
            Self::Back => "Back (-Z)",
            Self::Right => "Right (+X)",
            Self::Left => "Left (-X)",
            Self::Top => "Top (+Y)",
            Self::Bottom => "Bottom (-Y)",
            Self::Custom => "Custom",
        }
    }
}

/// Viewport-only reference image plane (non-selectable, excluded from F12 renders).
#[derive(Debug, Clone)]
pub struct ReferenceImagePlane {
    pub id: u64,
    pub name: String,
    pub path: String,
    pub preset: ReferenceImagePreset,
    pub position: [f32; 3],
    pub rotation_deg: [f32; 3],
    pub size: [f32; 2],
    pub opacity: f32,
    pub ortho_only: bool,
    pub show_in_front: bool,
    pub visible: bool,
}

/// Saved viewport camera bookmark for instant angle recall.
#[derive(Debug, Clone)]
pub struct CameraBookmark {
    pub name: String,
    pub target: [f32; 3],
    pub distance: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub fov_y: f32,
    pub is_ortho: bool,
}

/// Freehand 3D viewport Grease Pencil annotation stroke.
#[derive(Debug, Clone)]
pub struct GreaseAnnotationStroke {
    pub points: Vec<core_math::Vec3>,
    pub color: [u8; 4],
    pub width: f32,
}
