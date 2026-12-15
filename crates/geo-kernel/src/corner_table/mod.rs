pub mod convert;
pub mod dyntopo;
pub mod sculpt;
pub mod spatial_chunks;
pub mod table;

pub use sculpt::{CornerBrushType, CornerSculptBrush, CORNER_TABLE_AUTO_TIER_FACES};
pub use spatial_chunks::CornerSpatialGrid;
pub use table::CornerTable;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;
    use core_math::{vec3, Vec3};

    #[test]
    fn test_corner_table_from_and_to_mesh_roundtrip() {
        let cube = Primitives::create_cube(2.0);
        let ct = CornerTable::from_mesh(&cube);

        assert_eq!(ct.vertex_count(), 8);
        assert_eq!(ct.active_triangle_count(), 12); // 6 quad faces = 12 triangles

        // Convert back to mesh
        let mesh = ct.to_mesh();
        assert_eq!(mesh.vertices.len(), 8);
        assert_eq!(mesh.faces.len(), 12);
    }

    #[test]
    fn test_corner_table_opposites_cube() {
        let cube = Primitives::create_cube(2.0);
        let ct = CornerTable::from_mesh(&cube);

        // A closed watertight cube has no boundary edges; all O[c] >= 0
        for c in 0..ct.corner_count() {
            let opp = ct.opposite(c);
            assert!(opp.is_some(), "Corner {} had no opposite in closed cube", c);
            let opp_c = opp.unwrap();
            assert_eq!(
                ct.opposite(opp_c),
                Some(c),
                "Reciprocal opposite invariant failed for corner {}",
                c
            );
        }
    }

    #[test]
    fn test_corner_table_split_edge() {
        let cube = Primitives::create_cube(2.0);
        let mut ct = CornerTable::from_mesh(&cube);

        let initial_verts = ct.vertex_count();
        let initial_tris = ct.active_triangle_count();

        // Split corner 0's opposite edge
        let new_v = ct.split_edge(0);
        assert!(new_v.is_some());
        assert_eq!(ct.vertex_count(), initial_verts + 1);
        assert_eq!(ct.active_triangle_count(), initial_tris + 2); // 2 triangles became 4
    }

    #[test]
    fn test_corner_table_flip_edge() {
        let cube = Primitives::create_cube(2.0);
        let mut ct = CornerTable::from_mesh(&cube);

        assert!(ct.flip_edge(0));
        ct.rebuild_opposites();
        assert_eq!(ct.active_triangle_count(), 12);
    }

    #[test]
    fn test_corner_table_sculpt_brush_deformation() {
        let cube = Primitives::create_cube(2.0);
        let mut ct = CornerTable::from_mesh(&cube);

        let brush = CornerSculptBrush {
            brush_type: CornerBrushType::Inflate,
            center: vec3(0.0, 1.0, 0.0), // Center on top face
            radius: 1.5,
            strength: 0.5,
            normal: Vec3::Y,
            drag_delta: Vec3::ZERO,
            dyntopo_enabled: true,
            detail_size: 0.5,
            ..Default::default()
        };

        let affected = ct.apply_sculpt_brush(&brush);
        assert!(affected > 0);

        // Check that some vertex was moved upward
        let max_y = ct
            .positions
            .iter()
            .map(|p| p.y)
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(max_y > 1.0, "Sculpt brush should deform vertices upward");
    }

    #[test]
    fn test_corner_table_from_sculpt_settings_and_sync_to_mesh() {
        let mut cube = Primitives::create_cube(2.0);
        let mut ct = CornerTable::from_mesh(&cube);
        let settings = crate::sculpt::SculptSettings {
            brush: crate::sculpt::SculptBrush::Draw,
            radius: 1.5,
            strength: 0.8,
            ..Default::default()
        };
        let brush = CornerSculptBrush::from_sculpt_settings(vec3(0.0, 1.0, 0.0), Vec3::Y, &settings)
            .expect("Draw brush supported");
        assert!(ct.apply_sculpt_brush(&brush) > 0);
        assert!(ct.sync_positions_and_normals_to_mesh(&mut cube));
        let max_y = cube
            .vertices
            .values()
            .map(|v| v.position.y)
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(max_y > 1.0);
    }
}
