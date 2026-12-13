use geo_kernel::*;
use graph_engine::*;

use app::state::AppState;
use app::types::*;
use app::ui::actions::UiActions;


pub fn draw_file_menu(state: &mut AppState, actions: &mut UiActions, ui: &mut egui::Ui) {
    ui.menu_button("File", |ui| {
        if ui.button("Welcome & Starter Hub (F2)").clicked() {
            state.welcome_hub.show_dialog = true;
            ui.close_menu();
        }
        if ui.button("New Scene").clicked() {
            state.scene = SceneGraph::new();
            state.gpu_mesh_cache.clear();
            state.object_colors.clear();
            state.object_materials.clear();
            state.constraints.constraints.clear();
            state.sketch_solid_links.clear();
            state.modal_edit = None;
            state.numeric_transform = None;
            state.measure_tool = Default::default();
            state.section_cut = Default::default();
            state.selected_node = None;
            state.previous_selected_node = None;
            state.selected_vertices.clear();
            state.selected_edges.clear();
            state.selected_faces.clear();
            ui.close_menu();
        }
        ui.separator();
        if ui.button("Save Project (Ctrl+S)").clicked() {
            actions.export_plmb = true;
            ui.close_menu();
        }
        if ui.button("Save Project As... (Ctrl+Shift+S)").clicked() {
            actions.export_plmb_as = true;
            ui.close_menu();
        }
        if ui.button("Open Project... (Ctrl+O)").clicked() {
            actions.trigger_open_plmb = true;
            ui.close_menu();
        }
        if state.app_profile != AppProfile::Sculptor
            && ui
                .button("Send to Plumb Sculptor...")
                .on_hover_text("Save active model (.plmb) and open it directly in Plumb Sculptor.")
                .clicked()
        {
            app::ui::actions::handoff_to_app(state, "plumb-sculptor");
            ui.close_menu();
        }
        if state.app_profile != AppProfile::Modeler
            && ui
                .button("Send to Plumb Modeler...")
                .on_hover_text("Save active model (.plmb) and open it directly in Plumb Modeler.")
                .clicked()
        {
            app::ui::actions::handoff_to_app(state, "plumb-modeler");
            ui.close_menu();
        }
        if state.app_profile != AppProfile::Cad
            && ui
                .button("Send to Plumb CAD...")
                .on_hover_text("Save active model (.plmb) and open it directly in Plumb CAD.")
                .clicked()
        {
            app::ui::actions::handoff_to_app(state, "plumb-cad");
            ui.close_menu();
        }
        if ui
            .button("Import 3D Model... (plmb, obj, stl, ply, gltf, glb, step)")
            .clicked()
        {
            actions.trigger_import_dialog = true;
            ui.close_menu();
        }
        ui.separator();
        if ui
            .button("Export Active Mesh as STL for 3D Printing (.stl)")
            .clicked()
        {
            actions.export_stl = true;
            ui.close_menu();
        }
        if ui
            .button("Export Multi-Body Scene as 3MF for 3D Printing (.3mf)")
            .clicked()
        {
            actions.export_3mf = true;
            ui.close_menu();
        }
        if ui.button("Export Active Mesh as OBJ (.obj)").clicked() {
            actions.export_obj = true;
            ui.close_menu();
        }
        if ui
            .button("Export Active Mesh as glTF 2.0 (.gltf)")
            .clicked()
        {
            actions.export_gltf = true;
            ui.close_menu();
        }
        if ui
            .button("Export Active Mesh as Binary glTF (.glb)")
            .clicked()
        {
            actions.export_glb = true;
            ui.close_menu();
        }
        if ui
            .button("Game-Ready Prop Export (.glb) — Apply · UV · Ground Y=0")
            .on_hover_text("Bakes scale & modifiers, auto Smart-UVs if needed, grounds Y=0, and exports .glb for PlumbWorld")
            .clicked()
        {
            crate::game_export::export_selected_game_ready_glb(state);
            ui.close_menu();
        }
        if ui.button("Export Active Mesh as PLY (.ply)").clicked() {
            actions.export_ply = true;
            ui.close_menu();
        }
        if matches!(state.app_profile, AppProfile::Cad | AppProfile::CompleteSuite) {
            if ui
                .button("Export Active Mesh as CAD STEP Solid (.step)")
                .clicked()
            {
                actions.export_step = true;
                ui.close_menu();
            }
            if ui
                .button("Export Active Mesh as CAD IGES Solid (.igs, .iges)")
                .clicked()
            {
                actions.export_iges = true;
                ui.close_menu();
            }
            if ui
                .button("Export Multi-Body Assembly as STEP (.step)")
                .clicked()
            {
                actions.export_step_assembly = true;
                ui.close_menu();
            }
            if ui
                .button("Export Multi-Body Assembly as IGES (.igs)")
                .clicked()
            {
                actions.export_iges_assembly = true;
                ui.close_menu();
            }
            if ui
                .button("Export SubD Limit Surface as Continuous NURBS CAD STEP (.step)")
                .clicked()
            {
                actions.export_subd_nurbs_step = true;
                ui.close_menu();
            }
        }
        if ui
            .button("Export Full Scene as Pixar OpenUSD (.usda)")
            .clicked()
        {
            actions.export_usd = true;
            ui.close_menu();
        }
        if ui
            .button("Export Active Mesh as USD Crate Binary (.usdc)")
            .clicked()
        {
            actions.export_usdc = true;
            ui.close_menu();
        }
        if ui.button("Import Pixar OpenUSD Scene (.usda)...").clicked() {
            actions.import_usd = true;
            ui.close_menu();
        }
        if ui
            .button("Export Active Mesh as Autodesk FBX (.fbx)")
            .clicked()
        {
            actions.export_fbx = true;
            ui.close_menu();
        }
        if ui.button("Import Autodesk FBX (.fbx)...").clicked() {
            actions.import_fbx = true;
            ui.close_menu();
        }
        if ui
            .button("Export Active Mesh as Alembic Cache (.abc)")
            .clicked()
        {
            actions.export_alembic = true;
            ui.close_menu();
        }
        if ui
            .button("Export Sliced G-Code for 3D Printing (.gcode)")
            .clicked()
        {
            actions.export_gcode = true;
            ui.close_menu();
        }
        if matches!(state.app_profile, AppProfile::Cad | AppProfile::CompleteSuite)
            && ui.button("3D Print & CAD Quality Inspector...").clicked()
        {
            state.print_inspector.show_dialog = true;
            ui.close_menu();
        }
        ui.separator();
        if ui.button("Import Sample glTF Cube").clicked() {
            let sample_gltf = Primitives::create_cube(2.0).to_gltf("ImportedCube");
            actions.import_gltf_text = Some(sample_gltf);
            ui.close_menu();
        }
        if ui.button("Import Sample OBJ Cylinder").clicked() {
            let sample_obj = Primitives::create_cylinder(1.5, 3.0, 12).to_obj("ImportedCylinder");
            actions.import_obj_text = Some(sample_obj);
            ui.close_menu();
        }
        if ui.button("Import Sample STL Sphere").clicked() {
            let sample_stl = Primitives::create_uv_sphere(1.2, 16, 16).to_stl_binary();
            actions.import_stl_bytes = Some(sample_stl);
            ui.close_menu();
        }
        if ui.button("Import Sample PLY Torus").clicked() {
            let sample_ply = Primitives::create_torus(1.2, 0.4, 16, 16).to_ply_binary();
            actions.import_ply_bytes = Some(sample_ply);
            ui.close_menu();
        }
    });
}

