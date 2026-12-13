//! Beginner-Friendly Quick Add & Edit Mode Tool Helpers for the Left Tool Strip.

use geo_kernel::ShellSettings;
use graph_engine::NodeData;

use crate::commands::{
    DissolveEdgeCommand, DissolveFacesCommand,
    FlipNormalsCommand, MergeVerticesCommand,
    PlanarSplitFaceCommand, PlanarSplitShape, PokeFaceCommand,
    SeparateFacesCommand, ShellSolidCommand,
    TriangulateCommand,
};
use crate::state::AppState;
use crate::types::SubElementLevel;

/// Renders a "+ Add" popup button directly in the Left Tool Strip so beginners
/// can spawn starter shapes without hunting through the top menu bar.

pub(super) fn toggle_extrude(state: &mut AppState) {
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

pub(super) fn toggle_inset(state: &mut AppState) {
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

pub(super) fn toggle_bevel(state: &mut AppState) {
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

pub(super) fn run_bridge_edges(state: &mut AppState) {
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

pub(super) fn run_merge_verts(state: &mut AppState) {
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

pub(super) fn run_dissolve(state: &mut AppState) {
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

pub(super) fn run_flip_normals(state: &mut AppState) {
    let Some(sel_id) = state.selected_node else { return; };
    let cmd = Box::new(FlipNormalsCommand { node_id: sel_id, faces: state.selected_faces.iter().copied().collect(), old_mesh: None });
    if state.history.execute(cmd, &mut state.scene).is_ok() {
        state.sync_gpu_meshes();
        state.set_status_message("Flipped face normals!");
    }
}

pub(super) fn run_separate_faces(state: &mut AppState) {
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

pub(super) fn run_shell(state: &mut AppState) {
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

pub(super) fn run_planar_split(state: &mut AppState, shape: PlanarSplitShape) {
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

pub(super) fn run_poke_face(state: &mut AppState) {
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

pub(super) fn run_grid_fill(state: &mut AppState) {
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

pub(super) fn run_triangulate(state: &mut AppState) {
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
