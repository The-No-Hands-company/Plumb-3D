//! Builds immutable `RenderSceneSnapshot`s from `AppState` for any `RenderDelegate`.

use core_math::Vec3;
use geo_kernel::geometry_payload::{GeometryHandle, GeometryPayload};
use geo_kernel::render_delegate::{
    RenderCameraSnapshot, RenderDelegate, RenderLightKind, RenderLightSnapshot,
    RenderPrimitiveSnapshot, RenderSceneSnapshot,
};
use graph_engine::{LightType, NodeData};

use crate::state::AppState;

/// Captures an immutable, zero-copy `RenderSceneSnapshot` from the active `AppState`.
#[must_use]
pub fn build_render_scene_snapshot(state: &mut AppState) -> RenderSceneSnapshot {
    let mut primitives = Vec::new();
    let mut lights = Vec::new();

    for (idx, (_node_id, node)) in state.scene.nodes.iter_mut().enumerate() {
        if !node.visible {
            continue;
        }
        let node_key = idx as u64;

        if let Some(shared) = &node.shared_geometry {
            primitives.push(RenderPrimitiveSnapshot {
                node_key,
                name: node.name.clone(),
                world_matrix: node.world_matrix,
                payload: shared.clone(),
                base_color: [0.75, 0.77, 0.80],
                roughness: 0.45,
                metallic: 0.0,
                emissive: 0.0,
            });
            continue;
        }

        match &mut node.data {
            NodeData::Mesh {
                base_mesh,
                modifier_stack,
                materials,
                ..
            } => {
                let mut payload = GeometryPayload::from_half_edge(base_mesh.clone());
                if !modifier_stack.modifiers().is_empty() {
                    if let Ok(eval_payload) = modifier_stack.evaluate_payload(&payload) {
                        payload = (*eval_payload).clone();
                    }
                }
                let mat = materials.first();
                let (base_color, roughness, metallic, emissive) = match mat {
                    Some(m) => (
                        [m.base_color[0], m.base_color[1], m.base_color[2]],
                        m.roughness,
                        m.metallic,
                        m.emissive,
                    ),
                    None => ([0.75, 0.77, 0.80], 0.45, 0.0, 0.0),
                };

                primitives.push(RenderPrimitiveSnapshot {
                    node_key,
                    name: node.name.clone(),
                    world_matrix: node.world_matrix,
                    payload: GeometryHandle::new(payload),
                    base_color,
                    roughness,
                    metallic,
                    emissive,
                });
            }
            NodeData::Light {
                light_type,
                color,
                intensity,
                range,
                ..
            } => {
                let kind = match light_type {
                    LightType::Directional => RenderLightKind::Directional,
                    LightType::Point | LightType::Spot | LightType::Area { .. } => RenderLightKind::Point,
                };
                let position = node.world_matrix.transform_point3(Vec3::ZERO);
                let direction = node
                    .world_matrix
                    .transform_vector3(-Vec3::Y)
                    .normalize_or_zero();
                lights.push(RenderLightSnapshot {
                    kind,
                    position,
                    direction,
                    color: [color.x, color.y, color.z],
                    intensity: *intensity,
                    range: *range,
                });
            }
            _ => {}
        }
    }

    let eye = state.camera.eye_position();
    let forward = (state.camera.target - eye).normalize_or_zero();
    let right = forward.cross(Vec3::Y).normalize_or(Vec3::X);
    let up = right.cross(forward).normalize_or(Vec3::Y);
    let camera = RenderCameraSnapshot {
        origin: eye,
        forward,
        up,
        right,
        fov_y_rad: state.camera.fov_y,
        aspect: state.camera.aspect,
    };

    let world = state
        .shader_node_graph
        .evaluate_world_shader()
        .unwrap_or_default();

    RenderSceneSnapshot::new(
        primitives,
        lights,
        camera,
        world.sky_top,
        world.sky_horizon,
        world.ambient,
    )
}

/// Runs one progressive GPU Compute (or non-blocking background CPU BVH fallback) path-tracing
/// step and blits onto `view` when `ViewportShadingMode::Rendered` is active.
pub(super) fn run_progressive_viewport_pass(state: &mut AppState, view: &wgpu::TextureView) {
    let snapshot = build_render_scene_snapshot(state);
    let max_samples = state.live_pathtracer_max_samples.max(1);

    if let Some(gpu_pt) = &mut state.gpu_pathtracer_pass {
        state.pathtracer_delegate.sync_snapshot(&snapshot);
        let rw = (state.surface_config.width / 2).clamp(240, 960);
        let rh = (state.surface_config.height / 2).clamp(135, 540);
        let aperture = if state.production_render.dof_enabled {
            state.production_render.aperture
        } else {
            0.0
        };
        let focal = state.production_render.focus_distance;
        let exposure = state.exposure;
        if let Some(samples) = gpu_pt.dispatch_and_blit(
            &state.renderer.device,
            &state.renderer.queue,
            view,
            rw,
            rh,
            &snapshot.camera,
            &state.pathtracer_delegate,
            max_samples,
            aperture,
            focal,
            exposure,
        ) {
            state.live_rendered_samples = samples;
            state.live_rendered_backend = "Plumb Ray GPU";
            if samples < max_samples {
                state.window.request_redraw();
            }
            return;
        }
    }

    let rw = (state.surface_config.width / 3).clamp(160, 640);
    let rh = (state.surface_config.height / 3).clamp(90, 360);
    if let Some(frame_out) =
        state
            .cpu_pathtracer_worker
            .poll_and_submit(&snapshot, rw, rh, max_samples)
    {
        if let Some(blit) = &mut state.rendered_blit_pass {
            blit.blit_rgba8(
                &state.renderer.device,
                &state.renderer.queue,
                view,
                frame_out.width,
                frame_out.height,
                &frame_out.rgba8,
            );
        }
        state.live_rendered_samples = frame_out.samples_accumulated;
        state.live_rendered_backend = "CPU BVH (Async)";
        if frame_out.samples_accumulated < max_samples {
            state.window.request_redraw();
        }
    } else {
        state.live_rendered_backend = "CPU BVH (Async)";
        state.window.request_redraw();
    }
}
