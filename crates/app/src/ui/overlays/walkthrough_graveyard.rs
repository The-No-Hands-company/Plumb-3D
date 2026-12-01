//! Beginner Guided Walkthrough: Grave, Tombstone & Cross.

use core_math::{vec3, Transform};
use geo_kernel::Primitives;
use graph_engine::SceneNode;

use crate::state::AppState;
use crate::types::{InteractionMode, SubElementLevel};

use super::walkthrough::{WalkthroughId, WalkthroughState, WalkthroughStep};

/// Factory constructor for the beginner-friendly "Grave, Tombstone & Cross" walkthrough.
pub fn graveyard_cross_walkthrough() -> WalkthroughState {
    WalkthroughState {
        id: WalkthroughId::GraveyardCross,
        is_active: true,
        current_step: 0,
        title: "Beginner Guide: Grave, Tombstone & Cross".to_string(),
        collapsed: false,
        steps: vec![
            WalkthroughStep {
                title: "Step 1: Add the Ground Plane".to_string(),
                subtitle: "Left Tool Strip -> '+ Add' -> Plane / Ground".to_string(),
                body: "Every scene starts with a floor. Click '+ Add' at the top of the Left Tool Strip and pick 'Plane / Ground'. Then click 'Scale' (or press 'R') and drag the handles outward to make a spacious yard.".to_string(),
                hotkey: Some("+ Add -> Plane / Ground | Scale (R)".to_string()),
                tip: Some("Tip: Use Middle Mouse Button (MMB) drag to orbit your camera, and Shift+MMB to pan.".to_string()),
            },
            WalkthroughStep {
                title: "Step 2: Add & Shape the Grave Mound".to_string(),
                subtitle: "Left Tool Strip -> '+ Add' -> Cube / Box".to_string(),
                body: "Spawn a 'Cube / Box'. Click 'Scale' (R) to squash it flat vertically (green Y handle) and stretch it into a long rectangle (blue Z handle). Then click 'Move' (W) to place it neatly on the ground plane.".to_string(),
                hotkey: Some("Scale (R) to flatten & stretch | Move (W) to position".to_string()),
                tip: Some("3D modeling starts with simple boxes stretched to the right proportions.".to_string()),
            },
            WalkthroughStep {
                title: "Step 3: Tombstone & Rounded Edges".to_string(),
                subtitle: "Add Cube -> Scale Upright -> Edit Shape (Tab) -> Bevel (Ctrl+B)".to_string(),
                body: "Add another 'Cube / Box' and Scale (R) it into an upright stone slab behind the mound. Click 'Edit Shape' (Tab) in the Left Tool Strip, pick '2:E' (Edge mode), click the top-left and top-right edges (Shift+Click), and click 'Bevel' (Ctrl+B) to round the shoulders!".to_string(),
                hotkey: Some("Tab (Edit Shape) -> 2 (Edge) -> Ctrl+B (Bevel)".to_string()),
                tip: Some("Scroll the mouse wheel during Bevel to add extra smooth segments!".to_string()),
            },
            WalkthroughStep {
                title: "Step 4: Build a Simple Cross".to_string(),
                subtitle: "2 Scaled Boxes OR Loop Cut (Ctrl+R) + Extrude (E)".to_string(),
                body: "Easiest way: Add a thin tall Cube for the vertical post, and a shorter horizontal Cube across the upper third. Or try the pro way: in Edit Mode on one post, press Ctrl+R (Loop Cut) twice to make a middle band, switch to '3:F' (Face), and click 'Extrude' (E) on the left and right faces!".to_string(),
                hotkey: Some("Two Boxes (W/R) OR Ctrl+R (Loop Cut) + E (Extrude)".to_string()),
                tip: Some("Press Tab anytime to switch back to Object Mode and Move (W) the finished cross.".to_string()),
            },
            WalkthroughStep {
                title: "Step 5: Admire & Render".to_string(),
                subtitle: "Instant Snapshot (F11) or Path Tracer (F12)".to_string(),
                body: "Orbit around your scene with MMB to check proportions. Press F11 for an instant Studio Snapshot, or F12 for a full Path-Traced render with realistic shadows!".to_string(),
                hotkey: Some("F11 (Instant Snapshot) | F12 (Path Tracer)".to_string()),
                tip: Some("You can reopen this guide anytime from Help -> Tutorials.".to_string()),
            },
        ],
    }
}

