

/// Interface layout density setting for screen real estate optimization.
/// Selects which standalone Plumb Studio application profile is running on top of the shared shell.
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
