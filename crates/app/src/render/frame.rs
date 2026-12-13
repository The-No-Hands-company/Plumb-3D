use core_math::Vec3;
use graph_engine::{Constraint, LightType, NodeData};
use render_viewport::{GpuLight, MeshDrawCall, SubMeshMaterial};
use std::time::Instant;

use crate::state::AppState;
use crate::types::InteractionMode;

pub fn render_frame(state: &mut AppState) {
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

    let output = match state.surface.get_current_texture() {
        Ok(tex) => tex,
        Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
            state
                .surface
                .configure(&state.device, &state.surface_config);
            return;
        }
        Err(wgpu::SurfaceError::OutOfMemory) => {
            eprintln!("Out of memory");
            return;
        }
        Err(e) => {
            eprintln!("Surface error: {:?}", e);
            return;
        }
    };

    let view = output
        .texture
        .create_view(&wgpu::TextureViewDescriptor::default());

    // Update active scene camera override
    if let Some(cam_id) = state.active_camera_node {
        if let Some(cam_node) = state.scene.nodes.get(cam_id) {
            if let NodeData::Camera {
                fov_y_radians,
                z_near,
                z_far,
                aspect_ratio,
                orthographic,
                ortho_size,
            } = cam_node.data
            {
                let eye = cam_node.world_matrix.transform_point3(Vec3::ZERO);
                let view_mat = cam_node.world_matrix.inverse();
                let proj = if orthographic {
                    let h = ortho_size * 0.5;
                    let w = h * aspect_ratio;
                    core_math::Mat4::orthographic_rh(-w, w, -h, h, z_near, z_far)
                } else {
                    core_math::Mat4::perspective_rh(fov_y_radians, aspect_ratio, z_near, z_far)
                };
                state.camera.custom_view_proj = Some((proj * view_mat, eye));
            } else {
                state.camera.custom_view_proj = None;
            }
        } else {
            state.camera.custom_view_proj = None;
        }
    } else {
        state.camera.custom_view_proj = None;
    }

    for (node_id, node) in &state.scene.nodes {
        if let NodeData::Mesh { materials, .. } = &node.data {
            let sm_mats: Vec<SubMeshMaterial> = materials
                .iter()
                .map(|m| {
                    let coat_bits = ((m.clearcoat.clamp(0.0, 1.0) * 255.0).round() as u32) << 8;
                    let packed_w = (m.texture_pattern & 15) | coat_bits;
                    SubMeshMaterial {
                        color: m.base_color,
                        material: [m.metallic, m.roughness, m.emissive, packed_w as f32],
                    }
                })
                .collect();
            scratch.submesh_materials_storage.insert(node_id, sm_mats);
        }
    }

    // Ensure GPU textures are created and cached for nodes with custom textures
    let hash_material_textures = |m: &graph_engine::material::Material| -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        m.albedo_texture_path.hash(&mut h);
        m.normal_texture_path.hash(&mut h);
        m.roughness_metallic_texture_path.hash(&mut h);
        h.finish()
    };
    for (_node_id, node) in &state.scene.nodes {
        if let NodeData::Mesh { materials, .. } = &node.data {
            for m in materials {
                if m.albedo_texture_path.is_some()
                    || m.normal_texture_path.is_some()
                    || m.roughness_metallic_texture_path.is_some()
                {
                    let key = hash_material_textures(m);
                    if !state.gpu_texture_bind_groups.contains_key(&key) {
                        scratch.custom_texture_requests.push((
                            key,
                            m.albedo_texture_path.clone(),
                            m.normal_texture_path.clone(),
                            m.roughness_metallic_texture_path.clone(),
                        ));
                    }
                }
            }
        }
    }

    for (key, albedo_p, norm_p, rm_p) in scratch.custom_texture_requests.drain(..) {
        let (_albedo_tex, albedo_view) = if let Some(p) = albedo_p.and_then(|p| image::open(p).ok())
        {
            let rgba = p.to_rgba8();
            state.renderer.create_texture_from_rgba(
                rgba.width(),
                rgba.height(),
                &rgba,
                "Custom Albedo",
            )
        } else {
            state
                .renderer
                .create_texture_from_rgba(1, 1, &[255, 255, 255, 255], "White Albedo")
        };

        let (_norm_tex, norm_view) = if let Some(p) = norm_p.and_then(|p| image::open(p).ok()) {
            let rgba = p.to_rgba8();
            state.renderer.create_texture_from_rgba(
                rgba.width(),
                rgba.height(),
                &rgba,
                "Custom Normal",
            )
        } else {
            state
                .renderer
                .create_texture_from_rgba(1, 1, &[128, 128, 255, 255], "Flat Normal")
        };

        let (_rm_tex, rm_view) = if let Some(p) = rm_p.and_then(|p| image::open(p).ok()) {
            let rgba = p.to_rgba8();
            state
                .renderer
                .create_texture_from_rgba(rgba.width(), rgba.height(), &rgba, "Custom RM")
        } else {
            state
                .renderer
                .create_texture_from_rgba(1, 1, &[255, 255, 255, 255], "White RM")
        };

        let bg = state
            .renderer
            .create_pbr_texture_bind_group(&albedo_view, &norm_view, &rm_view);
        state.gpu_texture_bind_groups.insert(key, bg);
    }

    let mut meshes_to_render = Vec::new();
    let matcap_override = if state.viewport_shading == render_viewport::ViewportShadingMode::MatCapCustom {
        state.custom_matcap_bind_group.as_ref()
    } else {
        None
    };
    let gizmo_pos = state.get_gizmo_world_position();

    for (node_id, node) in &state.scene.nodes {
        if !node.visible {
            continue;
        }
        let is_active = Some(node_id) == state.selected_node;
        let is_selected = is_active || state.selected_nodes.contains(&node_id);
        match &node.data {
            NodeData::Mesh { modifier_stack, .. } => {
                if let Some(gpu_mesh) = state.gpu_mesh_cache.get(&node_id) {
                    let has_subdiv = modifier_stack.modifiers().iter().any(|m| {
                        m.is_enabled() && (m.name() == "Subdivide" || m.name() == "Catmull-Clark")
                    });
                    let show_wf = node.wireframe_override.unwrap_or_else(|| {
                        if state.optimal_display && has_subdiv {
                            false
                        } else {
                            state.show_wireframe
                                || state.overlay_settings.show_wireframe
                                || (is_active && state.interaction_mode == InteractionMode::Edit)
                        }
                    });
                    let base_rgb = state
                        .object_colors
                        .get(&node_id)
                        .copied()
                        .unwrap_or([0.72, 0.73, 0.75]);
                    let color = [base_rgb[0], base_rgb[1], base_rgb[2], 1.0];
                    let mut base_mat = state
                        .object_materials
                        .get(&node_id)
                        .copied()
                        .unwrap_or([0.0, 0.5, 0.0, 0.0]);
                    let sel_flag = if is_active {
                        48.0
                    } else if is_selected {
                        16.0
                    } else {
                        0.0
                    };
                    base_mat[3] = (base_mat[3].round() as u32 & 0xFF0F) as f32 + sel_flag;

                    if state.enable_meshlet_pipeline && state.meshlet_cache.contains_key(&node_id) {
                        scratch.meshlets_to_render.push((node_id, node.world_matrix, color, base_mat));
                        continue;
                    }
                    let sub_mats = scratch.submesh_materials_storage
                        .get(&node_id)
                        .map(|v| v.as_slice())
                        .unwrap_or(&[]);

                    let tex_bg = if state.viewport_shading
                        == render_viewport::ViewportShadingMode::MatCapCustom
                    {
                        state.custom_matcap_bind_group.as_ref()
                    } else if let NodeData::Mesh { materials, .. } = &node.data {
                        materials.first().and_then(|m| {
                            let key = hash_material_textures(m);
                            state.gpu_texture_bind_groups.get(&key)
                        })
                    } else {
                        None
                    };

                    meshes_to_render.push(MeshDrawCall {
                        mesh: gpu_mesh,
                        model_matrix: node.world_matrix,
                        color,
                        material: base_mat,
                        show_wireframe: show_wf,
                        submesh_materials: sub_mats,
                        texture_bind_group: tex_bg,
                    });
                }
            }
            NodeData::Transform if node.shared_geometry.is_some() => {
                let base_rgb = state
                    .object_colors
                    .get(&node_id)
                    .copied()
                    .unwrap_or([0.72, 0.73, 0.75]);
                let color = [base_rgb[0], base_rgb[1], base_rgb[2], 1.0];
                let mut base_mat = state
                    .object_materials
                    .get(&node_id)
                    .copied()
                    .unwrap_or([0.0, 0.5, 0.0, 0.0]);
                let sel_flag = if is_active {
                    48.0
                } else if is_selected {
                    16.0
                } else {
                    0.0
                };
                base_mat[3] = (base_mat[3].round() as u32 & 15) as f32 + sel_flag;

                if state.enable_meshlet_pipeline && state.meshlet_cache.contains_key(&node_id) {
                    scratch.meshlets_to_render.push((node_id, node.world_matrix, color, base_mat));
                } else if let Some(gpu_mesh) = state.gpu_mesh_cache.get(&node_id) {
                    meshes_to_render.push(MeshDrawCall {
                        mesh: gpu_mesh,
                        model_matrix: node.world_matrix,
                        color,
                        material: base_mat,
                        show_wireframe: state.show_wireframe,
                        submesh_materials: &[],
                        texture_bind_group: matcap_override,
                    });
                }
            }
            NodeData::Light {
                light_type,
                color,
                intensity,
                range,
                spot_inner_angle_radians,
                spot_outer_angle_radians,
            } => {
                let world_pos = node.world_matrix.transform_point3(Vec3::ZERO);
                let forward_dir = -node.world_matrix.transform_vector3(Vec3::Z).normalize();
                let type_id = match light_type {
                    LightType::Directional => 0u32,
                    LightType::Point => 1u32,
                    LightType::Spot => 2u32,
                    LightType::Area { .. } => 1u32,
                };
                let light_active = if state.light_groups.groups.iter().any(|g| g.enabled && g.exclusive) {
                    if let Some(receiver_id) = state.selected_node {
                        state.light_groups.groups.iter().any(|g| {
                            g.enabled && g.is_linked(node_id, receiver_id)
                        })
                    } else {
                        true
                    }
                } else {
                    true
                };
                let effective_intensity = if light_active { *intensity } else { 0.0 };
                scratch.scene_gpu_lights.push(GpuLight {
                    position: [world_pos.x, world_pos.y, world_pos.z, type_id as f32],
                    direction: [forward_dir.x, forward_dir.y, forward_dir.z, *range],
                    color: [color.x, color.y, color.z, effective_intensity],
                    spot_params: [
                        spot_inner_angle_radians.cos(),
                        spot_outer_angle_radians.cos(),
                        1.0,
                        0.0,
                    ],
                });
                scratch.light_glyphs.push((
                    world_pos,
                    forward_dir,
                    [color.x, color.y, color.z, 1.0],
                    type_id,
                    is_selected,
                ));
            }
            NodeData::Camera {
                fov_y_radians,
                aspect_ratio,
                ..
            } => {
                if Some(node_id) != state.active_camera_node {
                    scratch.camera_glyphs.push((
                        node.world_matrix,
                        *fov_y_radians,
                        *aspect_ratio,
                        is_selected,
                    ));
                }
            }
            NodeData::Joint { length, radius } => {
                scratch.joint_glyphs.push((node.world_matrix, *length, *radius, is_selected));
            }
            NodeData::Curve {
                spline,
                bevel_radius,
                ..
            } => {
                if *bevel_radius > 0.0 {
                    if let Some(gpu_mesh) = state.gpu_mesh_cache.get(&node_id) {
                        let base_rgb = state
                            .object_colors
                            .get(&node_id)
                            .copied()
                            .unwrap_or([0.3, 0.7, 0.95]);
                        let color = if is_selected {
                            [0.88, 0.68, 0.38, 1.0]
                        } else {
                            [base_rgb[0], base_rgb[1], base_rgb[2], 1.0]
                        };
                        let base_mat = state
                            .object_materials
                            .get(&node_id)
                            .copied()
                            .unwrap_or([0.0, 0.4, 0.0, 0.0]);
                        meshes_to_render.push(MeshDrawCall {
                            mesh: gpu_mesh,
                            model_matrix: node.world_matrix,
                            color,
                            material: base_mat,
                            show_wireframe: state.show_wireframe,
                            submesh_materials: &[],
                            texture_bind_group: matcap_override,
                        });
                    }
                }
                let sampled = spline.sample(16);
                let knots = spline
                    .points
                    .iter()
                    .map(|p| (p.position, p.handle_in, p.handle_out))
                    .collect();
                scratch.curve_glyphs.push((
                    node.world_matrix,
                    sampled,
                    knots,
                    spline.is_closed,
                    is_selected,
                ));
            }
            _ => {}
        }
    }


    let cavity = if state.show_cavity {
        state.cavity_intensity
    } else {
        0.0
    };
    if state.quad_view {
        let w = state.surface_config.width as f32;
        let h = state.surface_config.height as f32;
        let hw = (w * 0.5).max(1.0);
        let hh = (h * 0.5).max(1.0);

        let mut cam_top = state.camera.clone();
        cam_top.set_standard_view(render_viewport::StandardView::Top);
        cam_top.aspect = hw / hh;

        let mut cam_front = state.camera.clone();
        cam_front.set_standard_view(render_viewport::StandardView::Front);
        cam_front.aspect = hw / hh;

        let mut cam_right = state.camera.clone();
        cam_right.set_standard_view(render_viewport::StandardView::Right);
        cam_right.aspect = hw / hh;

        let mut cam_persp = state.camera.clone();
        cam_persp.aspect = hw / hh;

        let panes = [
            (&cam_top, [0.0, 0.0, hw, hh], true),
            (&cam_front, [hw, 0.0, hw, hh], false),
            (&cam_right, [0.0, hh, hw, hh], false),
            (&cam_persp, [hw, hh, hw, hh], false),
        ];
        for (cam, rect, clear) in panes {
            state.renderer.render_scene_in_rect(
                &view,
                &state.depth_view,
                cam,
                &meshes_to_render,
                &scratch.scene_gpu_lights,
                state.show_grid && state.overlay_settings.show_grid,
                state.viewport_shading,
                state.viewport_lighting,
                state.exposure,
                state.tonemapping,
                cavity,
                Some(rect),
                clear,
            );
        }
    } else {
        state.renderer.render_scene(
            &view,
            &state.depth_view,
            &state.camera,
            &meshes_to_render,
            &scratch.scene_gpu_lights,
            state.show_grid && state.overlay_settings.show_grid,
            state.viewport_shading,
            state.viewport_lighting,
            state.exposure,
            state.tonemapping,
            cavity,
        );
    }

    // 1b. Real-Time 3D Gaussian Splatting Radiance Pass
    if state.show_gaussian_splats {
        if let (Some(pipeline), Some(cloud)) =
            (&state.gaussian_pipeline, &mut state.active_gaussian_cloud)
        {
            if state.gaussian_depth_sort {
                cloud.sort_and_upload(
                    &state.renderer.device,
                    &state.renderer.queue,
                    state.camera.eye_position(),
                    state.camera.forward(),
                );
            }
            state.renderer.render_gaussian_splats(
                &view,
                &state.depth_view,
                pipeline,
                &state.camera,
                &[cloud],
                state.gaussian_splat_scale,
                state.gaussian_opacity_scale,
                state.surface_config.width as f32,
                state.surface_config.height as f32,
            );
        }
    }

    // 1c. GPU-Driven Meshlet Cluster Pipeline Pass

    super::passes::execute_passes(
        state,
        super::passes::FrameRenderBatch {
            output,
            view,
            scratch,
            gizmo_pos,
        },
    );
}
