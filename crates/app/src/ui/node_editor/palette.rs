mod spawn;
pub use spawn::SpawnNodeAction;

/// Renders the Add Node dropdown menu.
pub fn show_add_node_menu(ui: &mut egui::Ui) -> Option<SpawnNodeAction> {
    let mut selected = None;

    ui.menu_button("Add Node", |ui| {
        ui.menu_button("Primitives", |ui| {
            if ui.button("Cube").clicked() { selected = Some(SpawnNodeAction::Cube); ui.close_menu(); }
            if ui.button("UV Sphere").clicked() { selected = Some(SpawnNodeAction::UvSphere); ui.close_menu(); }
            if ui.button("Cylinder").clicked() { selected = Some(SpawnNodeAction::Cylinder); ui.close_menu(); }
            if ui.button("Grid Plane").clicked() { selected = Some(SpawnNodeAction::Plane); ui.close_menu(); }
            if ui.button("Torus").clicked() { selected = Some(SpawnNodeAction::Torus); ui.close_menu(); }
            if ui.button("Cone").clicked() { selected = Some(SpawnNodeAction::Cone); ui.close_menu(); }
            if ui.button("Ico Sphere").clicked() { selected = Some(SpawnNodeAction::IcoSphere); ui.close_menu(); }
            if ui.button("Capsule").clicked() { selected = Some(SpawnNodeAction::Capsule); ui.close_menu(); }
        });

        ui.menu_button("Geometry Ops", |ui| {
            if ui.button("Transform Geometry").clicked() { selected = Some(SpawnNodeAction::Transform); ui.close_menu(); }
            if ui.button("Subdivide (Catmull-Clark)").clicked() { selected = Some(SpawnNodeAction::Subdivide); ui.close_menu(); }
            if ui.button("Extrude Mesh").clicked() { selected = Some(SpawnNodeAction::Extrude); ui.close_menu(); }
            if ui.button("Boolean (CSG)").clicked() { selected = Some(SpawnNodeAction::Boolean); ui.close_menu(); }
            if ui.button("Solidify").clicked() { selected = Some(SpawnNodeAction::Solidify); ui.close_menu(); }
            if ui.button("Decimate").clicked() { selected = Some(SpawnNodeAction::Decimate); ui.close_menu(); }
            if ui.button("Voxel Remesh (DynaMesh)").clicked() { selected = Some(SpawnNodeAction::VoxelRemesh); ui.close_menu(); }
            if ui.button("Mirror Geometry").clicked() { selected = Some(SpawnNodeAction::Mirror); ui.close_menu(); }
            if ui.button("Bevel Geometry").clicked() { selected = Some(SpawnNodeAction::Bevel); ui.close_menu(); }
            if ui.button("Set Position").clicked() { selected = Some(SpawnNodeAction::SetPosition); ui.close_menu(); }
            if ui.button("Flip Faces").clicked() { selected = Some(SpawnNodeAction::FlipFaces); ui.close_menu(); }
            if ui.button("Merge by Distance").clicked() { selected = Some(SpawnNodeAction::MergeByDistance); ui.close_menu(); }
            if ui.button("Triangulate").clicked() { selected = Some(SpawnNodeAction::Triangulate); ui.close_menu(); }
            if ui.button("Switch").clicked() { selected = Some(SpawnNodeAction::Switch); ui.close_menu(); }
            if ui.button("Displace Geometry").clicked() { selected = Some(SpawnNodeAction::DisplaceGeometry); ui.close_menu(); }
            if ui.button("Join Geometry").clicked() { selected = Some(SpawnNodeAction::JoinGeometry); ui.close_menu(); }
            if ui.button("Set Material").clicked() { selected = Some(SpawnNodeAction::SetMaterial); ui.close_menu(); }
            if ui.button("Realize Instances").clicked() { selected = Some(SpawnNodeAction::RealizeInstances); ui.close_menu(); }
            if ui.button("Delete Geometry").clicked() { selected = Some(SpawnNodeAction::DeleteGeometry); ui.close_menu(); }
            if ui.button("Separate Geometry").clicked() { selected = Some(SpawnNodeAction::SeparateGeometry); ui.close_menu(); }
            if ui.button("Bounding Box").clicked() { selected = Some(SpawnNodeAction::BoundingBox); ui.close_menu(); }
            if ui.button("Convex Hull").clicked() { selected = Some(SpawnNodeAction::ConvexHull); ui.close_menu(); }
            if ui.button("Geometry to Instance").clicked() { selected = Some(SpawnNodeAction::GeometryToInstance); ui.close_menu(); }
            if ui.button("Index Switch").clicked() { selected = Some(SpawnNodeAction::IndexSwitch); ui.close_menu(); }
            if ui.button("Store Named Attribute").clicked() { selected = Some(SpawnNodeAction::StoreNamedAttribute); ui.close_menu(); }
            if ui.button("UV Unwrap").clicked() { selected = Some(SpawnNodeAction::UVUnwrap); ui.close_menu(); }
            if ui.button("UV Pack Islands").clicked() { selected = Some(SpawnNodeAction::UVPackIslands); ui.close_menu(); }
            if ui.button("Scale Elements").clicked() { selected = Some(SpawnNodeAction::ScaleElements); ui.close_menu(); }
            if ui.button("Split Edges").clicked() { selected = Some(SpawnNodeAction::SplitEdges); ui.close_menu(); }
            if ui.button("Sample Index").clicked() { selected = Some(SpawnNodeAction::SampleIndex); ui.close_menu(); }
            if ui.button("Align Euler to Vector").clicked() { selected = Some(SpawnNodeAction::AlignEulerToVector); ui.close_menu(); }
        });

        ui.menu_button("Points & Instances", |ui| {
            if ui.button("Mesh to Points").clicked() { selected = Some(SpawnNodeAction::MeshToPoints); ui.close_menu(); }
            if ui.button("Distribute Points on Faces").clicked() { selected = Some(SpawnNodeAction::DistributePoints); ui.close_menu(); }
            if ui.button("Instance on Points").clicked() { selected = Some(SpawnNodeAction::InstanceOnPoints); ui.close_menu(); }
            if ui.button("Translate Instances").clicked() { selected = Some(SpawnNodeAction::TranslateInstances); ui.close_menu(); }
            if ui.button("Rotate Instances").clicked() { selected = Some(SpawnNodeAction::RotateInstances); ui.close_menu(); }
            if ui.button("Scale Instances").clicked() { selected = Some(SpawnNodeAction::ScaleInstances); ui.close_menu(); }
            if ui.button("Points (Cloud)").clicked() { selected = Some(SpawnNodeAction::PointsCloud); ui.close_menu(); }
            if ui.button("Points to Vertices").clicked() { selected = Some(SpawnNodeAction::PointsToVertices); ui.close_menu(); }
        });

        ui.menu_button("Curves", |ui| {
            if ui.button("Spline Circle").clicked() { selected = Some(SpawnNodeAction::SplineCircle); ui.close_menu(); }
            if ui.button("Spline Spiral").clicked() { selected = Some(SpawnNodeAction::SplineSpiral); ui.close_menu(); }
            if ui.button("Fillet Curve").clicked() { selected = Some(SpawnNodeAction::CurveFillet); ui.close_menu(); }
            if ui.button("Revolve Spline (Lathe)").clicked() { selected = Some(SpawnNodeAction::CurveRevolve); ui.close_menu(); }
            if ui.button("Curve to Mesh").clicked() { selected = Some(SpawnNodeAction::CurveToMesh); ui.close_menu(); }
        });

        ui.menu_button("Math & Procedural", |ui| {
            if ui.button("Math").clicked() { selected = Some(SpawnNodeAction::Math); ui.close_menu(); }
            if ui.button("Vector Math").clicked() { selected = Some(SpawnNodeAction::VectorMath); ui.close_menu(); }
            if ui.button("Clamp").clicked() { selected = Some(SpawnNodeAction::Clamp); ui.close_menu(); }
            if ui.button("Map Range").clicked() { selected = Some(SpawnNodeAction::MapRange); ui.close_menu(); }
            if ui.button("Compare").clicked() { selected = Some(SpawnNodeAction::Compare); ui.close_menu(); }
            if ui.button("Boolean Math").clicked() { selected = Some(SpawnNodeAction::BooleanMath); ui.close_menu(); }
            if ui.button("Combine XYZ").clicked() { selected = Some(SpawnNodeAction::CombineXyz); ui.close_menu(); }
            if ui.button("Separate XYZ").clicked() { selected = Some(SpawnNodeAction::SeparateXyz); ui.close_menu(); }
            if ui.button("Noise Texture (3D)").clicked() { selected = Some(SpawnNodeAction::NoiseTexture); ui.close_menu(); }
            if ui.button("Voronoi Texture (3D)").clicked() { selected = Some(SpawnNodeAction::VoronoiTexture); ui.close_menu(); }
            if ui.button("Wave Texture (3D)").clicked() { selected = Some(SpawnNodeAction::WaveTexture); ui.close_menu(); }
            if ui.button("Accumulate Field").clicked() { selected = Some(SpawnNodeAction::AccumulateField); ui.close_menu(); }
            if ui.button("Evaluate at Index").clicked() { selected = Some(SpawnNodeAction::EvaluateAtIndex); ui.close_menu(); }
            if ui.button("Named Attribute").clicked() { selected = Some(SpawnNodeAction::NamedAttribute); ui.close_menu(); }
        });

        ui.menu_button("Topology", |ui| {
            if ui.button("Edge Angle").clicked() { selected = Some(SpawnNodeAction::EdgeAngle); ui.close_menu(); }
            if ui.button("Vertex Neighbor Count").clicked() { selected = Some(SpawnNodeAction::VertexNeighborCount); ui.close_menu(); }
            if ui.button("Edge Neighbor Count").clicked() { selected = Some(SpawnNodeAction::EdgeNeighborCount); ui.close_menu(); }
            if ui.button("Face Neighbor Count").clicked() { selected = Some(SpawnNodeAction::FaceNeighborCount); ui.close_menu(); }
            if ui.button("Mesh Island").clicked() { selected = Some(SpawnNodeAction::IslandIndex); ui.close_menu(); }
            if ui.button("Is Edge Boundary").clicked() { selected = Some(SpawnNodeAction::IsEdgeBoundary); ui.close_menu(); }
            if ui.button("Edge Crease").clicked() { selected = Some(SpawnNodeAction::EdgeCrease); ui.close_menu(); }
            if ui.button("Vertex Crease").clicked() { selected = Some(SpawnNodeAction::VertexCrease); ui.close_menu(); }
        });

        ui.menu_button("Inputs & Output", |ui| {
            if ui.button("Group Input").clicked() { selected = Some(SpawnNodeAction::GroupInput); ui.close_menu(); }
            if ui.button("Value (Float)").clicked() { selected = Some(SpawnNodeAction::Value); ui.close_menu(); }
            if ui.button("Integer").clicked() { selected = Some(SpawnNodeAction::Integer); ui.close_menu(); }
            if ui.button("Boolean").clicked() { selected = Some(SpawnNodeAction::BooleanInput); ui.close_menu(); }
            if ui.button("Vector").clicked() { selected = Some(SpawnNodeAction::Vector); ui.close_menu(); }
            if ui.button("Position (Field)").clicked() { selected = Some(SpawnNodeAction::Position); ui.close_menu(); }
            if ui.button("Normal (Field)").clicked() { selected = Some(SpawnNodeAction::Normal); ui.close_menu(); }
            if ui.button("Index (Field)").clicked() { selected = Some(SpawnNodeAction::Index); ui.close_menu(); }
            if ui.button("Face Area (Field)").clicked() { selected = Some(SpawnNodeAction::FaceArea); ui.close_menu(); }
            if ui.button("Group Output").clicked() { selected = Some(SpawnNodeAction::GroupOutput); ui.close_menu(); }
        });
    });

    selected
}
