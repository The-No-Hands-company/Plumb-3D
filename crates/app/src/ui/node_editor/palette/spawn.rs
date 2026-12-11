use geo_nodes::{nodes::*, GeoNodeGraph};

/// Every node type the user can add from the palette menu.
pub enum SpawnNodeAction {
    // Primitives
    Cube,
    UvSphere,
    Cylinder,
    Plane,
    Torus,
    Cone,
    IcoSphere,
    Capsule,
    // Geometry Ops
    Transform,
    Subdivide,
    Extrude,
    Boolean,
    Solidify,
    Decimate,
    VoxelRemesh,
    Mirror,
    Bevel,
    SetPosition,
    FlipFaces,
    MergeByDistance,
    Triangulate,
    Switch,
    DisplaceGeometry,
    JoinGeometry,
    SetMaterial,
    RealizeInstances,
    DeleteGeometry,
    SeparateGeometry,
    BoundingBox,
    ConvexHull,
    GeometryToInstance,
    IndexSwitch,
    StoreNamedAttribute,
    UVUnwrap,
    UVPackIslands,
    ScaleElements,
    SplitEdges,
    SampleIndex,
    AlignEulerToVector,
    // Points & Instances
    MeshToPoints,
    DistributePoints,
    InstanceOnPoints,
    TranslateInstances,
    RotateInstances,
    ScaleInstances,
    PointsCloud,
    PointsToVertices,
    // Curves
    SplineCircle,
    SplineSpiral,
    CurveFillet,
    CurveRevolve,
    CurveToMesh,
    // Math & Procedural
    Math,
    VectorMath,
    Clamp,
    MapRange,
    Compare,
    BooleanMath,
    CombineXyz,
    SeparateXyz,
    NoiseTexture,
    VoronoiTexture,
    WaveTexture,
    AccumulateField,
    EvaluateAtIndex,
    NamedAttribute,
    // Topology Fields
    EdgeAngle,
    VertexNeighborCount,
    EdgeNeighborCount,
    FaceNeighborCount,
    IslandIndex,
    IsEdgeBoundary,
    EdgeCrease,
    VertexCrease,
    // Inputs & Output
    GroupInput,
    Value,
    Vector,
    Integer,
    BooleanInput,
    Position,
    Normal,
    Index,
    FaceArea,
    GroupOutput,
}

