//! Unified USD-Hydra-Style Render Delegate & Immutable Scene Snapshot Contract.
//!
//! Decouples scene evaluation (`GeometryPayload`, transforms, lights, camera, PBR params)
//! from concrete renderers: Draft (Workbench), RealTime (EEVEE+), PathTracer (Cycles+),
//! and pluggable external delegates (V-Ray, Octane, Arnold, Karma).

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use core_math::{Mat4, Vec3};

use crate::geometry_payload::GeometryHandle;

/// High-level render engine tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderEngineKind {
    /// Fast modeling/CAD diagnostics & MatCap shading (Workbench equivalent).
    Draft,
    /// Real-time PBR, Meshlet LODs, Hybrid SDF & screen-space/RT effects (EEVEE+ equivalent).
    RealTime,
    /// Unbiased Monte Carlo Path Tracer (Cycles+ equivalent).
    PathTracer,
    /// Pluggable external renderer delegate (e.g., Octane, V-Ray, Karma).
    External(&'static str),
}

/// Arbitrary Output Variable (AOV) channels supported by render delegates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RenderAovKind {
    // ── Primary ─────────────────────────────────────────────────────────────
    Beauty,
    Albedo,
    Normal,
    Depth,
    Emission,
    // ── Lighting passes ─────────────────────────────────────────────────────
    DiffuseDirect,
    DiffuseIndirect,
    DiffuseColor,
    SpecularDirect,
    SpecularIndirect,
    SpecularColor,
    TransmissionDirect,
    TransmissionIndirect,
    VolumeDirect,
    VolumeIndirect,
    // ── Utility passes ──────────────────────────────────────────────────────
    AmbientOcclusion,
    Shadow,
    Mist,
    // ── Cryptomatte / ID ────────────────────────────────────────────────────
    ObjectId,
    MaterialId,
    Cryptomatte,
    // ── Vector / data ───────────────────────────────────────────────────────
    Uv,
    MotionVector,
    Position,
}

/// Light types carried in a `RenderSceneSnapshot`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderLightKind {
    Directional,
    Point,
    Area,
}

/// Immutable light descriptor for render delegates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RenderLightSnapshot {
    pub kind: RenderLightKind,
    pub position: Vec3,
    pub direction: Vec3,
    pub color: [f32; 3],
    pub intensity: f32,
    pub range: f32,
}

/// Immutable camera descriptor for render delegates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RenderCameraSnapshot {
    pub origin: Vec3,
    pub forward: Vec3,
    pub up: Vec3,
    pub right: Vec3,
    pub fov_y_rad: f32,
    pub aspect: f32,
}

impl RenderCameraSnapshot {
    /// Computes a deterministic hash of the camera pose & projection for accumulation invalidation.
    #[must_use]
    pub fn content_hash(&self) -> u64 {
        let mut h = DefaultHasher::new();
        for v in [self.origin, self.forward, self.up, self.right] {
            v.x.to_bits().hash(&mut h);
            v.y.to_bits().hash(&mut h);
            v.z.to_bits().hash(&mut h);
        }
        self.fov_y_rad.to_bits().hash(&mut h);
        self.aspect.to_bits().hash(&mut h);
        h.finish()
    }
}

/// Immutable scene primitive referencing a CoW `GeometryHandle` (`Arc<GeometryPayload>`).
#[derive(Debug, Clone)]
pub struct RenderPrimitiveSnapshot {
    pub node_key: u64,
    pub name: String,
    pub world_matrix: Mat4,
    pub payload: GeometryHandle,
    pub base_color: [f32; 3],
    pub roughness: f32,
    pub metallic: f32,
    pub emissive: f32,
}

/// Immutable, zero-copy scene snapshot consumed by all native & external render delegates.
#[derive(Debug, Clone)]
pub struct RenderSceneSnapshot {
    pub scene_hash: u64,
    pub primitives: Vec<RenderPrimitiveSnapshot>,
    pub lights: Vec<RenderLightSnapshot>,
    pub camera: RenderCameraSnapshot,
    pub env_zenith: [f32; 3],
    pub env_horizon: [f32; 3],
    pub env_ground: [f32; 3],
}

