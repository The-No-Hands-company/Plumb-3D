//! Beginner-Friendly Quick Add & Edit Mode Tool Helpers for the Left Tool Strip.

use geo_kernel::{Primitives, ShellSettings};
use graph_engine::NodeData;

use crate::commands::{
    CleanDegenerateCommand, DissolveEdgeCommand, DissolveFacesCommand,
    FlipNormalsCommand, MarkSeamCommand, MergeVerticesCommand,
    PlanarSplitFaceCommand, PlanarSplitShape, PokeFaceCommand, RecalculateNormalsCommand,
    SeparateFacesCommand, ShellSolidCommand, SlideEdgesCommand, SmartUvProjectCommand,
    TriangulateCommand, UnwrapSeamsCommand,
};
use crate::state::AppState;
use crate::types::{InteractionMode, SubElementLevel};
use crate::ui::actions::spawning::spawn_primitive_node;
use crate::ui::icons::{icon_strip_button, IconType};

/// Renders a "+ Add" popup button directly in the Left Tool Strip so beginners
/// can spawn starter shapes without hunting through the top menu bar.
pub fn render_quick_add_menu(state: &mut AppState, ui: &mut egui::Ui, btn_w: f32) {
    let mut spawn: Option<(&'static str, geo_kernel::Mesh)> = None;
    ui.menu_button("+ Add", |ui| {
        ui.set_min_width(155.0);
        ui.label(
            egui::RichText::new("Starter Shapes")
                .small()
                .strong()
                .color(egui::Color32::from_rgb(226, 179, 87)),
        );
        ui.separator();
        if ui
            .button("Cube / Box")
            .on_hover_text("Great starting block for walls, pillars, tombstones, and crosses.")
            .clicked()
        {
            spawn = Some(("Cube", Primitives::create_cube(2.0)));
            ui.close_menu();
        }
        if ui
            .button("Plane / Ground")
            .on_hover_text("Flat surface for floors, yards, and terrain.")
            .clicked()
        {
            spawn = Some(("Plane", Primitives::create_plane(4.0, 4.0, 4, 4)));
            ui.close_menu();
        }
        if ui
            .button("Cylinder")
            .on_hover_text("Round pillar, tower, pipe, or tree trunk.")
            .clicked()
        {
            spawn = Some(("Cylinder", Primitives::create_cylinder(1.0, 2.5, 16)));
            ui.close_menu();
        }
        if ui
            .button("Sphere")
            .on_hover_text("Round ball for domes, planets, or sculpting clay.")
            .clicked()
        {
            spawn = Some(("Sphere", Primitives::create_uv_sphere(1.2, 16, 16)));
            ui.close_menu();
        }
        if ui
            .button("Cone")
            .on_hover_text("Pointed roof, spire, or spike.")
            .clicked()
        {
            spawn = Some(("Cone", Primitives::create_cone(1.2, 2.5, 16)));
            ui.close_menu();
        }
        if ui
            .button("Pyramid")
            .on_hover_text("Four-sided pyramid or obelisk cap.")
            .clicked()
        {
            spawn = Some(("Pyramid", Primitives::create_pyramid(2.0, 2.5)));
            ui.close_menu();
        }
        if ui
            .button("Torus / Ring")
            .on_hover_text("Donut or ring shape.")
            .clicked()
        {
            spawn = Some(("Torus", Primitives::create_torus(1.5, 0.4, 24, 16)));
            ui.close_menu();
        }
        ui.separator();
        if ui.button("3D Curve (Pen)").on_hover_text("Enter Curve Edit mode with the Bezier Pen active.").clicked() {
            state.interaction_mode = InteractionMode::CurveEdit;
            state.curve_pen_active = true;
            state.curve_pen_points.clear();
            ui.close_menu();
        }
        if ui.button("2D Sketch").on_hover_text("Enter 2D Sketch mode to draw and extrude profiles.").clicked() {
            state.interaction_mode = InteractionMode::Sketch;
            ui.close_menu();
        }
        if ui.button("3D Block Text").on_hover_text("Spawn extruded 3D geometric block text.").clicked() {
            spawn = Some((
                "Text3D",
                geo_kernel::primitives::create_block_text("PLUMB 3D", 1.0, 0.2),
            ));
            ui.close_menu();
        }
        if ui.button("B-Mesh Character Blockout...").on_hover_text("Open Dust3D-style Skeleton-to-Base-Mesh generator with auto-rigging & UVs.").clicked() {
            state.bmesh_blockout.show_window = true;
            ui.close_menu();
        }
        if ui.button("Heightmap Mesh (PNG/JPG)...").on_hover_text("Generate a displaced 3D mesh from a grayscale heightmap image.").clicked() {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Heightmap Images", &["png", "jpg", "jpeg", "webp"])
                .pick_file()
            {
                if let Ok(img) = image::open(&path) {
                    let rgba = img.to_rgba8();
                    let (w, h) = rgba.dimensions();
                    if let Ok(mesh) = geo_kernel::io::mesh_from_heightmap_rgba(w, h, rgba.as_raw(), 6.0, 1.5, 96) {
                        spawn = Some(("Heightmap", mesh));
                    }
                }
            }
            ui.close_menu();
        }
        ui.separator();
        ui.menu_button("Reference Image", |ui| {
            for (lbl, preset) in [
                ("Front (+Z)", crate::types::ReferenceImagePreset::Front),
                ("Side / Right (+X)", crate::types::ReferenceImagePreset::Right),
                ("Top (+Y)", crate::types::ReferenceImagePreset::Top),
            ] {
                if ui.button(lbl).clicked() {
                    crate::ui::inspector::reference_images::open_reference_dialog(state, preset);
                    ui.close_menu();
                }
            }
        });
    })
    .response
    .on_hover_text("Add a new 3D shape (Cube, Plane, Cylinder, Sphere...)");

    if let Some((name, mesh)) = spawn {
        state.interaction_mode = InteractionMode::Object;
        spawn_primitive_node(state, name, mesh);
        state.set_status_message(format!(
            "Added {}! Use Move (W) / Scale (R), or click 'Edit Shape' to model it.",
            name
        ));
    }
    let _ = btn_w;
}

/// Renders core polygon modeling tools directly in the Left Tool Strip when in Edit Mode.
pub fn render_edit_mode_tools(state: &mut AppState, ui: &mut egui::Ui, btn_w: f32) {
    ui.label(
        egui::RichText::new("PICK")
            .size(10.0)
            .strong()
            .color(egui::Color32::from_rgb(150, 165, 185)),
    );
    ui.horizontal(|ui| {
        if ui
            .selectable_label(state.sub_element_level == SubElementLevel::Vertex, "1:V")
            .on_hover_text("Vertex Mode (1): Pick corner points.")
            .clicked()
        {
            state.sub_element_level = SubElementLevel::Vertex;
        }
        if ui
            .selectable_label(state.sub_element_level == SubElementLevel::Edge, "2:E")
            .on_hover_text("Edge Mode (2): Pick lines/edges (great for Bevel).")
            .clicked()
        {
            state.sub_element_level = SubElementLevel::Edge;
        }
        if ui
            .selectable_label(state.sub_element_level == SubElementLevel::Face, "3:F")
            .on_hover_text("Face Mode (3): Pick flat surfaces (great for Extrude/Inset).")
            .clicked()
        {
            state.sub_element_level = SubElementLevel::Face;
        }
    });
    ui.horizontal(|ui| {
        ui.toggle_value(&mut state.proportional_editing, "Soft (O)")
            .on_hover_text("Proportional Editing (O)\nMove nearby vertices with smooth falloff.");
        ui.toggle_value(&mut state.x_mirror_editing, "Sym X")
            .on_hover_text("Live X-Mirror Symmetry Editing\nDragging vertices, edges, or faces mirrors across X = 0.");
    });
    ui.toggle_value(&mut state.on_cage_subd, "On Cage (SubD)")
        .on_hover_text("Project Edit Mode vertices, edges, faces, and picking directly onto the smoothed Catmull-Clark surface.");
    if state.proportional_editing {
        ui.add(egui::DragValue::new(&mut state.proportional_radius).speed(0.05).range(0.1..=10.0).prefix("Soft R "));
    }

    ui.separator();
    ui.label(
        egui::RichText::new("SHAPE")
            .size(10.0)
            .strong()
            .color(egui::Color32::from_rgb(226, 179, 87)),
    );

    if icon_strip_button(ui, btn_w, IconType::Extrude, "Extrude", state.extrude_modal_active, "Extrude (E)\nPull selected face(s) outward or inward to add depth or arms (like a cross).").clicked() {
        toggle_extrude(state);
    }
    if icon_strip_button(ui, btn_w, IconType::Inset, "Inset", state.inset_modal_active, "Inset (I)\nCreate a smaller inner frame inside a selected face.").clicked() {
        toggle_inset(state);
    }
    if icon_strip_button(ui, btn_w, IconType::Bevel, "Bevel", state.bevel_modal_active, "Bevel (Ctrl+B)\nRound or chamfer sharp edges and corners (scroll wheel adds smoothness).").clicked() {
        toggle_bevel(state);
    }

    if icon_strip_button(
        ui,
        btn_w,
        IconType::LoopCut,
        "Loop Cut",
        state.loop_cut_active,
        "Loop Cut (Ctrl+R)\nSlice a clean ring around a box so you can extrude new parts.",
    )
    .clicked()
    {
        state.loop_cut_active = !state.loop_cut_active;
        state.loop_cut_sliding = false;
        state.loop_cut_factor = 0.5;
        state.loop_cut_num_cuts = 1;
        state.loop_cut_hovered_edge = state.selected_edges.iter().copied().next();
    }

    if icon_strip_button(
        ui,
        btn_w,
        IconType::Knife,
        "Knife",
        state.knife_active,
        "Knife Cut (K)\nClick points across edges/faces to draw a custom cut, then press Enter.",
    )
    .clicked()
    {
        state.knife_active = !state.knife_active;
        if !state.knife_active {
            state.knife_points.clear();
            state.knife_hovered_hit = None;
        }
    }

    if icon_strip_button(
        ui,
        btn_w,
        IconType::Face,
        "Quad Draw",
        state.quad_draw_active,
        "PolyBuild / Quad Draw\nClick 4 surface-snapped points on a reference mesh to build retopology quads.",
    )
    .clicked()
    {
        state.quad_draw_active = !state.quad_draw_active;
        if !state.quad_draw_active {
            state.quad_draw_points.clear();
        } else {
            state.knife_active = false;
            state.set_status_message("Quad Draw active: click 4 surface points to build a quad");
        }
    }

    ui.separator();
    ui.label(
        egui::RichText::new("CLEANUP")
            .size(10.0)
            .strong()
            .color(egui::Color32::from_rgb(150, 165, 185)),
    );

    if icon_strip_button(
        ui,
        btn_w,
        IconType::Bridge,
        "Bridge",
        false,
        "Bridge Edge Loops\nConnect two selected edge loops or edges with new quad faces.",
    )
    .clicked()
    {
        run_bridge_edges(state);
    }
    if icon_strip_button(ui, btn_w, IconType::Merge, "Merge (M)", false, "Merge Vertices at Center (M)\nWeld selected vertices into a single point.").clicked() {
        run_merge_verts(state);
    }
    if icon_strip_button(ui, btn_w, IconType::Dissolve, "Dissolve", false, "Dissolve Selected Faces/Edges (X)\nCleanly remove faces or edges without leaving a hole.").clicked() {
        run_dissolve(state);
    }
    if icon_strip_button(ui, btn_w, IconType::Flip, "Flip Norm", false, "Flip Normals (Alt+N)\nReverse face orientation if lighting looks inside-out.").clicked() {
        run_flip_normals(state);
    }
    if icon_strip_button(
        ui,
        btn_w,
        IconType::Separate,
        "Separate",
        false,
        "Separate Faces (P)\nSplit selected faces into their own object.",
    )
    .clicked()
    {
        run_separate_faces(state);
    }
    if icon_strip_button(
        ui,
        btn_w,
        IconType::Shell,
        "Shell",
        false,
        "Shell / Thicken\nGive thin surfaces solid wall thickness (selected faces stay open).",
    )
    .clicked()
    {
        run_shell(state);
    }
    if icon_strip_button(ui, btn_w, IconType::Extrude, "Poke Face", false, "Poke Selected Face\nSplit selected face into a fan of triangles with a raised center vertex.").clicked() {
        run_poke_face(state);
    }
    if icon_strip_button(ui, btn_w, IconType::Grid, "Grid Fill", false, "Grid Fill Hole\nFill an open boundary loop with a clean quad grid.").clicked() {
        run_grid_fill(state);
    }
    if ui.add_sized([btn_w, 20.0], egui::Button::new("Triangulate")).on_hover_text("Convert selected (or all) faces into triangles (Ctrl+Z to Undo)").clicked() {
        run_triangulate(state);
    }
    ui.horizontal(|ui| {
        if ui.small_button("Slide").on_hover_text("Slide selected edges/vertices along adjacent edges (G, G)").clicked() {
            if let Some(sel_id) = state.selected_node {
                let edges: Vec<_> = state.selected_edges.iter().copied().collect();
                let vertices: Vec<_> = state.selected_vertices.iter().copied().collect();
                if !edges.is_empty() || !vertices.is_empty() {
                    let cmd = Box::new(SlideEdgesCommand { node_id: sel_id, edges, vertices, factor: 0.25, old_mesh: None });
                    if state.history.execute(cmd, &mut state.scene).is_ok() {
                        state.sync_gpu_meshes();
                        state.set_status_message("Slid selected elements! (Ctrl+Z to Undo)");
                    }
                }
            }
        }
        if ui.small_button("Clean").on_hover_text("Remove degenerate zero-area faces and tiny edges").clicked() {
            if let Some(sel_id) = state.selected_node {
                let cmd = Box::new(CleanDegenerateCommand { node_id: sel_id, min_area: 1e-5, min_edge_len: 1e-4, old_mesh: None });
                if state.history.execute(cmd, &mut state.scene).is_ok() {
                    state.sync_gpu_meshes();
                    state.set_status_message("Cleaned degenerate geometry! (Ctrl+Z to Undo)");
                }
            }
        }
        if ui.small_button("Recalc").on_hover_text("Recalculate normals consistently outside (Shift+N)").clicked() {
            if let Some(sel_id) = state.selected_node {
                let cmd = Box::new(RecalculateNormalsCommand { node_id: sel_id, inside: false, old_mesh: None });
                if state.history.execute(cmd, &mut state.scene).is_ok() {
                    state.sync_gpu_meshes();
                    state.set_status_message("Recalculated normals outside! (Ctrl+Z to Undo)");
                }
            }
        }
    });
    if icon_strip_button(ui, btn_w, IconType::Inset, "Rect Split", false, "SketchUp Planar Rect Split\nSplit selected face with an inner rectangle ready for Push-Pull.").clicked() {
        run_planar_split(state, PlanarSplitShape::Rectangle);
    }
    if icon_strip_button(ui, btn_w, IconType::SelectBox, "Circ Split", false, "SketchUp Planar Circle Split\nSplit selected face with an inner circle ready for Push-Pull.").clicked() {
        run_planar_split(state, PlanarSplitShape::Circle);
    }
    if icon_strip_button(ui, btn_w, IconType::Knife, "Draw Split", state.planar_draw_active, "Freehand Face Loop Split\nClick 3+ points directly on any face in the viewport, then click Close & Split.").clicked() {
        state.planar_draw_active = !state.planar_draw_active;
        state.planar_draw_face = None;
        state.planar_draw_points.clear();
    }

    ui.separator();
    ui.label(egui::RichText::new("UV").size(10.0).strong().color(egui::Color32::from_rgb(150, 165, 185)));
    ui.horizontal(|ui| {
        if ui.small_button("Seam").on_hover_text("Mark selected edges as UV Seams (Ctrl+Z)").clicked() {
            if let Some(sel_id) = state.selected_node {
                let edges: Vec<_> = state.selected_edges.iter().copied().collect();
                if !edges.is_empty() {
                    let cmd = Box::new(MarkSeamCommand { node_id: sel_id, edges, is_seam: true, old_seam_states: Vec::new() });
                    if state.history.execute(cmd, &mut state.scene).is_ok() {
                        state.sync_gpu_meshes();
                        state.set_status_message("Marked UV seam(s)! (Ctrl+Z to Undo)");
                    }
                }
            }
        }
        if ui.small_button("Unwrap").on_hover_text("Unwrap UVs along marked seams (Ctrl+Z)").clicked() {
            if let Some(sel_id) = state.selected_node {
                let cmd = Box::new(UnwrapSeamsCommand { node_id: sel_id, margin: 0.02, old_mesh: None });
                if state.history.execute(cmd, &mut state.scene).is_ok() {
                    state.sync_gpu_meshes();
                    state.set_status_message("Unwrapped UVs! (Ctrl+Z to Undo)");
                }
            }
        }
    });
    ui.horizontal(|ui| {
        if ui.small_button("Smart").on_hover_text("Smart UV Project by angle (Ctrl+Z)").clicked() {
            if let Some(sel_id) = state.selected_node {
                let cmd = Box::new(SmartUvProjectCommand { node_id: sel_id, angle_threshold_deg: 66.0, margin: 0.02, old_mesh: None });
                if state.history.execute(cmd, &mut state.scene).is_ok() {
                    state.sync_gpu_meshes();
                    state.set_status_message("Smart UV Projected! (Ctrl+Z to Undo)");
                }
            }
        }
        ui.toggle_value(&mut state.show_uv_editor, "UVs").on_hover_text("Open / Close 2D UV Editor window");
    });
}

fn toggle_extrude(state: &mut AppState) {
    state.extrude_modal_active = !state.extrude_modal_active;
    if !state.extrude_modal_active {
        return;
    }
    state.extrude_modal_distance = 0.0;
    state.extrude_modal_axis_constraint = None;
    state.extrude_modal_start_mouse = state.last_mouse_pos.unwrap_or((0.0, 0.0));
    state.extrude_modal_faces = if !state.selected_faces.is_empty() {
        state.selected_faces.iter().copied().collect()
    } else if let Some(sel_id) = state.selected_node {
        state
            .scene
            .nodes
            .get(sel_id)
            .and_then(|n| match &n.data {
                NodeData::Mesh { base_mesh, .. } => Some(base_mesh.faces.keys().take(1).collect()),
                _ => None,
            })
            .unwrap_or_default()
    } else {
        Vec::new()
    };
}

fn toggle_inset(state: &mut AppState) {
    state.inset_modal_active = !state.inset_modal_active;
    if !state.inset_modal_active {
        return;
    }
    state.modal_numeric_buffer.clear();
    state.inset_modal_factor = 0.8;
    state.inset_modal_start_mouse = state.last_mouse_pos.unwrap_or((0.0, 0.0));
    state.inset_modal_faces = if !state.selected_faces.is_empty() {
        state.selected_faces.iter().copied().collect()
    } else if let Some(sel_id) = state.selected_node {
        state
            .scene
            .nodes
            .get(sel_id)
            .and_then(|n| match &n.data {
                NodeData::Mesh { base_mesh, .. } => Some(base_mesh.faces.keys().take(1).collect()),
                _ => None,
            })
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    state.inset_modal_initial_radius = 1.0;
}

fn toggle_bevel(state: &mut AppState) {
    state.bevel_modal_active = !state.bevel_modal_active;
    if !state.bevel_modal_active {
        return;
    }
    state.bevel_modal_width = 0.15;
    state.bevel_modal_segments = 1;
    state.bevel_modal_start_mouse = state.last_mouse_pos.unwrap_or((0.0, 0.0));
    state.bevel_modal_edges = if !state.selected_edges.is_empty() {
        state.selected_edges.iter().copied().collect()
    } else if let Some(sel_id) = state.selected_node {
        state
            .scene
            .nodes
            .get(sel_id)
            .and_then(|n| match &n.data {
                NodeData::Mesh { base_mesh, .. } => Some(base_mesh.edges.keys().take(1).collect()),
                _ => None,
            })
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    state.bevel_modal_faces = state.selected_faces.iter().copied().collect();
}

fn run_bridge_edges(state: &mut AppState) {
    if state.selected_node.is_none() {
        return;
    }
    if state.selected_edges.len() < 2 {
        state.set_status_message("Select at least 2 edges/loops to Bridge.");
        return;
    }
    state.start_modal_edit(crate::state::ModalEditKind::Bridge);
    state.set_status_message("Modal Bridge: adjust Twist/Cuts, Enter to Apply, Esc to Cancel");
}

fn run_merge_verts(state: &mut AppState) {
    let Some(sel_id) = state.selected_node else {
        return;
    };
    let verts: Vec<_> = state.selected_vertices.iter().copied().collect();
    if verts.len() < 2 {
        state.set_status_message("Select at least 2 vertices to Merge.");
        return;
    }
    let cmd = Box::new(MergeVerticesCommand {
        node_id: sel_id,
        vertices: verts,
        old_mesh: None,
    });
    if state.history.execute(cmd, &mut state.scene).is_ok() {
        state.selected_vertices.clear();
        state.sync_gpu_meshes();
        state.set_status_message("Merged vertices at center!");
    }
}

fn run_dissolve(state: &mut AppState) {
    let Some(sel_id) = state.selected_node else {
        return;
    };
    if !state.selected_faces.is_empty() {
        let cmd = Box::new(DissolveFacesCommand {
            node_id: sel_id,
            faces: state.selected_faces.iter().copied().collect(),
            old_mesh: None,
        });
        if state.history.execute(cmd, &mut state.scene).is_ok() {
            state.selected_faces.clear();
            state.sync_gpu_meshes();
            state.set_status_message("Dissolved selected faces.");
        }
    } else if let Some(&edge_key) = state.selected_edges.iter().next() {
        let cmd = Box::new(DissolveEdgeCommand {
            node_id: sel_id,
            edge_key,
            old_mesh: None,
        });
        if state.history.execute(cmd, &mut state.scene).is_ok() {
            state.selected_edges.clear();
            state.sync_gpu_meshes();
            state.set_status_message("Dissolved selected edge.");
        }
    } else {
        state.set_status_message("Select faces or edges to Dissolve.");
    }
}

fn run_flip_normals(state: &mut AppState) {
    let Some(sel_id) = state.selected_node else { return; };
    let cmd = Box::new(FlipNormalsCommand { node_id: sel_id, faces: state.selected_faces.iter().copied().collect(), old_mesh: None });
    if state.history.execute(cmd, &mut state.scene).is_ok() {
        state.sync_gpu_meshes();
        state.set_status_message("Flipped face normals!");
    }
}

fn run_separate_faces(state: &mut AppState) {
    let Some(sel_id) = state.selected_node else { return; };
    if state.selected_faces.is_empty() {
        state.set_status_message("Select face(s) first to Separate.");
        return;
    }
    let cmd = Box::new(SeparateFacesCommand { source_id: sel_id, faces_to_extract: state.selected_faces.iter().copied().collect(), created_node_id: None, old_source_mesh: None });
    if state.history.execute(cmd, &mut state.scene).is_ok() {
        state.selected_faces.clear();
        state.sync_gpu_meshes();
        state.set_status_message("Separated faces into new object!");
    }
}

fn run_shell(state: &mut AppState) {
    let Some(sel_id) = state.selected_node else {
        return;
    };
    let settings = ShellSettings {
        thickness: 0.12,
        open_faces: state.selected_faces.iter().copied().collect(),
        ..Default::default()
    };
    let cmd = Box::new(ShellSolidCommand::new(sel_id, settings));
    if state.history.execute(cmd, &mut state.scene).is_ok() {
        state.sync_gpu_meshes();
        state.set_status_message("Applied Shell thickness (0.12m)!");
    }
}

fn run_planar_split(state: &mut AppState, shape: PlanarSplitShape) {
    let Some(sel_id) = state.selected_node else {
        return;
    };
    let face = if let Some(&f) = state.selected_faces.iter().next() {
        f
    } else if let Some(node) = state.scene.nodes.get(sel_id) {
        if let NodeData::Mesh { base_mesh, .. } = &node.data {
            let Some(f) = base_mesh.faces.keys().next() else {
                return;
            };
            f
        } else {
            return;
        }
    } else {
        return;
    };

    let cmd = PlanarSplitFaceCommand {
        node_id: sel_id,
        face,
        shape,
        ratio: 0.55,
        created_inner_face: None,
        old_mesh: None,
    };
    if state.history.execute(Box::new(cmd), &mut state.scene).is_ok() {
        state.sub_element_level = SubElementLevel::Face;
        state.sync_gpu_meshes();
        state.set_status_message("Split face! Drag with Push-Pull (Shift+E) or Extrude (E).");
    }
}

fn run_poke_face(state: &mut AppState) {
    let Some(sel_id) = state.selected_node else {
        return;
    };
    let Some(&face_key) = state.selected_faces.iter().next() else {
        state.set_status_message("Select a face to Poke.");
        return;
    };
    let cmd = Box::new(PokeFaceCommand {
        node_id: sel_id,
        face_key,
        offset: 0.25,
        old_mesh: None,
    });
    if state.history.execute(cmd, &mut state.scene).is_ok() {
        state.selected_faces.clear();
        state.sync_gpu_meshes();
        state.set_status_message("Poked selected face! (Ctrl+Z to Undo)");
    }
}

fn run_grid_fill(state: &mut AppState) {
    let Some(sel_id) = state.selected_node else {
        return;
    };
    let Some(NodeData::Mesh { base_mesh, .. }) = state.scene.nodes.get(sel_id).map(|n| &n.data) else {
        return;
    };
    if base_mesh.boundary_loops().is_empty() {
        state.set_status_message("No open boundary hole found to Grid Fill.");
        return;
    }
    state.start_modal_edit(crate::state::ModalEditKind::GridFill);
    state.set_status_message("Modal Grid Fill: adjust Spans, Enter to Apply, Esc to Cancel");
}

fn run_triangulate(state: &mut AppState) {
    let Some(sel_id) = state.selected_node else {
        return;
    };
    let faces: Vec<_> = state.selected_faces.iter().copied().collect();
    let cmd = Box::new(TriangulateCommand {
        node_id: sel_id,
        faces,
        quad_method: state.triangulate_quad_method,
        ngon_method: state.triangulate_ngon_method,
        min_vertices: state.triangulate_min_vertices,
        old_mesh: None,
    });
    if state.history.execute(cmd, &mut state.scene).is_ok() {
        state.selected_faces.clear();
        state.sync_gpu_meshes();
        state.set_status_message("Triangulated faces! (Ctrl+Z to Undo)");
    }
}
