//! Hydra-style `RenderDelegate` implementation for `render-pathtracer` (Cycles+ tier).

use core_math::{Mat3, Vec2, Vec3};
use geo_kernel::geometry_payload::{GeometryPayload, SoaMesh};
use geo_kernel::mandelbulb::{generate_mandelbulb_mesh, MandelbulbParams};
use geo_kernel::render_delegate::{
    RenderAovKind, RenderCameraSnapshot, RenderDelegate, RenderEngineKind, RenderFrameOutput,
    RenderLightKind, RenderSceneSnapshot,
};
use geo_kernel::sdf::{SdfNode, SdfPrimitive};

use crate::bvh::Triangle;
use crate::camera::PathtracerCamera;
use crate::material::Material;
use crate::renderer::RenderBuffer;
use crate::scene::{DirectionalLightSource, PathTracerScene, PointLightSource};

/// Unified progressive path-tracer delegate consuming `RenderSceneSnapshot`.
pub struct PathTracerDelegate {
    scene: Option<PathTracerScene>,
    camera: Option<PathtracerCamera>,
    buffer: Option<RenderBuffer>,
    last_scene_hash: u64,
    last_camera_hash: u64,
    max_bounces: u32,
    max_viewport_samples: u32,
}

impl Default for PathTracerDelegate {
    fn default() -> Self {
        Self::new(4, 64)
    }
}

impl PathTracerDelegate {
    /// Creates a new `PathTracerDelegate` with configurable bounce depth and viewport sample cap.
    #[must_use]
    pub fn new(max_bounces: u32, max_viewport_samples: u32) -> Self {
        Self {
            scene: None,
            camera: None,
            buffer: None,
            last_scene_hash: 0,
            last_camera_hash: 0,
            max_bounces: max_bounces.clamp(1, 16),
            max_viewport_samples: max_viewport_samples.max(1),
        }
    }

    #[must_use]
    pub fn samples_accumulated(&self) -> u32 {
        self.buffer.as_ref().map_or(0, |b| b.samples_rendered)
    }

    #[must_use]
    pub fn last_scene_hash(&self) -> u64 {
        self.last_scene_hash
    }

    /// Packs the synced `PathTracerScene` into GPU-aligned BVH, triangle, and material buffers.
    #[must_use]
    pub fn pack_for_gpu(
        &self,
    ) -> Option<(
        Vec<crate::gpu_pathtracer::GpuBvhNode>,
        Vec<crate::gpu_pathtracer::GpuTriangle>,
        Vec<crate::gpu_pathtracer::GpuMaterial>,
    )> {
        let scene = self.scene.as_ref()?;
        Some(crate::gpu_pathtracer::pack_scene_for_gpu(scene))
    }

    /// Packs the synced `PathTracerScene` into raw byte slices for zero-dependency GPU buffer upload.
    #[must_use]
    pub fn pack_for_gpu_bytes(&self) -> Option<(Vec<u8>, Vec<u8>, Vec<u8>)> {
        let (bvh, tris, mats, _, _) = self.pack_for_gpu_bytes_with_emissives()?;
        Some((bvh, tris, mats))
    }

    /// Packs the synced `PathTracerScene` including emissive triangle indices `(bvh, tris, mats, emissive_tris, emissive_count)`.
    #[must_use]
    pub fn pack_for_gpu_bytes_with_emissives(
        &self,
    ) -> Option<(Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>, u32)> {
        let (bvh, tris, mats) = self.pack_for_gpu()?;
        if bvh.is_empty() || tris.is_empty() || mats.is_empty() {
            return None;
        }
        let emissives = crate::gpu_pathtracer::pack_emissive_indices_for_gpu(&tris, &mats);
        let e_count = emissives.len() as u32;
        let e_bytes = if emissives.is_empty() {
            bytemuck::cast_slice(&[0_u32]).to_vec()
        } else {
            bytemuck::cast_slice(&emissives).to_vec()
        };
        Some((
            bytemuck::cast_slice(&bvh).to_vec(),
            bytemuck::cast_slice(&tris).to_vec(),
            bytemuck::cast_slice(&mats).to_vec(),
            e_bytes,
            e_count,
        ))
    }