impl RenderSceneSnapshot {
    /// Builds a `RenderSceneSnapshot` and computes its deterministic geometry/light `scene_hash`.
    #[must_use]
    pub fn new(
        primitives: Vec<RenderPrimitiveSnapshot>,
        lights: Vec<RenderLightSnapshot>,
        camera: RenderCameraSnapshot,
        env_zenith: [f32; 3],
        env_horizon: [f32; 3],
        env_ground: [f32; 3],
    ) -> Self {
        let mut h = DefaultHasher::new();
        primitives.len().hash(&mut h);
        for p in &primitives {
            p.node_key.hash(&mut h);
            p.payload.payload().content_hash().hash(&mut h);
            for col in p.world_matrix.to_cols_array() {
                col.to_bits().hash(&mut h);
            }
            for c in p.base_color {
                c.to_bits().hash(&mut h);
            }
            p.roughness.to_bits().hash(&mut h);
            p.metallic.to_bits().hash(&mut h);
            p.emissive.to_bits().hash(&mut h);
        }
        lights.len().hash(&mut h);
        for l in &lights {
            std::mem::discriminant(&l.kind).hash(&mut h);
            for v in [l.position, l.direction] {
                v.x.to_bits().hash(&mut h);
                v.y.to_bits().hash(&mut h);
                v.z.to_bits().hash(&mut h);
            }
            l.intensity.to_bits().hash(&mut h);
        }
        Self {
            scene_hash: h.finish(),
            primitives,
            lights,
            camera,
            env_zenith,
            env_horizon,
            env_ground,
        }
    }
}

/// Progressive or final RGBA8 frame output returned by a `RenderDelegate`.
#[derive(Debug, Clone)]
pub struct RenderFrameOutput {
    pub width: u32,
    pub height: u32,
    pub samples_accumulated: u32,
    pub rgba8: Vec<u8>,
}

/// Pluggable Hydra-style render delegate interface implemented by native and external engines.
pub trait RenderDelegate {
    /// Unique identifier for this delegate (e.g., `"plumb.pathtracer"`).
    fn id(&self) -> &'static str;

    /// Architectural tier of this delegate.
    fn engine_kind(&self) -> RenderEngineKind;

    /// Synchronizes the delegate with a new immutable `RenderSceneSnapshot`.
    fn sync_snapshot(&mut self, snapshot: &RenderSceneSnapshot);

    /// Advances progressive rendering by one step and returns an updated RGBA8 frame if ready.
    fn render_progressive(&mut self, width: u32, height: u32) -> Option<RenderFrameOutput>;

    /// Resets progressive accumulation (e.g., on camera or scene change).
    fn reset_accumulation(&mut self);

    /// Reports whether this delegate can output the requested AOV channel.
    fn supports_aov(&self, aov: RenderAovKind) -> bool;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry_payload::{GeometryPayload, SoaMesh};
    use crate::primitives::Primitives;
    use core_math::vec3;

    #[test]
    fn test_snapshot_scene_hash_when_transform_changes_should_invalidate() {
        let cube = Primitives::create_cube(1.0);
        let handle = GeometryHandle::new(GeometryPayload::from_soa(SoaMesh::from_half_edge(&cube)));
        let cam = RenderCameraSnapshot {
            origin: vec3(0.0, 2.0, 5.0),
            forward: vec3(0.0, -0.3, -1.0).normalize(),
            up: Vec3::Y,
            right: Vec3::X,
            fov_y_rad: 0.8,
            aspect: 1.5,
        };
        let p1 = RenderPrimitiveSnapshot {
            node_key: 1,
            name: "Cube".to_string(),
            world_matrix: Mat4::IDENTITY,
            payload: handle.clone(),
            base_color: [0.8, 0.8, 0.8],
            roughness: 0.5,
            metallic: 0.0,
            emissive: 0.0,
        };
        let mut p2 = p1.clone();
        p2.world_matrix = Mat4::from_translation(vec3(1.0, 0.0, 0.0));

        let s1 = RenderSceneSnapshot::new(vec![p1], vec![], cam, [0.1; 3], [0.2; 3], [0.05; 3]);
        let s2 = RenderSceneSnapshot::new(vec![p2], vec![], cam, [0.1; 3], [0.2; 3], [0.05; 3]);
        assert_ne!(s1.scene_hash, s2.scene_hash);
    }
}
