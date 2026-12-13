//! Sketch-Based 3D Inflation (Teddy) & Photo-Match Camera Projection (fSpy) Studio Window.
use super::vp_lines::preset_star_contour;

use core_math::Vec2;
use geo_kernel::PhotoMatchResult;
use std::path::PathBuf;


#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SketchPhotoTab {
    #[default]
    TeddyInflate,
    PhotoMatch,
}

#[derive(Clone)]
pub struct SketchPhotoStudioState {
    pub is_open: bool,
    pub tab: SketchPhotoTab,
    // Teddy Sketch-Based Inflation
    pub contour: Vec<Vec2>,
    pub thickness: f32,
    pub rings: usize,
    // fSpy Vanishing-Point Solver + Reference Photo
    pub photo_path: Option<PathBuf>,
    pub photo_tex: Option<egui::TextureHandle>,
    pub show_photo_in_viewport: bool,
    pub photo_opacity: f32,
    pub image_size: [f32; 2],
    /// Normalized [0..1] endpoints for two X-axis and two Z-axis perspective guide lines.
    pub x_line_a: [[f32; 2]; 2],
    pub x_line_b: [[f32; 2]; 2],
    pub z_line_a: [[f32; 2]; 2],
    pub z_line_b: [[f32; 2]; 2],
    pub dragging_handle: Option<(usize, usize)>,
    pub vp1: [f32; 2],
    pub vp2: [f32; 2],
    pub last_solve: Option<PhotoMatchResult>,
    pub status: Option<String>,
}

impl std::fmt::Debug for SketchPhotoStudioState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SketchPhotoStudioState")
            .field("is_open", &self.is_open)
            .field("tab", &self.tab)
            .field("has_photo", &self.photo_tex.is_some())
            .finish()
    }
}

impl Default for SketchPhotoStudioState {
    fn default() -> Self {
        Self {
            is_open: false,
            tab: SketchPhotoTab::TeddyInflate,
            contour: preset_star_contour(),
            thickness: 0.45,
            rings: 5,
            photo_path: None,
            photo_tex: None,
            show_photo_in_viewport: true,
            photo_opacity: 0.45,
            image_size: [1920.0, 1080.0],
            x_line_a: [[0.55, 0.72], [0.22, 0.56]],
            x_line_b: [[0.55, 0.32], [0.22, 0.44]],
            z_line_a: [[0.50, 0.72], [0.80, 0.56]],
            z_line_b: [[0.50, 0.32], [0.80, 0.44]],
            dragging_handle: None,
            vp1: [120.0, 520.0],
            vp2: [1800.0, 520.0],
            last_solve: None,
            status: None,
        }
    }
}