    /// Returns `(light_bytes, light_count)` for GPU storage buffer upload (always non-empty).
    #[must_use]
    pub fn pack_lights_for_gpu_bytes(&self) -> (Vec<u8>, u32) {
        let Some(scene) = &self.scene else {
            let dummy = [crate::gpu_pathtracer::GpuPtLight {
                pos_or_dir: [0.0; 4],
                color_intensity: [0.0; 4],
                dir_or_edge_u: [0.0; 4],
                edge_v_and_params: [0.0; 4],
            }];
            return (bytemuck::cast_slice(&dummy).to_vec(), 0);
        };
        let lights = crate::gpu_pathtracer::pack_lights_for_gpu(scene);
        let count = lights.len() as u32;
        if lights.is_empty() {
            let dummy = [crate::gpu_pathtracer::GpuPtLight {
                pos_or_dir: [0.0; 4],
                color_intensity: [0.0; 4],
                dir_or_edge_u: [0.0; 4],
                edge_v_and_params: [0.0; 4],
            }];
            (bytemuck::cast_slice(&dummy).to_vec(), 0)
        } else {
            (bytemuck::cast_slice(&lights).to_vec(), count)
        }
    }

    /// Returns `(sky_top, sky_horizon, sky_ground, sun_dir_and_intensity, sun_color)` for GPU PT uniforms.
    #[must_use]
    pub fn gpu_env_params(&self) -> ([f32; 4], [f32; 4], [f32; 4], [f32; 4], [f32; 4]) {
        let Some(scene) = &self.scene else {
            return (
                [0.22, 0.38, 0.72, 1.0],
                [0.55, 0.64, 0.78, 1.0],
                [0.10, 0.11, 0.13, 1.0],
                [0.55, 0.80, 0.35, 2.4],
                [1.0, 0.96, 0.88, 1.0],
            );
        };
        let top = scene.background_zenith.unwrap_or(Vec3::new(0.22, 0.38, 0.72));
        let hor = scene.background_horizon.unwrap_or(Vec3::new(0.55, 0.64, 0.78));
        let gnd = scene.background_ground.unwrap_or(Vec3::new(0.10, 0.11, 0.13));
        let (sdir, scol, sint) = if let Some(dl) = scene.directional_lights.first() {
            (dl.to_light.normalize_or_zero(), dl.color, dl.intensity * std::f32::consts::PI)
        } else {
            (
                scene.sun_direction.unwrap_or(Vec3::new(0.55, 0.80, 0.35)).normalize_or_zero(),
                scene.sun_color,
                scene.sun_intensity * 2.4,
            )
        };
        (
            [top.x, top.y, top.z, 1.0],
            [hor.x, hor.y, hor.z, 1.0],
            [gnd.x, gnd.y, gnd.z, 1.0],
            [sdir.x, sdir.y, sdir.z, sint.max(0.1)],
            [scol.x, scol.y, scol.z, 1.0],
        )
    }
}

impl RenderDelegate for PathTracerDelegate {
    fn id(&self) -> &'static str {
        "plumb.pathtracer"
    }

    fn engine_kind(&self) -> RenderEngineKind {
        RenderEngineKind::PathTracer
    }

    fn sync_snapshot(&mut self, snapshot: &RenderSceneSnapshot) {
        let cam_hash = snapshot.camera.content_hash();
        if self.scene.is_none() || snapshot.scene_hash != self.last_scene_hash {
            self.scene = Some(build_scene_from_snapshot(snapshot));
            self.last_scene_hash = snapshot.scene_hash;
            self.buffer = None;
        }
        if self.camera.is_none() || cam_hash != self.last_camera_hash {
            self.camera = Some(build_camera_from_snapshot(&snapshot.camera));
            self.last_camera_hash = cam_hash;
            self.buffer = None;
        }
    }

    fn render_progressive(&mut self, width: u32, height: u32) -> Option<RenderFrameOutput> {
        if width == 0 || height == 0 {
            return None;
        }
        let scene = self.scene.as_ref()?;
        let camera = self.camera.as_ref()?;

        let needs_alloc = self
            .buffer
            .as_ref()
            .is_none_or(|b| b.width != width || b.height != height);
        if needs_alloc {
            self.buffer = Some(RenderBuffer::new(width, height));
        }

        let buffer = self.buffer.as_mut()?;
        if buffer.samples_rendered < self.max_viewport_samples {
            buffer.render_sample_pass_adaptive(scene, camera, self.max_bounces, 0.015, None);
        }

        Some(RenderFrameOutput {
            width,
            height,
            samples_accumulated: buffer.samples_rendered,
            rgba8: buffer.to_rgba8_filmic(),
        })
    }

    fn reset_accumulation(&mut self) {
        self.buffer = None;
    }

    fn supports_aov(&self, aov: RenderAovKind) -> bool {
        matches!(
            aov,
            RenderAovKind::Beauty | RenderAovKind::Albedo | RenderAovKind::Normal
        )
    }
}

