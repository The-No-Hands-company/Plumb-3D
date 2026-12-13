use geo_kernel::Primitives;
use graph_engine::LightType;

use crate::state::AppState;
use crate::ui::actions::UiActions;

/// Sleek Context-Sensitive Right-Click (RMB) Floating Menu (Blender / Maya / Plasticity Style)

pub(super) fn draw_quick_add_menu(
    state: &mut AppState,
    actions: &mut UiActions,
    close_menu: &mut bool,
    ui: &mut egui::Ui,
) {
    ui.label(
        egui::RichText::new("Quick Add to Scene")
            .strong()
            .color(egui::Color32::from_rgb(120, 220, 160)),
    );
    ui.separator();

    ui.label(
        egui::RichText::new("MESH PRIMITIVES")
            .small()
            .color(egui::Color32::GRAY),
    );
    ui.horizontal(|ui| {
        if ui.button("Cube").clicked() {
            actions.spawn_mesh = Some(("Cube", Primitives::create_cube(2.0)));
            *close_menu = true;
        }
        if ui.button("Sphere").clicked() {
            actions.spawn_mesh = Some(("UVSphere", Primitives::create_uv_sphere(1.0, 16, 16)));
            *close_menu = true;
        }
    });
    ui.horizontal(|ui| {
        if ui.button("Cylinder").clicked() {
            actions.spawn_mesh = Some(("Cylinder", Primitives::create_cylinder(1.0, 2.0, 16)));
            *close_menu = true;
        }
        if ui.button("Plane").clicked() {
            actions.spawn_mesh = Some(("Plane", Primitives::create_plane(2.0, 2.0, 4, 4)));
            *close_menu = true;
        }
    });
    ui.horizontal(|ui| {
        if ui.button("Cone").clicked() {
            actions.spawn_mesh = Some(("Cone", Primitives::create_cone(1.0, 2.0, 16)));
            *close_menu = true;
        }
        if ui.button("Torus").clicked() {
            actions.spawn_mesh = Some(("Torus", Primitives::create_torus(1.0, 0.35, 16, 12)));
            *close_menu = true;
        }
        if ui.button("Plumb Bob").clicked() {
            actions.spawn_mesh = Some(("PlumbBob", Primitives::create_plumb_bob()));
            *close_menu = true;
        }
    });
    ui.horizontal(|ui| {
        if ui.button("Dome").clicked() {
            actions.spawn_mesh = Some(("GeodesicDome", Primitives::create_geodesic_dome(2.0, 2)));
            *close_menu = true;
        }
        if ui.button("Pipe Thread").clicked() {
            actions.spawn_mesh = Some((
                "PipeThread",
                Primitives::create_pipe_thread(1.2, 0.3, 2.0, 16),
            ));
            *close_menu = true;
        }
    });

    ui.separator();
    ui.label(
        egui::RichText::new("LIGHTS & CAMERAS")
            .small()
            .color(egui::Color32::GRAY),
    );
    ui.horizontal(|ui| {
        if ui.button("Point").clicked() {
            actions.spawn_light = Some(("PointLight", LightType::Point));
            *close_menu = true;
        }
        if ui.button("Sun").clicked() {
            actions.spawn_light = Some(("SunLight", LightType::Directional));
            *close_menu = true;
        }
        if ui.button("Spot").clicked() {
            actions.spawn_light = Some(("SpotLight", LightType::Spot));
            *close_menu = true;
        }
        if ui.button("Area").clicked() {
            actions.spawn_light = Some(("AreaLight", LightType::Area { width: 2.0, height: 2.0 }));
            *close_menu = true;
        }
    });
    if ui.button("Add Camera").clicked() {
        actions.spawn_camera = true;
        *close_menu = true;
    }

    ui.separator();
    ui.label(
        egui::RichText::new("MODELING STUDIOS")
            .small()
            .color(egui::Color32::GRAY),
    );
    ui.horizontal(|ui| {
        if ui.button("CSG").clicked() {
            state.show_csg_panel = !state.show_csg_panel;
            *close_menu = true;
        }
        if ui.button("SDF").clicked() {
            state.sdf_studio.is_open = !state.sdf_studio.is_open;
            *close_menu = true;
        }
        if ui.button("Voxels").clicked() {
            state.voxel_studio.is_open = !state.voxel_studio.is_open;
            *close_menu = true;
        }
        if ui.button("Teddy").clicked() {
            state.sketch_photo.is_open = !state.sketch_photo.is_open;
            *close_menu = true;
        }
    });
}

pub(super) fn spawn_linked_duplicate(state: &mut AppState, sel_id: graph_engine::NodeId) {
    let Some(src_node) = state.scene.nodes.get_mut(sel_id) else {
        return;
    };
    let name = format!("{}_Inst", src_node.name);
    let inst = src_node.instantiate_shared(&name, core_math::Vec3::new(0.5, 0.0, 0.0));
    if inst.shared_geometry.is_none() {
        state.set_status_message("Linked Duplicate requires a Mesh or Shared Geometry node");
        return;
    }
    let inst_id = state.scene.add_node(inst);
    state.scene.mark_dirty(inst_id);
    state.selected_node = Some(inst_id);
    state.sync_gpu_meshes();
    state.set_status_message(format!("Created linked instance '{}'", name));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ui_actions_defaults() {
        let actions = UiActions::default();
        assert!(actions.spawn_mesh.is_none());
        assert!(actions.spawn_light.is_none());
        assert!(!actions.spawn_camera);
        assert!(!actions.trigger_frame_selected);
        assert!(!actions.trigger_extrude);
        assert!(!actions.trigger_bevel);
        assert!(!actions.trigger_inset);
        assert!(!actions.delete_selected);
    }

    #[test]
    fn test_context_menu_action_setting() {
        let mut actions = UiActions::default();
        let mut close_menu = false;
        assert!(!close_menu);

        // Simulate choosing "Extrude (E)" from the context menu
        actions.trigger_extrude = true;
        close_menu = true;

        assert!(actions.trigger_extrude);
        assert!(close_menu);

        // Simulate choosing Add Cube
        actions.spawn_mesh = Some(("Cube", Primitives::create_cube(2.0)));
        assert!(actions.spawn_mesh.is_some());
        let (name, mesh) = actions.spawn_mesh.unwrap();
        assert_eq!(name, "Cube");
        assert_eq!(mesh.vertices.len(), 8);
        assert_eq!(mesh.faces.len(), 6);
    }
}
