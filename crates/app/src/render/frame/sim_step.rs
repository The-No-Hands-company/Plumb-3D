use core_math::Vec3;
use graph_engine::{Constraint, NodeData};
use std::time::Instant;

use crate::state::AppState;


pub(super) fn advance_frame_simulations(state: &mut AppState) -> super::super::scratchpad::RenderFrameScratchpad {
    let now = Instant::now();
    let delta = now.duration_since(state.last_frame_time).as_secs_f32();
    state.last_frame_time = now;
    state.fps = state.fps * 0.9 + (1.0 / delta.max(0.001)) * 0.1;

    if state.live_turntable_active {
        state.camera.yaw += delta * state.live_turntable_speed;
        state.window.request_redraw();
    }
    if let Some(bm) = state.camera_bookmark_target.clone() {
        let alpha = (delta * 8.0).clamp(0.05, 0.45);
        let tgt = core_math::Vec3::from_array(bm.target);
        state.camera.target = state.camera.target.lerp(tgt, alpha);
        state.camera.distance += (bm.distance - state.camera.distance) * alpha;
        state.camera.yaw += (bm.yaw - state.camera.yaw) * alpha;
        state.camera.pitch += (bm.pitch - state.camera.pitch) * alpha;
        state.camera.fov_y += (bm.fov_y - state.camera.fov_y) * alpha;
        if (state.camera.target - tgt).length() < 0.002
            && (bm.distance - state.camera.distance).abs() < 0.002
            && (bm.yaw - state.camera.yaw).abs() < 0.002
        {
            state.camera.target = tgt;
            state.camera.distance = bm.distance;
            state.camera.yaw = bm.yaw;
            state.camera.pitch = bm.pitch;
            state.camera.fov_y = bm.fov_y;
            state.camera_bookmark_target = None;
        } else {
            state.window.request_redraw();
        }
    }

    let mut scratch = std::mem::take(&mut state.frame_scratchpad);
    scratch.clear();

    if state.animation.is_playing {
        state.animation.step(delta, &mut state.scene);
        state.driver_registry.evaluate(
            &mut state.scene,
            state.animation.current_frame / state.animation.fps.max(1.0),
        );
        let frame = state.animation.current_frame;
        let total = (state.animation.end_frame - state.animation.start_frame).max(1.0);
        let u = ((frame - state.animation.start_frame) / total).rem_euclid(1.0);
        for c in &mut state.constraints.constraints {
            if let Constraint::Path(p) = c {
                p.u = u;
            }
        }

        // Advance dynamic physics simulation modifiers (Cloth, Particles)
        for (node_id, node) in &mut state.scene.nodes {
            if let NodeData::Mesh {
                modifier_stack,
                base_mesh,
                ..
            } = &mut node.data
            {
                let mut stepped_sim = false;
                for m in modifier_stack.modifiers_mut() {
                    if let Some(cloth) = m.downcast_mut::<geo_kernel::modifiers::deform::ClothModifier>() {
                        if !cloth.is_initialized() {
                            cloth.initialize(base_mesh);
                        }
                        cloth.step(delta.min(0.05));
                        stepped_sim = true;
                    }
                    if let Some(particles) = m.downcast_mut::<geo_kernel::modifiers::generate::ParticleSystemModifier>() {
                        if !particles.is_initialized() {
                            particles.reset();
                        }
                        particles.step(delta.min(0.05), base_mesh);
                        stepped_sim = true;
                    }
                }
                if stepped_sim {
                    scratch.dirty_sim_nodes.push(node_id);
                }
            }
        }
        for node_id in scratch.dirty_sim_nodes.drain(..) {
            state.scene.mark_dirty(node_id);
        }

        // Step live Ocean wave simulation during playback
        if let Some(prev_ocean) = state.ocean_state.as_ref() {
            let next_ocean = geo_kernel::simulate_ocean_step(
                &state.ocean_settings,
                prev_ocean.time,
                delta.min(0.05),
            );
            let ocean_mesh = geo_kernel::generate_ocean_mesh(&next_ocean);
            state.ocean_state = Some(next_ocean);
            let ocean_id = state
                .scene
                .nodes
                .iter()
                .find_map(|(id, n)| n.name.starts_with("Ocean").then_some(id));
            if let Some(id) = ocean_id {
                if let Some(node) = state.scene.nodes.get_mut(id) {
                    if let NodeData::Mesh {
                        base_mesh,
                        cached_render_mesh,
                        ..
                    } = &mut node.data
                    {
                        *base_mesh = ocean_mesh;
                        *cached_render_mesh = None;
                        state.scene.mark_dirty(id);
                    }
                }
            }
        }

        // Step Bone Dynamics secondary spring simulation on matching joints
        if !state.bone_dynamics.bones.is_empty() {
            let targets_owned: Vec<(String, Vec3)> = state
                .scene
                .nodes
                .iter()
                .filter(|&(_, node)| matches!(node.data, NodeData::Joint { .. }))
                .map(|(_, node)| (node.name.clone(), node.local_transform.translation))
                .collect();
            let targets: Vec<(&str, Vec3)> = targets_owned
                .iter()
                .map(|(name, pos)| (name.as_str(), *pos))
                .collect();
            let sim_positions = state.bone_dynamics.step(&targets, delta.min(0.05));
            let sim_map: std::collections::HashMap<String, Vec3> =
                sim_positions.into_iter().collect();
            let joint_ids: Vec<graph_engine::NodeId> = state
                .scene
                .nodes
                .iter()
                .filter_map(|(id, node)| {
                    (matches!(node.data, NodeData::Joint { .. })
                        && sim_map.contains_key(&node.name))
                    .then_some(id)
                })
                .collect();
            for id in joint_ids {
                if let Some(node) = state.scene.nodes.get_mut(id) {
                    if let Some(&pos) = sim_map.get(&node.name) {
                        node.local_transform.translation = pos;
                        state.scene.mark_dirty(id);
                    }
                }
            }
        }

        // Advance Rigid Body Dynamics World
        if state.physics.is_simulating && !state.physics.bodies.is_empty() {
            state.physics.step(&mut state.scene, delta.min(0.05));
        }
        if state.physics.is_simulating {
            if let Some(ref mut fluid) = state.active_fluid_sim {
                fluid.step(delta.min(0.033));
            }
        }
    }

    state.constraints.evaluate(&mut state.scene);

    state.sync_gpu_meshes();
    scratch
}
