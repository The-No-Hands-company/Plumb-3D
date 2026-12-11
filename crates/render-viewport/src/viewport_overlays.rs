//! Viewport overlay settings: controls which analytical visualizations appear on top
//! of the 3D viewport (normals, face orientation, edge angles, measurements, etc.).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NormalsDisplayMode {
    Vertex,
    Face,
    Both,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MeasurementUnit {
    None,
    Metric,
    Imperial,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverlaySettings {
    // ── Geometry overlays ──────────────────────────────────────────────────
    pub show_wireframe: bool,
    pub wireframe_opacity: f32,

    pub show_face_orientation: bool,
    pub face_front_color: [f32; 4],
    pub face_back_color: [f32; 4],

    pub show_normals: bool,
    pub normals_mode: NormalsDisplayMode,
    pub normals_length: f32,
    pub normals_color: [f32; 4],

    pub show_edge_angles: bool,
    pub edge_angle_threshold_deg: f32,

    pub show_edge_creases: bool,
    pub show_edge_sharps: bool,
    pub show_edge_bevel_weight: bool,
    pub show_seams: bool,

    // ── Analysis overlays ─────────────────────────────────────────────────
    pub show_vertex_ao: bool,
    pub show_curvature: bool,
    pub show_stretch_map: bool,

    // ── Measurement overlays ──────────────────────────────────────────────
    pub measurement_unit: MeasurementUnit,
    pub show_edge_lengths: bool,
    pub show_face_areas: bool,
    pub show_angle: bool,

    // ── Bone/Rig overlays ─────────────────────────────────────────────────
    pub show_bone_names: bool,
    pub show_bone_axes: bool,
    pub show_bone_envelopes: bool,
    pub bone_color_set: u8,

    // ── Camera/Background overlays ────────────────────────────────────────
    pub show_camera_passepartout: bool,
    pub camera_passepartout_alpha: f32,
    pub show_background_images: bool,
    pub background_image_opacity: f32,

    // ── Grid and origin ───────────────────────────────────────────────────
    pub show_grid: bool,
    pub show_floor: bool,
    pub show_axes: bool,
    pub grid_subdivisions: u32,
    pub grid_scale: f32,
    pub show_origin: bool,
    pub show_object_origins: bool,
}

impl Default for OverlaySettings {
    fn default() -> Self {
        Self {
            show_wireframe: false,
            wireframe_opacity: 0.5,
            show_face_orientation: false,
            face_front_color: [0.0, 0.0, 1.0, 0.5],
            face_back_color: [1.0, 0.0, 0.0, 0.5],
            show_normals: false,
            normals_mode: NormalsDisplayMode::Vertex,
            normals_length: 0.1,
            normals_color: [0.3, 0.6, 1.0, 1.0],
            show_edge_angles: false,
            edge_angle_threshold_deg: 30.0,
            show_edge_creases: true,
            show_edge_sharps: true,
            show_edge_bevel_weight: false,
            show_seams: true,
            show_vertex_ao: false,
            show_curvature: false,
            show_stretch_map: false,
            measurement_unit: MeasurementUnit::Metric,
            show_edge_lengths: false,
            show_face_areas: false,
            show_angle: false,
            show_bone_names: true,
            show_bone_axes: false,
            show_bone_envelopes: false,
            bone_color_set: 0,
            show_camera_passepartout: true,
            camera_passepartout_alpha: 0.5,
            show_background_images: true,
            background_image_opacity: 0.5,
            show_grid: true,
            show_floor: true,
            show_axes: true,
            grid_subdivisions: 10,
            grid_scale: 1.0,
            show_origin: true,
            show_object_origins: true,
        }
    }
}

impl OverlaySettings {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns true if any mesh analysis overlay that requires per-frame geometry
    /// processing is active.
    #[must_use]
    pub fn needs_analysis_pass(&self) -> bool {
        self.show_normals
            || self.show_face_orientation
            || self.show_edge_angles
            || self.show_vertex_ao
            || self.show_curvature
            || self.show_stretch_map
    }
}