fn build_camera_from_snapshot(cam: &RenderCameraSnapshot) -> PathtracerCamera {
    let look_at = cam.origin + cam.forward.normalize_or_zero();
    let up = cam.up.normalize_or_zero();
    PathtracerCamera::new(
        cam.origin,
        look_at,
        up,
        cam.fov_y_rad.max(0.05),
        cam.aspect.max(0.05),
    )
}

fn build_scene_from_snapshot(snapshot: &RenderSceneSnapshot) -> PathTracerScene {
    let mut triangles = Vec::new();
    let mut materials = Vec::with_capacity(snapshot.primitives.len().max(1));

    for prim in &snapshot.primitives {
        let mat_id = materials.len();
        let emission = if prim.emissive > 0.0 {
            Vec3::from_array(prim.base_color) * prim.emissive
        } else {
            Vec3::ZERO
        };
        let mut mat = Material::principled(
            Vec3::from_array(prim.base_color),
            prim.metallic.clamp(0.0, 1.0),
            prim.roughness.clamp(0.02, 1.0),
            1.45,
            0.0,
            emission,
        );
        if let GeometryPayload::Sdf(sdf) = prim.payload.payload() {
            if let SdfNode::Primitive(SdfPrimitive::Mandelbulb { color, .. }) = sdf.as_ref() {
                mat = Material::principled(
                    Vec3::from_array(*color),
                    0.15,
                    0.35,
                    1.45,
                    0.0,
                    Vec3::ZERO,
                );
            }
        }
        materials.push(mat);

        let normal_mat = Mat3::from_mat4(prim.world_matrix).inverse().transpose();
        match prim.payload.payload() {
            GeometryPayload::Soa(soa) => {
                append_soa_triangles(soa, prim.world_matrix, normal_mat, mat_id, &mut triangles);
            }
            GeometryPayload::HalfEdge(mesh) => {
                let soa = SoaMesh::from_half_edge(mesh);
                append_soa_triangles(&soa, prim.world_matrix, normal_mat, mat_id, &mut triangles);
            }
            GeometryPayload::Sdf(sdf) => {
                if let SdfNode::Primitive(SdfPrimitive::Mandelbulb {
                    power,
                    iterations,
                    bailout,
                    radius,
                    ..
                }) = sdf.as_ref()
                {
                    let baked = generate_mandelbulb_mesh(&MandelbulbParams {
                        power: *power,
                        iterations: *iterations,
                        bailout: *bailout,
                        scale: *radius,
                        resolution: 40,
                    });
                    let soa = SoaMesh::from_half_edge(&baked);
                    append_soa_triangles(&soa, prim.world_matrix, normal_mat, mat_id, &mut triangles);
                }
            }
            GeometryPayload::Meshlet(_) | GeometryPayload::Vdb(_) => {}
        }
    }

    if materials.is_empty() {
        materials.push(Material::default());
    }

    let mut scene = PathTracerScene::new(triangles, materials);
    for l in &snapshot.lights {
        let color = Vec3::from_array(l.color);
        match l.kind {
            RenderLightKind::Directional => {
                scene.directional_lights.push(DirectionalLightSource {
                    to_light: (-l.direction).normalize_or_zero(),
                    color,
                    intensity: l.intensity,
                });
            }
            RenderLightKind::Point | RenderLightKind::Area => {
                scene.point_lights.push(PointLightSource {
                    position: l.position,
                    color,
                    intensity: l.intensity,
                    range: l.range.max(0.1),
                });
            }
        }
    }

    scene.background_zenith = Some(Vec3::from_array(snapshot.env_zenith));
    scene.background_horizon = Some(Vec3::from_array(snapshot.env_horizon));
    scene.background_ground = Some(Vec3::from_array(snapshot.env_ground));
    scene
}

