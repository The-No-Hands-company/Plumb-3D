//! Custom image-based spherical MatCap loading (`ViewportShadingMode::MatCapCustom`).

use super::definition::AppState;
use std::path::Path;

impl AppState {
    /// Opens a file dialog, then loads the chosen image as the custom MatCap.
    pub fn load_custom_matcap_from_dialog(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("MatCap Image", &["png", "jpg", "jpeg", "webp"])
            .pick_file()
        else {
            return;
        };
        self.load_custom_matcap(&path);
    }

    /// Uploads `path` as the custom MatCap texture and switches the viewport to `MatCapCustom`.
    pub fn load_custom_matcap(&mut self, path: &Path) {
        let Ok(img) = image::open(path) else {
            self.set_status_message("Failed to decode MatCap image");
            return;
        };
        let rgba = img.to_rgba8();
        let (_mc_tex, mc_view) = self.renderer.create_texture_from_rgba(
            rgba.width(),
            rgba.height(),
            &rgba,
            "Custom MatCap",
        );
        let (_nt, norm_view) =
            self.renderer
                .create_texture_from_rgba(1, 1, &[128, 128, 255, 255], "Flat Normal");
        let (_rt, rm_view) =
            self.renderer
                .create_texture_from_rgba(1, 1, &[255, 255, 255, 255], "White RM");
        let bg = self
            .renderer
            .create_pbr_texture_bind_group(&mc_view, &norm_view, &rm_view);
        self.custom_matcap_bind_group = Some(bg);
        self.viewport_shading = render_viewport::ViewportShadingMode::MatCapCustom;
        self.set_status_message(format!("Loaded custom MatCap: {}", path.display()));
    }
}
