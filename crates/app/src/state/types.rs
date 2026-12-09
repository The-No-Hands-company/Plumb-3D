//! Auxiliary state structs and modal edit types for `AppState`.

use core_math::Vec3;
use graph_engine::NodeId;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SketchFeatureOp {
    Extrude,
    Revolve,
    Sweep { path_node_id: NodeId },
    Loft { other_sketch_id: NodeId },
}

#[derive(Debug, Clone, Copy)]
pub struct SketchSolidLink {
    pub sketch_id: NodeId,
    pub depth: f32,
    pub op: SketchFeatureOp,
}

#[derive(Debug, Clone)]
pub struct NumericTransformState {
    pub mode: render_viewport::GizmoMode,
    pub axis: Option<usize>,
    pub buffer: String,
}

#[derive(Debug, Clone, Default)]
pub struct MeasureToolState {
    pub active: bool,
    pub p0: Option<Vec3>,
    pub p1: Option<Vec3>,
}

#[derive(Debug, Clone, Default)]
pub struct SectionCutState {
    pub enabled: bool,
    pub axis: usize,
    pub offset: f32,
    pub cap_fill: bool,
    pub original_meshes: HashMap<NodeId, geo_kernel::Mesh>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModalEditKind {
    Bevel,
    Inset,
    Solidify,
    LoopCut,
    EdgeSlide,
    VertexSlide,
    Bridge,
    GridFill,
    ShrinkFatten,
}

#[derive(Debug, Clone)]
pub struct ModalEditState {
    pub kind: ModalEditKind,
    pub node_id: NodeId,
    pub old_mesh: geo_kernel::Mesh,
    pub amount: f32,
    pub segments: usize,
    pub even: bool,
    pub clamp: bool,
}

