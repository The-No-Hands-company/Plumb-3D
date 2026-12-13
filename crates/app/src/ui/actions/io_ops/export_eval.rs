//! Export mesh evaluation and active node resolution.

use crate::state::AppState;
use geo_kernel::Mesh;
use graph_engine::NodeData;

pub(super) fn get_active_mesh(state: &AppState) -> Option<(String, Mesh)> {
    if let Some(sel_id) = state.selected_node {
        if let Some(node) = state.scene.nodes.get(sel_id) {
            if let NodeData::Mesh { base_mesh, .. } = &node.data {
                return Some((node.name.clone(), base_mesh.clone()));
            }
        }
    }
    state.scene.nodes.values().find_map(|node| {
        if let NodeData::Mesh { base_mesh, .. } = &node.data {
            Some((node.name.clone(), base_mesh.clone()))
        } else {
            None
        }
    })
}

pub(super) fn get_active_model_name(state: &AppState) -> String {
    if let Some(sel_id) = state.selected_node {
        if let Some(node) = state.scene.nodes.get(sel_id) {
            return node.name.clone();
        }
    }
    "PlumbModel".to_string()
}


pub(super) fn evaluate_mesh_for_export(
    base_mesh: &Mesh,
    modifier_stack: &mut geo_kernel::ModifierStack,
) -> Mesh {
    if modifier_stack.modifiers().is_empty() {
        return base_mesh.clone();
    }
    let input = geo_kernel::geometry_payload::GeometryPayload::from_half_edge(base_mesh.clone());
    if let Ok(payload) = modifier_stack.evaluate_payload(&input) {
        if let Ok(he) = payload.to_half_edge_cow() {
            return (*he).clone();
        }
    }
    modifier_stack.evaluate(base_mesh).unwrap_or(base_mesh).clone()
}
