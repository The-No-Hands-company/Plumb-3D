//! Dedicated Sculptor-Native F1 Manual & Shortcut Reference.

use app::state::AppState;

/// Renders the Sculptor-only User Manual & Shortcut Reference window (`F1`).
pub fn draw_sculptor_manual(state: &mut AppState) {
    if !state.show_help_dialog {
        return;
    }

    let ctx = state.egui_ctx.clone();
    let mut open = state.show_help_dialog;
    egui::Window::new("Plumb Sculptor Manual & Shortcuts (F1)")
        .open(&mut open)
        .default_size([540.0, 480.0])
        .resizable(true)
        .show(&ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.heading("Camera & Orbit Navigation");
                ui.label("• Tab or Top Bar [Sculpt / Orbit]: Toggle between Sculpt mode and free Orbit mode.");
                ui.label("• Alt + Left-Drag: Orbit around the clay anytime without leaving Sculpt mode.");
                ui.label("• Left-Drag Empty Space: Orbit when clicking outside the sculpture.");
                ui.label("• Middle-Drag / Shift+Middle-Drag: Pan viewport | Scroll: Zoom.");
                ui.label("• Top-Right Orbit Compass: Drag to orbit; click X/Y/Z bubbles to snap views; [Persp/Ortho] & [Fit].");
                ui.separator();

                ui.heading("Sculpting Brushes & Strokes");
                ui.label("• Spacebar or Right-Click: Open Quick Radial Brush & Tool HUD.");
                ui.label("• Hold Ctrl while stroking: Invert brush direction (push <-> pull / mask <-> unmask).");
                ui.label("• Hold Shift while stroking: Temporary Smooth.");
                ui.label("• [ / ]: Decrease / Increase brush radius.");
                ui.label("• Shift + [ / ]: Decrease / Increase brush strength.");
                ui.label("• Ctrl + Z / Ctrl + Y: Full Sculpt-Stroke Undo / Redo.");
                ui.separator();

                ui.heading("Stabilizer, Stencil & Symmetry");
                ui.label("• Shift + L: Toggle LazyMouse leash stabilizer.");
                ui.label("• Shift + S: Toggle Screen-Space Stencil projection.");
                ui.label("• Top Bar [X / Y / Z / Rad]: Mirror or radial symmetry around the clay.");
                ui.separator();

                ui.heading("Layers, Morph, Masking & PolyPaint");
                ui.label("• Studio -> Layers: Create non-destructive Sculpt Layers, blend intensity/mode, flatten, or snapshot Morph Targets.");
                ui.label("• Studio -> Mask/Paint: Invert, Clear, Smooth, Blur, Grow, Shrink, Cavity/Convexity masks & live PolyPaint strokes.");
                ui.separator();

                ui.heading("VDB Volumetric Clay, DynTopo, Multires & SubTools");
                ui.label("• VDB Clay (Top Bar / Studio -> DynTopo): Sculpts directly in a sparse 3D OpenVDB SDF grid with radial/mirror symmetry, Clay/Inflate/Fill/Terrace/Ridge/Rake/SnakeHook brushes, Smooth/Dilate/Erode/CloseGaps/Despike/Hollow/Symmetrize X/Y/Z/Slice Flat Base/Cavity AO, Step Finer & CSG stamps.");
                ui.label("• DynTopo (Studio -> DynTopo): Subdivides/collapses triangles live as you sculpt.");
                ui.label("• Voxel Remesh, Decimate (50%/25%), Symmetrize, Mesh Repair & Multiresolution Subdivision: Undoable topology tools.");
                ui.label("• Studio -> Clay (SubTools): Append clay primitives, toggle visibility, duplicate, Extract Masked Shell, or VDB Smooth Union / Subtract visible SubTools.");
                ui.label("• Clay Tab / Top Bar: Switch MatCap Clay, Red Wax, Chrome, Studio, or PBR, and toggle optional WF (Wireframe).");
            });
        });
    state.show_help_dialog = open;
}