pub fn draw_edit_menu(state: &mut AppState, actions: &mut UiActions, ui: &mut egui::Ui) {
    ui.menu_button("Edit", |ui| {
        let undo_text = if let Some(name) = state.history.undo_name() {
            format!("Undo {} (Ctrl+Z)", name)
        } else {
            "Undo (Ctrl+Z)".into()
        };
        if ui
            .add_enabled(state.history.can_undo(), egui::Button::new(undo_text))
            .clicked()
        {
            actions.trigger_undo = true;
            ui.close_menu();
        }

        let redo_text = if let Some(name) = state.history.redo_name() {
            format!("Redo {} (Ctrl+Y)", name)
        } else {
            "Redo (Ctrl+Y)".into()
        };
        if ui
            .add_enabled(state.history.can_redo(), egui::Button::new(redo_text))
            .clicked()
        {
            actions.trigger_redo = true;
            ui.close_menu();
        }
        if ui.button("Undo History... (Ctrl+Alt+Z)").clicked() {
            state.show_history_window = true;
            ui.close_menu();
        }
        if ui
            .add_enabled(
                state.selected_node.is_some(),
                egui::Button::new("Duplicate Object (Shift+D)"),
            )
            .clicked()
        {
            actions.trigger_duplicate_node = true;
            ui.close_menu();
        }
        ui.separator();
        let can_join = state.selected_node.is_some()
            && state.previous_selected_node.is_some()
            && state.selected_node != state.previous_selected_node;
        if ui
            .add_enabled(can_join, egui::Button::new("Join Meshes (Ctrl+J)"))
            .clicked()
        {
            actions.trigger_join_meshes = true;
            ui.close_menu();
        }
        let can_separate =
            state.interaction_mode == InteractionMode::Edit && !state.selected_faces.is_empty();
        if ui
            .add_enabled(can_separate, egui::Button::new("Separate Faces (P)"))
            .clicked()
        {
            actions.trigger_separate_faces = true;
            ui.close_menu();
        }
        if ui
            .add_enabled(
                state.selected_node.is_some(),
                egui::Button::new("Separate by Material"),
            )
            .clicked()
        {
            actions.trigger_separate_by_material = true;
            ui.close_menu();
        }
        if ui
            .add_enabled(
                state.interaction_mode == InteractionMode::Edit,
                egui::Button::new("Inset Faces (I)"),
            )
            .clicked()
        {
            actions.trigger_inset = true;
            ui.close_menu();
        }
        if ui
            .add_enabled(
                state.interaction_mode == InteractionMode::Edit,
                egui::Button::new("Flip Normals (Alt+N)"),
            )
            .clicked()
        {
            actions.trigger_flip_normals = true;
            ui.close_menu();
        }
        if ui
            .add_enabled(
                state.selected_node.is_some(),
                egui::Button::new("Bisect / Slice Plane"),
            )
            .clicked()
        {
            actions.trigger_bisect = true;
            ui.close_menu();
        }
        if ui
            .add_enabled(
                state.interaction_mode == InteractionMode::Edit,
                egui::Button::new("Triangulate Faces (Ctrl+T)"),
            )
            .clicked()
        {
            actions.trigger_triangulate = true;
            ui.close_menu();
        }
        if ui
            .add_enabled(
                state.interaction_mode == InteractionMode::Edit,
                egui::Button::new("Symmetrize Mesh"),
            )
            .clicked()
        {
            actions.trigger_symmetrize = true;
            ui.close_menu();
        }
        if ui
            .add_enabled(
                state.interaction_mode == InteractionMode::Edit,
                egui::Button::new("Spin Revolve"),
            )
            .clicked()
        {
            actions.trigger_spin = true;
            ui.close_menu();
        }
        if ui
            .add_enabled(
                state.selected_node.is_some(),
                egui::Button::new("Clean Degenerate Geometry"),
            )
            .clicked()
        {
            actions.trigger_clean_degenerate = true;
            ui.close_menu();
        }
        if ui
            .add_enabled(
                state.interaction_mode == InteractionMode::Edit,
                egui::Button::new("Cap Holes / Fill Boundaries"),
            )
            .clicked()
        {
            actions.trigger_cap_holes = true;
            ui.close_menu();
        }
        if ui
            .add_enabled(
                state.interaction_mode == InteractionMode::Edit,
                egui::Button::new("Grid Fill"),
            )
            .clicked()
        {
            actions.trigger_grid_fill = true;
            ui.close_menu();
        }
        if ui
            .add_enabled(
                state.interaction_mode == InteractionMode::Edit
                    && state.selected_vertices.len() >= 2,
                egui::Button::new("Pick Shortest Path"),
            )
            .clicked()
        {
            actions.trigger_shortest_path = true;
            ui.close_menu();
        }
        if ui
            .add_enabled(
                state.interaction_mode == InteractionMode::Edit && !state.selected_edges.is_empty(),
                egui::Button::new("Extract Curve from Edges"),
            )
            .clicked()
        {
            actions.trigger_extract_curve = true;
            ui.close_menu();
        }
        if ui
            .add_enabled(
                state.interaction_mode == InteractionMode::Edit
                    && !state.selected_vertices.is_empty(),
                egui::Button::new("Shrink / Fatten (Alt+S)"),
            )
            .clicked()
        {
            actions.trigger_shrink_fatten = true;
            ui.close_menu();
        }
        if ui
            .add_enabled(
                state.interaction_mode == InteractionMode::Edit
                    && !state.selected_vertices.is_empty(),
                egui::Button::new("Relax / Smooth Vertices"),
            )
            .clicked()
        {
            actions.trigger_relax_vertices = true;
            ui.close_menu();
        }
        if ui
            .add_enabled(
                state.interaction_mode == InteractionMode::Edit
                    && !state.selected_vertices.is_empty(),
                egui::Button::new("Rip Vertices (V)"),
            )
            .clicked()
        {
            actions.trigger_rip_vertices = true;
            ui.close_menu();
        }
        if ui
            .add_enabled(
                state.interaction_mode == InteractionMode::Edit,
                egui::Button::new("Knife Multi-Cut (K)"),
            )
            .clicked()
        {
            state.knife_active = !state.knife_active;
            if !state.knife_active {
                state.knife_points.clear();
                state.knife_hovered_hit = None;
            }
            ui.close_menu();
        }
        ui.separator();
        ui.checkbox(&mut state.x_mirror_editing, "X-Mirror Symmetry");
    });
}

