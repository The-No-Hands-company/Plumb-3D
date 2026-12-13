//! Interactive Modal Viewport Drag HUD for Bevel, Inset, and Solidify.
//!
//! Renders a live floating parameter bar with drag-value, scroll-wheel segment adjustment,
//! real-time mesh preview, and undoable Commit / Cancel.

use geo_kernel::{BevelModifier, Modifier, SolidifyModifier};

use crate::state::ModalEditKind;

/// Evaluates the live preview mesh for the active modal operation.
pub(super) fn evaluate_modal_preview(
    old_mesh: &geo_kernel::Mesh,
    kind: ModalEditKind,
    amount: f32,
    segments: usize,
    even: bool,
    clamp: bool,
    selected_faces: &[geo_kernel::FaceKey],
    selected_edges: &[geo_kernel::EdgeKey],
    selected_vertices: &[geo_kernel::VertexKey],
) -> geo_kernel::Mesh {
    match kind {
        ModalEditKind::Bevel => {
            let m = BevelModifier::new(amount.max(0.002));
            let mut res = m.apply(old_mesh).unwrap_or_else(|_| old_mesh.clone());
            for _ in 1..segments.clamp(1, 3) {
                if let Ok(next) = BevelModifier::new((amount * 0.45).max(0.002)).apply(&res) {
                    res = next;
                }
            }
            res
        }
        ModalEditKind::Inset => {
            let mut m = old_mesh.clone();
            let faces: Vec<_> = if selected_faces.is_empty() {
                m.faces.keys().collect()
            } else {
                selected_faces.to_vec()
            };
            let _ = m.inset_faces(&faces, amount.max(0.002), false);
            m
        }
        ModalEditKind::Solidify => {
            let safe_amt = if amount.is_finite() { amount } else { 0.0 };
            let m = SolidifyModifier::new(safe_amt);
            m.apply(old_mesh).unwrap_or_else(|_| old_mesh.clone())
        }
        ModalEditKind::LoopCut => {
            let mut m = old_mesh.clone();
            if let Some(ek) = selected_edges.first().copied().or_else(|| m.edges.keys().next()) {
                let _ = m.loop_cut_multi(ek, segments.clamp(1, 8), amount.clamp(0.05, 0.95));
            }
            m
        }
        ModalEditKind::EdgeSlide => {
            let mut m = old_mesh.clone();
            let edges: Vec<_> = if selected_edges.is_empty() {
                m.edges.keys().take(1).collect()
            } else {
                selected_edges.to_vec()
            };
            let f = if clamp { amount.clamp(-0.95, 0.95) } else { amount };
            let f = if even { (f * 10.0).round() * 0.1 } else { f };
            let _ = m.slide_edges(&edges, f);
            m
        }
        ModalEditKind::VertexSlide => {
            let mut m = old_mesh.clone();
            let verts: Vec<_> = if selected_vertices.is_empty() {
                m.vertices.keys().take(1).collect()
            } else {
                selected_vertices.to_vec()
            };
            let f = if even { (amount * 10.0).round() * 0.1 } else { amount };
            let dir = if f >= 0.0 {
                core_math::Vec3::X + core_math::Vec3::Y * 0.5
            } else {
                -core_math::Vec3::X - core_math::Vec3::Y * 0.5
            };
            for vk in verts {
                let _ = m.slide_vertex(vk, dir, f.abs(), clamp);
            }
            m
        }
        ModalEditKind::Bridge => {
            let mut m = old_mesh.clone();
            let loops = m.extract_loops_from_edges(selected_edges);
            if loops.len() >= 2 {
                let twist = amount.round() as i32;
                let cuts = segments.clamp(0, 8);
                let _ = m.bridge_edge_loops_advanced(&loops[0], &loops[1], twist, cuts);
            }
            m
        }
        ModalEditKind::GridFill => {
            let mut m = old_mesh.clone();
            if let Some(boundary) = m.boundary_loops().into_iter().next() {
                let spans = segments.max(1);
                let _ = m.grid_fill(&boundary, spans);
            }
            m
        }
        ModalEditKind::ShrinkFatten => {
            let mut m = old_mesh.clone();
            let verts = collect_target_vertices(&m, selected_vertices, selected_edges, selected_faces);
            let safe_amt = if amount.is_finite() { amount } else { 0.0 };
            let _ = m.shrink_fatten(&verts, safe_amt);
            m
        }
    }
}

pub(super) fn collect_target_vertices(
    mesh: &geo_kernel::Mesh,
    selected_vertices: &[geo_kernel::VertexKey],
    selected_edges: &[geo_kernel::EdgeKey],
    selected_faces: &[geo_kernel::FaceKey],
) -> Vec<geo_kernel::VertexKey> {
    if !selected_vertices.is_empty() {
        return selected_vertices.to_vec();
    }
    let mut set = std::collections::HashSet::new();
    for &ek in selected_edges {
        if let Some(edge) = mesh.edges.get(ek) {
            if let Some(he) = mesh.half_edges.get(edge.half_edge) {
                set.insert(he.origin);
                set.insert(he.target);
            }
        }
    }
    for &fk in selected_faces {
        for vk in mesh.face_vertices(fk) {
            set.insert(vk);
        }
    }
    if set.is_empty() {
        mesh.vertices.keys().collect()
    } else {
        set.into_iter().collect()
    }
}