impl SpawnNodeAction {
    pub fn spawn_into(self, graph: &mut GeoNodeGraph, pos: [f32; 2]) {
        match self {
            Self::Cube => { graph.add_node(Box::new(CubeNode), pos); }
            Self::UvSphere => { graph.add_node(Box::new(SphereNode), pos); }
            Self::Cylinder => { graph.add_node(Box::new(CylinderNode), pos); }
            Self::Plane => { graph.add_node(Box::new(PlaneNode), pos); }
            Self::Torus => { graph.add_node(Box::new(TorusNode), pos); }
            Self::Cone => { graph.add_node(Box::new(ConeNode), pos); }
            Self::IcoSphere => { graph.add_node(Box::new(IcoSphereNode), pos); }
            Self::Capsule => { graph.add_node(Box::new(CapsuleNode), pos); }
            Self::Transform => { graph.add_node(Box::new(TransformGeometryNode), pos); }
            Self::Subdivide => { graph.add_node(Box::new(SubdivideNode), pos); }
            Self::Extrude => { graph.add_node(Box::new(ExtrudeNode), pos); }
            Self::Boolean => { graph.add_node(Box::new(BooleanNode), pos); }
            Self::Solidify => { graph.add_node(Box::new(SolidifyNode), pos); }
            Self::Decimate => { graph.add_node(Box::new(DecimateNode), pos); }
            Self::VoxelRemesh => { graph.add_node(Box::new(VoxelRemeshNode), pos); }
            Self::Mirror => { graph.add_node(Box::new(MirrorNode), pos); }
            Self::Bevel => { graph.add_node(Box::new(BevelNode), pos); }
            Self::SetPosition => { graph.add_node(Box::new(SetPositionNode::default()), pos); }
            Self::FlipFaces => { graph.add_node(Box::new(FlipFacesNode), pos); }
            Self::MergeByDistance => { graph.add_node(Box::new(MergeByDistanceNode), pos); }
            Self::Triangulate => { graph.add_node(Box::new(TriangulateNode), pos); }
            Self::Switch => { graph.add_node(Box::new(SwitchNode::default()), pos); }
            Self::DisplaceGeometry => { graph.add_node(Box::new(DisplaceGeometryNode), pos); }
            Self::JoinGeometry => { graph.add_node(Box::new(JoinGeometryNode), pos); }
            Self::SetMaterial => { graph.add_node(Box::new(SetMaterialNode), pos); }
            Self::RealizeInstances => { graph.add_node(Box::new(RealizeInstancesNode), pos); }
            Self::DeleteGeometry => { graph.add_node(Box::new(DeleteGeometryNode), pos); }
            Self::SeparateGeometry => { graph.add_node(Box::new(SeparateGeometryNode), pos); }
            Self::BoundingBox => { graph.add_node(Box::new(BoundingBoxNode), pos); }
            Self::ConvexHull => { graph.add_node(Box::new(ConvexHullNode), pos); }
            Self::GeometryToInstance => { graph.add_node(Box::new(GeometryToInstanceNode), pos); }
            Self::IndexSwitch => { graph.add_node(Box::new(IndexSwitchNode), pos); }
            Self::StoreNamedAttribute => { graph.add_node(Box::new(StoreNamedAttributeNode), pos); }
            Self::UVUnwrap => { graph.add_node(Box::new(UVUnwrapNode), pos); }
            Self::UVPackIslands => { graph.add_node(Box::new(UVPackIslandsNode), pos); }
            Self::ScaleElements => { graph.add_node(Box::new(ScaleElementsNode), pos); }
            Self::SplitEdges => { graph.add_node(Box::new(SplitEdgesNode), pos); }
            Self::SampleIndex => { graph.add_node(Box::new(SampleIndexNode), pos); }
            Self::AlignEulerToVector => { graph.add_node(Box::new(AlignEulerToVectorNode), pos); }
            Self::MeshToPoints => { graph.add_node(Box::new(MeshToPointsNode), pos); }
            Self::DistributePoints => { graph.add_node(Box::new(DistributePointsOnFacesNode), pos); }
            Self::InstanceOnPoints => { graph.add_node(Box::new(InstanceOnPointsNode), pos); }
            Self::TranslateInstances => { graph.add_node(Box::new(TranslateInstancesNode), pos); }
            Self::RotateInstances => { graph.add_node(Box::new(RotateInstancesNode), pos); }
            Self::ScaleInstances => { graph.add_node(Box::new(ScaleInstancesNode), pos); }
            Self::PointsCloud => { graph.add_node(Box::new(PointsNode), pos); }
            Self::PointsToVertices => { graph.add_node(Box::new(PointsToVerticesNode), pos); }
            Self::SplineCircle => { graph.add_node(Box::new(SplineCircleNode), pos); }
            Self::SplineSpiral => { graph.add_node(Box::new(SplineSpiralNode), pos); }
            Self::CurveFillet => { graph.add_node(Box::new(CurveFilletNode), pos); }
            Self::CurveRevolve => { graph.add_node(Box::new(CurveRevolveNode), pos); }
            Self::CurveToMesh => { graph.add_node(Box::new(CurveToMeshNode), pos); }
            Self::Math => { graph.add_node(Box::new(MathNode::default()), pos); }
            Self::VectorMath => { graph.add_node(Box::new(VectorMathNode::default()), pos); }
            Self::Clamp => { graph.add_node(Box::new(ClampNode::default()), pos); }
            Self::MapRange => { graph.add_node(Box::new(MapRangeNode::default()), pos); }
            Self::Compare => { graph.add_node(Box::new(CompareNode::default()), pos); }
            Self::BooleanMath => { graph.add_node(Box::new(BooleanMathNode::default()), pos); }
            Self::CombineXyz => { graph.add_node(Box::new(CombineXyzNode), pos); }
            Self::SeparateXyz => { graph.add_node(Box::new(SeparateXyzNode), pos); }
            Self::NoiseTexture => { graph.add_node(Box::new(NoiseTextureNode), pos); }
            Self::VoronoiTexture => { graph.add_node(Box::new(VoronoiTextureNode), pos); }
            Self::WaveTexture => { graph.add_node(Box::new(WaveTextureNode), pos); }
            Self::AccumulateField => { graph.add_node(Box::new(AccumulateFieldNode), pos); }
            Self::EvaluateAtIndex => { graph.add_node(Box::new(EvaluateAtIndexNode), pos); }
            Self::NamedAttribute => { graph.add_node(Box::new(NamedAttributeNode::default()), pos); }
            Self::EdgeAngle => { graph.add_node(Box::new(MeshEdgeAngleNode), pos); }
            Self::VertexNeighborCount => { graph.add_node(Box::new(MeshVertexNeighborCountNode), pos); }
            Self::EdgeNeighborCount => { graph.add_node(Box::new(MeshEdgeNeighborCountNode), pos); }
            Self::FaceNeighborCount => { graph.add_node(Box::new(MeshFaceNeighborCountNode), pos); }
            Self::IslandIndex => { graph.add_node(Box::new(MeshIslandIndexNode), pos); }
            Self::IsEdgeBoundary => { graph.add_node(Box::new(IsEdgeBoundaryNode), pos); }
            Self::EdgeCrease => { graph.add_node(Box::new(EdgeCreaseFieldNode), pos); }
            Self::VertexCrease => { graph.add_node(Box::new(VertexCreaseFieldNode), pos); }
            Self::GroupInput => { graph.add_node(Box::new(GroupInputNode::default()), pos); }
            Self::Value => { graph.add_node(Box::new(ValueNode::default()), pos); }
            Self::Vector => { graph.add_node(Box::new(VectorNode::default()), pos); }
            Self::Integer => { graph.add_node(Box::new(IntegerNode::default()), pos); }
            Self::BooleanInput => { graph.add_node(Box::new(BooleanInputNode::default()), pos); }
            Self::Position => { graph.add_node(Box::new(PositionNode), pos); }
            Self::Normal => { graph.add_node(Box::new(NormalNode), pos); }
            Self::Index => { graph.add_node(Box::new(IndexNode), pos); }
            Self::FaceArea => { graph.add_node(Box::new(FaceAreaNode), pos); }
            Self::GroupOutput => { graph.add_node(Box::new(GroupOutputNode), pos); }
        }
    }
}