fn append_soa_triangles(
    soa: &SoaMesh,
    world: core_math::Mat4,
    normal_mat: Mat3,
    material_id: usize,
    out: &mut Vec<Triangle>,
) {
    for &[i0_u32, i1_u32, i2_u32] in soa.indices.as_chunks::<3>().0 {
        let (i0, i1, i2) = (i0_u32 as usize, i1_u32 as usize, i2_u32 as usize);
        let (Some(&p0), Some(&p1), Some(&p2)) = (
            soa.positions.get(i0),
            soa.positions.get(i1),
            soa.positions.get(i2),
        ) else {
            continue;
        };
        let v0 = world.transform_point3(p0);
        let v1 = world.transform_point3(p1);
        let v2 = world.transform_point3(p2);
        let n0 = soa
            .normals
            .get(i0)
            .map_or(Vec3::Y, |&n| (normal_mat * n).normalize_or_zero());
        let n1 = soa
            .normals
            .get(i1)
            .map_or(Vec3::Y, |&n| (normal_mat * n).normalize_or_zero());
        let n2 = soa
            .normals
            .get(i2)
            .map_or(Vec3::Y, |&n| (normal_mat * n).normalize_or_zero());
        let uv0 = soa.uvs.get(i0).copied().unwrap_or(Vec2::ZERO);
        let uv1 = soa.uvs.get(i1).copied().unwrap_or(Vec2::ZERO);
        let uv2 = soa.uvs.get(i2).copied().unwrap_or(Vec2::ZERO);
        out.push(Triangle::new(
            v0,
            v1,
            v2,
            n0,
            n1,
            n2,
            uv0,
            uv1,
            uv2,
            material_id,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use geo_kernel::geometry_payload::GeometryHandle;
    use geo_kernel::render_delegate::{RenderCameraSnapshot, RenderPrimitiveSnapshot};
    use geo_kernel::Primitives;

    #[test]
    fn test_delegate_when_synced_and_rendered_should_produce_non_empty_frame() {
        let cube = Primitives::create_cube(1.5);
        let handle = GeometryHandle::new(GeometryPayload::from_soa(SoaMesh::from_half_edge(&cube)));
        let cam = RenderCameraSnapshot {
            origin: Vec3::new(0.0, 2.0, 4.5),
            forward: Vec3::new(0.0, -0.35, -1.0).normalize(),
            up: Vec3::Y,
            right: Vec3::X,
            fov_y_rad: 0.8,
            aspect: 16.0 / 9.0,
        };
        let prim = RenderPrimitiveSnapshot {
            node_key: 1,
            name: "Cube".to_string(),
            world_matrix: core_math::Mat4::IDENTITY,
            payload: handle,
            base_color: [0.8, 0.4, 0.3],
            roughness: 0.4,
            metallic: 0.0,
            emissive: 0.0,
        };
        let snapshot = RenderSceneSnapshot::new(
            vec![prim],
            vec![],
            cam,
            [0.2, 0.3, 0.5],
            [0.4, 0.45, 0.5],
            [0.1, 0.1, 0.1],
        );

        let mut delegate = PathTracerDelegate::new(2, 8);
        delegate.sync_snapshot(&snapshot);
        let out = delegate.render_progressive(64, 36).expect("rendered frame");
        assert_eq!(out.width, 64);
        assert_eq!(out.height, 36);
        assert_eq!(out.samples_accumulated, 1);
        assert_eq!(out.rgba8.len(), 64 * 36 * 4);
    }
}
