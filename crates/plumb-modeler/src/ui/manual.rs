//! Dedicated Modeler-Native F1 Manual & Shortcut Reference.

use app::state::AppState;

/// Renders the Plumb Modeler User Manual & Shortcut Reference window (`F1`).
pub fn draw_modeler_manual(state: &mut AppState) {
    if !state.show_help_dialog {
        return;
    }

    let ctx = state.egui_ctx.clone();
    let mut open = state.show_help_dialog;
    egui::Window::new("Plumb Modeler Manual & Shortcuts (F1)")
        .open(&mut open)
        .default_size([560.0, 500.0])
        .resizable(true)
        .show(&ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.heading("Viewport & Navigation");
                ui.label("• Tab: Toggle between Object Mode and Edit Mode (or use Top Ribbon [Object / Edit / Curve]).");
                ui.label("• Middle-Drag / Alt+Left-Drag: Orbit viewport | Shift+Middle-Drag: Pan | Scroll: Zoom.");
                ui.label("• Top-Right Orbit Compass: Drag to orbit; click X/Y/Z bubbles to snap views; [Persp/Ortho] & [Fit].");
                ui.label("• Ctrl + Space / Ctrl + P: Command Palette | F2: Welcome & Starter Hub.");
                ui.separator();

                ui.heading("Object & Edit Mode Modeling");
                ui.label("• 1 / 2 / 3 (in Edit Mode): Switch between Vertex, Edge, and Face selection.");
                ui.label("• G / R / S: Grab, Rotate, Scale (press G in Object Mode for exact numeric Move/Rot°/Scale input) | X / Y / Z: Constrain to axis.");
                ui.label("• E: Extrude | I: Inset Faces | Ctrl+B: Bevel | Ctrl+R: Loop Cut | K: Knife | RMB / Ctrl+Space: Modal Bevel / Inset / Solidify / Loop Cut / Edge Slide.");
                ui.label("• BoxCutter: Press [V] while cutting to toggle VDB Smooth Boolean mode.");
                ui.label("• B: Box Select | A / Alt+A: Select All / Deselect All | Ctrl+Z / Ctrl+Y: Undo / Redo.");
                ui.separator();

                ui.heading("Non-Destructive Modifiers, Alignment & OpenVDB");
                ui.label("• Inspector -> Modifiers: Stack Subdivide, Bevel, Mirror, Array, Solidify, Boolean Cut, Skin (LBS/DQS), and VDB Smooth Boolean.");
                ui.label("• Align & Face-Mate (Alt+M): Snap objects flush (Bottom->Top, Left->Right, Front->Back) or snap to nearest target vertex.");
                ui.separator();

                ui.heading("UVs, Game Export & Handoff");
                ui.label("• UV Editor: Unwrap Seams, Pack Islands, Normalize Texel Density & Export PBR Set (Normal/AO/Curvature/Height PNGs).");
                ui.label("• File Menu: Save/Open (.plmb), Export Skinned/Vertex-Colored GLB (.glb), glTF, OBJ, FBX, PLY, 3MF, STL, and OpenUSD (.usda).");
                ui.label("• File -> Send to Plumb Sculptor / Plumb CAD: Hands off the active model directly via .plmb.");
            });
        });
    state.show_help_dialog = open;
}
