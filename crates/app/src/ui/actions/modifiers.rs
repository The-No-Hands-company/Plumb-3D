use geo_kernel::*;
use graph_engine::NodeData;

use super::UiActions;
use crate::commands::{AddModifierCommand, ApplyModifierCommand, CollapseStackCommand};
use crate::state::AppState;

fn push_modifier(state: &mut AppState, label: &'static str, modifier: Box<dyn Modifier>) {
    if let Some(sel_id) = state.selected_node {
        let cmd = Box::new(AddModifierCommand::new(sel_id, label, modifier));
        if let Err(e) = state.history.execute(cmd, &mut state.scene) { state.set_status_message(format!("Modifier action failed: {e}")); }
    }
}

pub fn handle_modifiers(state: &mut AppState, actions: &mut UiActions) {
    if actions.add_subdivide_to_selected {
        push_modifier(state, "Add Subdivide", Box::new(SubdivideModifier::new(1)));
    }
    if actions.add_catmull_clark_to_selected {
        push_modifier(state, "Add Catmull-Clark", Box::new(CatmullClarkModifier::new(1)));
    }
    if actions.add_geometry_nodes_to_selected {
        let modifier = geo_nodes::GeometryNodesModifier::new(
            "GeometryNodes",
            state.geo_node_graph.clone(),
        );
        push_modifier(state, "Add Geometry Nodes", Box::new(modifier));
    }
    if actions.add_displace_to_selected {
        push_modifier(state, "Add Displace", Box::new(DisplaceModifier::new(0.3, 1.5)));
    }
    if actions.add_taper_to_selected {
        push_modifier(state, "Add Taper", Box::new(TaperModifier::new(0.6)));
    }
    if actions.add_boolean_diff {
        let cutter = Primitives::create_cylinder(0.7, 3.0, 12);
        push_modifier(
            state,
            "Add Boolean Diff",
            Box::new(BooleanModifier::new(cutter, BooleanOp::Difference)),
        );
    }
    if actions.add_vdb_boolean_smooth_union {
        let operand = Primitives::create_uv_sphere(0.8, 16, 16);
        push_modifier(
            state,
            "Add VDB Smooth Boolean",
            Box::new(VdbBooleanModifier::new(
                operand,
                VdbBooleanOp::SmoothUnion,
                0.1,
                0.15,
            )),
        );
    }
    if actions.add_decimate_to_selected {
        push_modifier(state, "Add Decimate", Box::new(DecimateModifier::new(0.5)));
    }
    if let Some(axis) = actions.add_mirror_to_selected.take() {
        push_modifier(state, "Add Mirror", Box::new(MirrorModifier::new(axis)));
    }
    if actions.add_weld_to_selected {
        push_modifier(state, "Add Weld", Box::new(WeldModifier::new(0.01)));
    }
    if actions.add_bevel_to_selected {
        push_modifier(state, "Add Bevel", Box::new(BevelModifier::new(0.05)));
    }
    if actions.add_lattice_to_selected {
        if let Some(sel_id) = state.selected_node {
            if let Some(NodeData::Mesh { base_mesh, .. }) = state.scene.nodes.get(sel_id).map(|n| &n.data) {
                let mut lattice = LatticeModifier::from_mesh_bounds(base_mesh, (3, 3, 3));
                lattice.squash_and_stretch(1.15);
                push_modifier(state, "Add Lattice", Box::new(lattice));
            }
        }
    }
    if actions.add_curve_mod_to_selected {
        let spline = Spline::helix(1.5, 4.0, 1.5, 8);
        push_modifier(state, "Add Curve Modifier", Box::new(CurveModifier::new(spline)));
    }
    if actions.add_solidify_to_selected {
        push_modifier(state, "Add Solidify", Box::new(SolidifyModifier::new(0.2)));
    }
    if actions.add_array_to_selected {
        push_modifier(state, "Add Array", Box::new(ArrayModifier::new(3)));
    }
    if actions.add_smooth_to_selected {
        push_modifier(state, "Add Smooth", Box::new(SmoothModifier::new(0.5, 5)));
    }
    if actions.add_shrinkwrap_to_selected {
        push_modifier(state, "Add Shrinkwrap", Box::new(ShrinkwrapModifier::new()));
    }
    if actions.add_simple_deform_to_selected {
        push_modifier(
            state,
            "Add Simple Deform",
            Box::new(SimpleDeformModifier::new(SimpleDeformMethod::Twist, 0.5)),
        );
    }
    if actions.add_screw_to_selected {
        push_modifier(state, "Add Screw", Box::new(ScrewModifier::new(1.0, 1)));
    }
    if actions.add_triangulate_to_selected {
        push_modifier(state, "Add Triangulate", Box::new(TriangulateModifier::new()));
    }
    if actions.add_cloth_to_selected {
        if let Some(sel_id) = state.selected_node {
            if let Some(NodeData::Mesh { base_mesh, .. }) = state.scene.nodes.get(sel_id).map(|n| &n.data) {
                let mut cloth = ClothModifier::new();
                cloth.initialize(base_mesh);
                push_modifier(state, "Add Cloth", Box::new(cloth));
            }
        }
    }
    if actions.add_particle_system_to_selected {
        let mut particles = ParticleSystemModifier::new();
        particles.reset();
        push_modifier(state, "Add Particle System", Box::new(particles));
    }
    if actions.add_wireframe_to_selected {
        let t = state.wireframe_thickness;
        push_modifier(state, "Add Wireframe", Box::new(WireframeModifier::new(t)));
    }
    if actions.add_skin_envelope_to_selected {
        push_modifier(state, "Add Skin Envelope", Box::new(geo_kernel::SkinEnvelopeModifier::default()));
    }
    if actions.add_remesh_to_selected {
        push_modifier(state, "Add Remesh", Box::new(geo_kernel::RemeshModifier::default()));
    }
    if actions.add_weighted_normal_to_selected {
        push_modifier(state, "Add Weighted Normal", Box::new(WeightedNormalModifier::default()));
    }
    if actions.add_morpher_to_selected {
        push_modifier(state, "Add Morpher", Box::new(MorpherModifier::new()));
    }

    if actions.trigger_capture_morph_target {
        if let (Some(sel_id), Some(prev_id)) = (state.selected_node, state.previous_selected_node) {
            let target_mesh = if let Some(p_node) = state.scene.nodes.get(prev_id) {
                if let NodeData::Mesh { base_mesh, .. } = &p_node.data {
                    Some((p_node.name.clone(), base_mesh.clone()))
                } else {
                    None
                }
            } else {
                None
            };

            if let Some((target_name, t_mesh)) = target_mesh {
                if let Some(node) = state.scene.nodes.get_mut(sel_id) {
                    if let NodeData::Mesh {
                        base_mesh,
                        modifier_stack,
                        ..
                    } = &mut node.data
                    {
                        for m in modifier_stack.modifiers_mut() {
                            if let Some(morpher) = m.downcast_mut::<geo_kernel::modifiers::deform::MorpherModifier>() {
                                let _ = morpher.add_target_from_mesh(
                                    target_name.clone(),
                                    base_mesh,
                                    &t_mesh,
                                );
                            }
                        }
                    }
                }
                state.scene.mark_dirty(sel_id);
            }
        }
    }

    if let Some((idx, mod_name)) = actions.apply_modifier_idx.take() {
        if let Some(sel_id) = state.selected_node {
            if let Some(node) = state.scene.nodes.get(sel_id) {
                if let NodeData::Mesh { base_mesh, .. } = &node.data {
                    let cmd = Box::new(ApplyModifierCommand {
                        node_id: sel_id,
                        modifier_idx: idx,
                        modifier_name: format!("Apply {}", mod_name),
                        old_base_mesh: base_mesh.clone(),
                    });
                    if let Err(e) = state.history.execute(cmd, &mut state.scene) { state.set_status_message(format!("Modifier action failed: {e}")); }
                }
            }
        }
    }

    if let Some(idx) = actions.duplicate_modifier_idx.take() {
        if let Some(sel_id) = state.selected_node {
            if let Some(node) = state.scene.nodes.get_mut(sel_id) {
                if let NodeData::Mesh {
                    modifier_stack,
                    cached_render_mesh,
                    ..
                } = &mut node.data
                {
                    if let Some(cloned) = modifier_stack.modifiers().get(idx).map(|m| m.clone_box()) {
                        modifier_stack.add_modifier(cloned);
                        *cached_render_mesh = None;
                        state.scene.mark_dirty(sel_id);
                        state.set_status_message("Duplicated modifier");
                    }
                }
            }
        }
    }

    if let Some(idx) = actions.remove_modifier_idx.take() {
        if let Some(sel_id) = state.selected_node {
            if let Some(node) = state.scene.nodes.get_mut(sel_id) {
                if let NodeData::Mesh {
                    modifier_stack,
                    cached_render_mesh,
                    ..
                } = &mut node.data
                {
                    if idx < modifier_stack.modifiers().len() {
                        modifier_stack.remove_modifier(idx);
                        *cached_render_mesh = None;
                        node.is_dirty = true;
                    }
                }
            }
            state.scene.mark_dirty(sel_id);
        }
    }

    if let Some((from, to)) = actions.reorder_modifier.take() {
        if let Some(sel_id) = state.selected_node {
            if let Some(node) = state.scene.nodes.get_mut(sel_id) {
                if let NodeData::Mesh {
                    modifier_stack,
                    cached_render_mesh,
                    ..
                } = &mut node.data
                {
                    modifier_stack.move_modifier(from, to);
                    *cached_render_mesh = None;
                    node.is_dirty = true;
                }
            }
            state.scene.mark_dirty(sel_id);
            state.sync_gpu_meshes();
            state.window.request_redraw();
        }
    }

    if actions.open_geo_node_editor {
        state.show_node_editor = true;
    }

    if actions.collapse_modifiers {
        if let Some(sel_id) = state.selected_node {
            if let Some(node) = state.scene.nodes.get(sel_id) {
                if let NodeData::Mesh { base_mesh, .. } = &node.data {
                    let cmd = Box::new(CollapseStackCommand {
                        node_id: sel_id,
                        old_base_mesh: base_mesh.clone(),
                    });
                    if let Err(e) = state.history.execute(cmd, &mut state.scene) { state.set_status_message(format!("Modifier action failed: {e}")); }
                }
            }
        }
    }
}