/// Renders one-click beginner helper buttons for each step of the Graveyard walkthrough.
pub fn render_graveyard_step_buttons(
    ui: &mut egui::Ui,
    state: &mut AppState,
    step: usize,
    focus_camera: &mut bool,
) {
    ui.add_space(6.0);
    match step {
        0 => {
            let has_ground = state.scene.nodes.values().any(|n| n.name == "Ground_Plane");
            let label = if has_ground {
                "[Done] Ground Plane Added (Refocus)"
            } else {
                "Spawn Ground Plane (8m x 8m)"
            };
            if ui.button(label).clicked() {
                if !has_ground {
                    let mesh = Primitives::create_plane(8.0, 8.0, 4, 4);
                    let id = state
                        .scene
                        .add_node(SceneNode::new_mesh("Ground_Plane", Transform::IDENTITY, mesh));
                    state.selected_node = Some(id);
                    state.object_colors.insert(id, [0.28, 0.34, 0.25]);
                    state.interaction_mode = InteractionMode::Object;
                    state.sync_gpu_meshes();
                    state.set_status_message("Added Ground Plane! Next: Add the Grave Mound.");
                }
                *focus_camera = true;
            }
        }
        1 => {
            let has_mound = state.scene.nodes.values().any(|n| n.name == "Grave_Mound");
            if ui
                .button(if has_mound {
                    "[Done] Grave Mound Added"
                } else {
                    "Spawn Shaped Grave Mound"
                })
                .clicked()
                && !has_mound
            {
                let mesh = Primitives::create_cube(1.0);
                let mut tf = Transform::from_translation(vec3(0.0, 0.12, 0.7));
                tf.scale = vec3(1.1, 0.24, 2.1);
                let id = state
                    .scene
                    .add_node(SceneNode::new_mesh("Grave_Mound", tf, mesh));
                state.selected_node = Some(id);
                state.object_colors.insert(id, [0.32, 0.25, 0.19]);
                state.interaction_mode = InteractionMode::Object;
                state.sync_gpu_meshes();
                state.set_status_message("Added Grave Mound! Use Move (W) or Scale (R) to tweak.");
            }
        }
        2 => {
            let has_stone = state.scene.nodes.values().any(|n| n.name == "Tombstone");
            ui.horizontal_wrapped(|ui| {
                if ui
                    .button(if has_stone {
                        "[Done] Tombstone Slab"
                    } else {
                        "Spawn Tombstone Slab"
                    })
                    .clicked()
                    && !has_stone
                {
                    let mesh = Primitives::create_cube(1.0);
                    let mut tf = Transform::from_translation(vec3(0.0, 0.75, -0.55));
                    tf.scale = vec3(1.2, 1.5, 0.28);
                    let id = state
                        .scene
                        .add_node(SceneNode::new_mesh("Tombstone", tf, mesh));
                    state.selected_node = Some(id);
                    state.object_colors.insert(id, [0.58, 0.60, 0.63]);
                    state.interaction_mode = InteractionMode::Object;
                    state.sync_gpu_meshes();
                    state.set_status_message(
                        "Added Tombstone! Click 'Edit Tombstone Edges' to try Bevel (Ctrl+B).",
                    );
                }
                if ui.button("Edit Tombstone Edges").clicked() {
                    if let Some((id, _)) = state
                        .scene
                        .nodes
                        .iter()
                        .find(|(_, n)| n.name == "Tombstone")
                    {
                        state.selected_node = Some(id);
                    }
                    state.interaction_mode = InteractionMode::Edit;
                    state.sub_element_level = SubElementLevel::Edge;
                    state.set_status_message(
                        "Edit Mode (Edge): Select top edges (Shift+Click) then click Bevel!",
                    );
                }
            });
        }
        3 => {
            let has_cross = state.scene.nodes.values().any(|n| n.name == "Cross_Post");
            ui.horizontal_wrapped(|ui| {
                if ui
                    .button(if has_cross {
                        "[Done] Simple Cross Added"
                    } else {
                        "Spawn Simple 2-Box Cross"
                    })
                    .clicked()
                    && !has_cross
                {
                    let post_tf = Transform {
                        translation: vec3(0.0, 1.95, -0.55),
                        scale: vec3(0.16, 0.95, 0.14),
                        ..Transform::IDENTITY
                    };
                    let post_id = state.scene.add_node(SceneNode::new_mesh(
                        "Cross_Post",
                        post_tf,
                        Primitives::create_cube(1.0),
                    ));
                    state.object_colors.insert(post_id, [0.52, 0.54, 0.57]);

                    let bar_tf = Transform {
                        translation: vec3(0.0, 2.12, -0.55),
                        scale: vec3(0.62, 0.15, 0.14),
                        ..Transform::IDENTITY
                    };
                    let bar_id = state.scene.add_node(SceneNode::new_mesh(
                        "Cross_Bar",
                        bar_tf,
                        Primitives::create_cube(1.0),
                    ));
                    state.object_colors.insert(bar_id, [0.52, 0.54, 0.57]);
                    state.selected_node = Some(post_id);
                    state.interaction_mode = InteractionMode::Object;
                    state.sync_gpu_meshes();
                    state.set_status_message("Added Simple Cross above the Tombstone!");
                }
                if ui.button("Back to Object Mode (Tab)").clicked() {
                    state.interaction_mode = InteractionMode::Object;
                }
            });
        }
        4 if ui.button("Frame Finished Graveyard").clicked() => {
            state.interaction_mode = InteractionMode::Object;
            *focus_camera = true;
        }
        _ => {}
    }
}
