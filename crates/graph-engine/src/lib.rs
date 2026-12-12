//! # graph-engine
//!
//! Maya-style Directed Acyclic Graph (DAG) Scene Graph, hierarchical transform cascades,
//! parametric constraints, Inverse Kinematics (IK), and animation keyframing.
//!
//! ## Key Modules
//! - [`scene`]: [`SceneGraph`] managing hierarchical DAG nodes with dirty-flag transformation cascades.
//! - [`node`]: [`SceneNode`] supporting polymorphic payload types (Meshes, Lights, Cameras, Joint Armatures, Spline Curves).
//! - [`constraint`]: Rigging constraints including [`AimConstraint`], [`ParentConstraint`], and [`PathConstraint`].
//! - [`ik`]: Analytic Two-Bone IK and iterative Cyclic Coordinate Descent (CCD) multi-joint IK solvers.
//! - [`history`]: Transactional [`Command`] trait and [`HistoryManager`] for undo/redo execution.
//! - [`animation`]: Keyframed parameter and transform tracks with linear and step interpolation.

pub mod action;
pub mod animation;
pub mod collab;
pub mod compositor;
pub mod particles;
pub mod scene_properties;
pub mod constraint;
pub mod drivers;
pub mod history;
pub mod ik;
pub mod light_linking;
pub mod material;
pub mod motion_matching;
pub mod grease_pencil;
pub mod nla;
pub mod pose_library;
pub mod node;
pub mod physics;
pub mod physics_constraints;
pub mod scene;
pub mod material_presets;
pub mod shader_eval;
pub mod shader_noise;
pub mod shader_nodes;
pub mod usda;

pub use action::{
    Action, ActionLibrary, BezierPoint2d, ExtrapolationMode, Fcurve, FcurveHandleKind,
};
pub use animation::{
    AnimationManager, AnimationTrack, InterpolationMode, Keyframe, TimeMarker, TransformTrack,
};
pub use collab::{CollabChatEntry, CollabMessage, CollabSession, CollabUser};
pub use grease_pencil::{
    GpBlendMode, GpFrame, GpLayer, GpObject, GpPoint, GpRegistry, GpSpaceType, GpStroke,
};
pub use light_linking::{LightGroup, LightGroupRegistry, LightLinkRule, LightLinkingTable};
pub use pose_library::{
    blend_snapshots, PoseLibrary, PoseSnapshot, PoseTransform,
};
pub use constraint::{
    AimConstraint, ClampToConstraint, Constraint, ConstraintStack, CopyLocationConstraint,
    CopyRotationConstraint, CopyScaleConstraint, CopyTransformsConstraint, LimitDistanceConstraint,
    LimitDistanceMode, LimitLocationConstraint, LimitRotationConstraint, LimitScaleConstraint,
    ParentConstraint, PathConstraint, StretchToConstraint, TrackAxis, TrackToConstraint,
    TransformMixMode, UpAxis,
};
pub use history::{Command, HistoryManager};
pub use ik::{solve_two_bone_ik, CcdIkSolver, IkConstraint, TwoBoneIkResult};
pub use material::{LightType, Material};
pub use material_presets::{BuiltInPreset, MaterialPreset};
pub use shader_eval::{
    ShaderBake, ShaderEvalContext, ShaderImageSampler, ShaderSample, ShaderValue,
};
pub use shader_nodes::{
    BooleanMathOp, GradientType, MathOp, MixBlendType, ShaderLink, ShaderNodeGraph,
    ShaderNodeKind, VectorMathOp, VoronoiFeature, WaveType,
};
pub use motion_matching::{
    InertializationBlend, MotionDatabase, MotionFeatureWeights, MotionMatchingController,
    MotionPose, TrajectorySample,
};
pub use nla::{AudioScrubTrack, NlaBlendMode, NlaClip, NlaMixer, NlaTrack};
pub use node::{NodeData, NodeId, SceneNode};
pub use compositor::{
    BlurFilter, CompBlendMode, CompChannel, CompositorGraph, CompositorLink, CompositorNode,
    CompositorNodeKind, FlipAxis, GlareType, SetAlphaMode,
};
pub use particles::{
    EmitterShape, Particle, ParticleEffector, ParticleEffectorKind, ParticleEmitter,
    ParticleSystem,
};
pub use physics::{CollisionShape, PhysicsWorld, RigidBodyComponent, RigidBodyType};
pub use physics_constraints::{
    AngularLimit, ConstraintRegistry, LinearLimit, MotorParams, RbConstraintKind,
    RigidBodyConstraint, SpringParams,
};
pub use scene::SceneGraph;
pub use scene_properties::{
    ColorDepth as SceneColorDepth, LengthUnit, MassUnit, OutputFormat, OutputProperties,
    SceneProperties, TimeUnit, UnitSystem,
};
pub use usda::{
    export_scene_to_usda, export_scene_to_usda_file, import_scene_from_usda,
    import_scene_from_usda_file,
};

#[cfg(test)]
mod tests;
