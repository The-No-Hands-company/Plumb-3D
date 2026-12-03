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
                ui.label("• Tab: Toggle between Object Mode and Edit Mode (or use Top Ribbon [Object / Edit / Sketch]).");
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

                ui.heading("Non-Destructive Modifiers & OpenVDB Volumetrics");
                ui.label("• Inspector -> Modifiers: Stack Subdivide, Bevel, Mirror, Solidify, Array, Boolean Cut, and VDB Smooth Boolean.");
                ui.label("• Inspector -> Volumes (OpenVDB): Execute Volumetric Remesh, VDB CSG Booleans (SmoothUnion/Union/Diff/Intersect), Hollow Shell, Close Gaps, Despike, Slice Flat Base, Mirror X/Y/Z, and spawn Sphere/Box/Capsule/Torus level-sets.");
                ui.separator();

                ui.heading("Parametric CAD, Assemblies & Alignment");
                ui.label("• S / Sketch Mode: Draw 2D constrained profiles with live DOF, Offset/Fillet/Mirror/Patterns, and Extrude, Revolve 360°, Sweep, or Loft associative solids (saved with .plmb).");
                ui.label("• Top Ribbon Unit Selector / Measure / Section: Switch m / cm / mm / in across Transform & numeric ops, measure 2-point distances, or slice live cross-sections.");
                ui.label("• CAD & Tools -> Mechanical Quick-Starters: Spawn associative Flanged Bracket, Hex Bolt Assembly, or Lofted Transition Duct.");
                ui.label("• Align & Face-Mate: Snap objects flush (Bottom->Top, Left->Right, Front->Back) or snap to nearest target vertex.");
                ui.label("• CAD Design & Analyze Tabs: Assemblies & Mates (with BOM CSV Export), Drawings (SVG/DXF), Sheet Metal, Standard Parts, Design Tables (synced to 3D), FEA, CAM, Mold & CAD Audit.");
                ui.separator();

                ui.heading("UVs, Import, Export & Handoff");
                ui.label("• UV Editor: Unwrap Seams, Pack Islands, Normalize Texel Density & Export PBR Set (Normal/AO/Curvature/Height PNGs).");
                ui.label("• File Menu: Save/Open (.plmb), Import/Export 3MF (.3mf), STEP/IGES (Single & Multi-Body Assembly), STL, OBJ, glTF/GLB, PLY, OpenUSD (.usda), FBX, Alembic (.abc), and G-Code.");
                ui.label("• File -> Send to Plumb Sculptor: Hands off the active model directly to Plumb Sculptor for VDB clay sculpting.");
            });
        });
    state.show_help_dialog = open;
}
