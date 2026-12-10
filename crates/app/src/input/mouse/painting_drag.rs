use crate::state::AppState;
use crate::types::*;
use core_math::Vec3;
use graph_engine::NodeData;
use winit::dpi::PhysicalPosition;

pub fn handle_painting_cursor_moved(state: &mut AppState, position: PhysicalPosition<f64>) -> bool {
    if state.is_orbiting || state.is_panning {
        return false;
    }
    if state.interaction_mode != InteractionMode::WeightPaint
        && state.interaction_mode != InteractionMode::VertexPaint
        && state.interaction_mode != InteractionMode::TexturePaint
        && state.interaction_mode != InteractionMode::Sculpt
    {
        return false;
    }

    let ray = state.get_screen_ray(position.x, position.y);
    if let Some(sel_id) = state.selected_node {
        if let Some(node) = state.scene.nodes.get(sel_id) {
            if state.interaction_mode == InteractionMode::Sculpt && state.vdb_sculpt_enabled {
                if let Some(vdb) = state.vdb_sculpt_grids.get(&sel_id) {
                    let inv = node.world_matrix.inverse();
                    let local_o = inv.transform_point3(ray.origin);
                    let local_d = inv.transform_vector3(ray.direction).normalize_or_zero();
                    if let Some((lp, ln)) = vdb.raycast_sdf(local_o, local_d, 100.0) {
                        let wp = node.world_matrix.transform_point3(lp);
                        let wn = node.world_matrix.transform_vector3(ln).normalize_or_zero();
                        state.last_sculpt_hit = Some((wp, wn));
                    } else {
                        state.last_sculpt_hit = None;
                    }
                }
            } else if let NodeData::Mesh { base_mesh, .. } = &node.data {
                if let Some(hit) = base_mesh.raycast(&ray, &node.world_matrix) {
                    state.last_sculpt_hit = Some((hit.point, hit.normal));
                } else {
                    state.last_sculpt_hit = None;
                }
            }
        }
    }

    if state.interaction_mode == InteractionMode::WeightPaint {
        if state.weight_paint_tool == WeightPaintTool::LinearGradient
            && state.weight_gradient_start.is_some()
        {
            let ray = state.get_screen_ray(position.x, position.y);
            let mut hit_found = false;
            if let Some(sel_id) = state.selected_node {
                if let Some(node) = state.scene.nodes.get(sel_id) {
                    if let NodeData::Mesh { base_mesh, .. } = &node.data {
                        if let Some(hit) = base_mesh.raycast(&ray, &node.world_matrix) {
                            state.weight_gradient_end = Some(hit.point);
                            hit_found = true;
                        }
                    }
                }
            }
            if !hit_found {
                if let Some(start) = state.weight_gradient_start {
                    let cam_fwd =
                        (state.camera.target - state.camera.eye_position()).normalize_or_zero();
                    let denom = ray.direction.dot(cam_fwd);
                    if denom.abs() > 1e-4 {
                        let t = (start - ray.origin).dot(cam_fwd) / denom;
                        if t > 0.0 {
                            state.weight_gradient_end = Some(ray.origin + ray.direction * t);
                        }
                    }
                }
            }
        } else if state.is_weight_painting {
            state.weight_paint_step(position.x, position.y);
        }
    } else if state.interaction_mode == InteractionMode::VertexPaint && state.is_vertex_painting {
        state.vertex_paint_step(position.x, position.y);
    } else if state.interaction_mode == InteractionMode::TexturePaint && state.is_texture_painting {
        state.texture_paint_step(position.x, position.y);
    } else if state.interaction_mode == InteractionMode::Sculpt {
        if state.is_sculpting {
            let motion_delta = state.last_mouse_pos.map(|(lx, ly)| {
                let dx = (position.x - lx) as f32;
                let dy = (position.y - ly) as f32;
                let cam_right = (state.camera.target - state.camera.eye_position())
                    .cross(Vec3::Y)
                    .normalize_or_zero();
                let cam_up = Vec3::Y;
                (cam_right * dx - cam_up * dy) * 0.005
            });
            state.sculpt_step(position.x, position.y, motion_delta);
            if let Some(sel_id) = state.selected_node {
                state.sync_sculpt_gpu_mesh(sel_id);
            } else {
                state.sync_gpu_meshes();
            }
        }
    }

    state.last_mouse_pos = Some((position.x, position.y));
    state.window.request_redraw();
    true
}

fn evaluate_stencil(state: &AppState, screen_x: f32, screen_y: f32) -> f32 {
    if !state.sculpt_stencil_enabled {
        return 1.0;
    }
    let (cx, cy) = state.sculpt_stencil_pos;
    let dx = screen_x - cx;
    let dy = screen_y - cy;
    let angle = -state.sculpt_stencil_angle;
    let (cos_a, sin_a) = (angle.cos(), angle.sin());
    let rx = dx * cos_a - dy * sin_a;
    let ry = dx * sin_a + dy * cos_a;
    let scale = state.sculpt_stencil_scale.max(10.0);
    let u = rx / scale;
    let v = ry / scale;
    if u.abs() > 1.0 || v.abs() > 1.0 {
        0.0
    } else {
        state.sculpt_stencil_alpha.evaluate(u, v)
    }
}

impl AppState {
    pub fn sculpt_step(&mut self, x: f64, y: f64, motion_delta: Option<Vec3>) {
        let stencil_mult = evaluate_stencil(self, x as f32, y as f32);
        if stencil_mult < 1e-4 {
            return;
        }

        let ray = self.get_screen_ray(x, y);
        if let Some(sel_id) = self.selected_node {
            if let Some(node) = self.scene.nodes.get_mut(sel_id) {
                let world_mat = node.world_matrix;
                let inv_mat = world_mat.inverse();
                if let NodeData::Mesh { base_mesh, .. } = &mut node.data {
                    let hit_opt = if self.vdb_sculpt_enabled {
                        self.vdb_sculpt_grids.get(&sel_id).and_then(|vdb| {
                            let local_o = inv_mat.transform_point3(ray.origin);
                            let local_d = inv_mat.transform_vector3(ray.direction).normalize_or_zero();
                            vdb.raycast_sdf(local_o, local_d, 100.0).map(|(lp, ln)| {
                                (
                                    world_mat.transform_point3(lp),
                                    world_mat.transform_vector3(ln).normalize_or_zero(),
                                )
                            })
                        })
                    } else {
                        base_mesh
                            .raycast(&ray, &world_mat)
                            .map(|h| (h.point, h.normal))
                    };
                    if let Some((hit_point, hit_normal)) = hit_opt {
                        self.last_sculpt_hit = Some((hit_point, hit_normal));

                        let (effective_world_pt, has_leash_moved) = if self.sculpt_lazy_mouse.enabled {
                            let was_none = self.sculpt_lazy_mouse.current_pos.is_none();
                            let (pt, dir) = self.sculpt_lazy_mouse.update(hit_point);
                            (pt, was_none || dir.length_squared() > 1e-6)
                        } else {
                            (hit_point, true)
                        };

                        if !has_leash_moved {
                            return;
                        }

                        let prev_dab = self.last_sculpt_dab_world;
                        self.last_sculpt_dab_world = Some(effective_world_pt);

                        let is_drag_deform = matches!(
                            self.sculpt_settings.brush,
                            geo_kernel::SculptBrush::Grab
                                | geo_kernel::SculptBrush::SnakeHook
                                | geo_kernel::SculptBrush::ElasticMove
                                | geo_kernel::SculptBrush::Nudge
                                | geo_kernel::SculptBrush::Thumb
                        );
                        let max_sub_dabs = if self.vdb_sculpt_enabled {
                            2
                        } else if self.dyntopo.enabled {
                            3
                        } else {
                            8
                        };
                        let spacing_frac = self.sculpt_settings.stroke_spacing.clamp(0.05, 1.0);
                        let step_spacing = (self.sculpt_settings.radius * spacing_frac).max(0.02);
                        let dab_points: Vec<Vec3> = match prev_dab {
                            Some(p0) if !is_drag_deform => {
                                let d = (effective_world_pt - p0).length();
                                let steps = ((d / step_spacing).ceil() as usize).clamp(1, max_sub_dabs);
                                (1..=steps)
                                    .map(|i| p0.lerp(effective_world_pt, i as f32 / steps as f32))
                                    .collect()
                            }
                            _ => vec![effective_world_pt],
                        };

                        let local_hit_normal = inv_mat.transform_vector3(hit_normal).normalize_or_zero();
                        if local_hit_normal.length_squared() < 1e-6 {
                            return;
                        }
                        let local_motion_delta = motion_delta.map(|m| inv_mat.transform_vector3(m));

                        let mut active_settings = self.sculpt_settings;
                        let pressure = if self.stylus_pressure_active {
                            self.stylus_pressure
                        } else {
                            1.0
                        };
                        let velocity = local_motion_delta
                            .map(|m| m.length() * 60.0)
                            .unwrap_or(0.0);
                        let (eff_radius, eff_strength) = self
                            .brush_dynamics
                            .effective_radius_and_strength(
                                active_settings.radius,
                                active_settings.strength * stencil_mult,
                                pressure,
                                velocity,
                            );
                        active_settings.radius = eff_radius;
                        active_settings.strength = eff_strength;

                        if self.vdb_sculpt_enabled {
                            let vs = self.vdb_voxel_size.clamp(0.03, 0.25);
                            let needs_rebuild = self
                                .vdb_sculpt_grids
                                .get(&sel_id)
                                .map(|g| (g.voxel_size - vs).abs() > 1e-4)
                                .unwrap_or(true);
                            if needs_rebuild {
                                let grid = geo_kernel::openvdb::mesh_to_level_set(
                                    base_mesh,
                                    geo_kernel::openvdb::LevelSetConfig {
                                        voxel_size: vs,
                                        half_width_voxels: 3.0,
                                    },
                                );
                                self.vdb_sculpt_grids.insert(sel_id, grid);
                            }
                            if let Some(vdb) = self.vdb_sculpt_grids.get_mut(&sel_id) {
                                let mut touched = 0usize;
                                for world_dab in dab_points.iter().copied() {
                                    let lp = inv_mat.transform_point3(world_dab);
                                    touched += vdb.apply_sculpt_brush(
                                        lp,
                                        local_hit_normal,
                                        &active_settings,
                                        local_motion_delta,
                                    );
                                    if self.sculpt_symmetry_x {
                                        touched += vdb.apply_sculpt_brush(
                                            Vec3::new(-lp.x, lp.y, lp.z),
                                            Vec3::new(-local_hit_normal.x, local_hit_normal.y, local_hit_normal.z),
                                            &active_settings,
                                            local_motion_delta.map(|m| Vec3::new(-m.x, m.y, m.z)),
                                        );
                                    }
                                    if self.sculpt_symmetry_y {
                                        touched += vdb.apply_sculpt_brush(
                                            Vec3::new(lp.x, -lp.y, lp.z),
                                            Vec3::new(local_hit_normal.x, -local_hit_normal.y, local_hit_normal.z),
                                            &active_settings,
                                            local_motion_delta.map(|m| Vec3::new(m.x, -m.y, m.z)),
                                        );
                                    }
                                    if self.sculpt_symmetry_z {
                                        touched += vdb.apply_sculpt_brush(
                                            Vec3::new(lp.x, lp.y, -lp.z),
                                            Vec3::new(local_hit_normal.x, local_hit_normal.y, -local_hit_normal.z),
                                            &active_settings,
                                            local_motion_delta.map(|m| Vec3::new(m.x, m.y, -m.z)),
                                        );
                                    }
                                    if self.radial_symmetry.enabled && self.radial_symmetry.count > 1 {
                                        let radial_hits = self
                                            .radial_symmetry
                                            .transform_hit(lp, local_hit_normal);
                                        for (rad_pt, rad_norm) in radial_hits.into_iter().skip(1) {
                                            touched += vdb.apply_sculpt_brush(
                                                rad_pt,
                                                rad_norm,
                                                &active_settings,
                                                local_motion_delta,
                                            );
                                        }
                                    }
                                }
                                if touched > 0 {
                                    self.vdb_dirty = true;
                                    if self.last_vdb_extract_time.elapsed().as_millis() >= 33 {
                                        let cache = self
                                            .vdb_isosurface_caches
                                            .entry(sel_id)
                                            .or_default();
                                        *base_mesh = cache.update_dirty(vdb, 0.0);
                                        self.scene.mark_dirty(sel_id);
                                        self.vdb_dirty = false;
                                        self.last_vdb_extract_time = std::time::Instant::now();
                                    }
                                }
                            }
                            return;
                        }

                        let use_corner_table = !self.dyntopo.enabled
                            && base_mesh.faces.len() > geo_kernel::CORNER_TABLE_AUTO_TIER_FACES
                            && geo_kernel::CornerSculptBrush::from_sculpt_settings(
                                Vec3::ZERO,
                                local_hit_normal,
                                &active_settings,
                            )
                            .is_some();

                        if use_corner_table {
                            let ct = self
                                .corner_table_sculpts
                                .entry(sel_id)
                                .or_insert_with(|| geo_kernel::CornerTable::from_mesh(base_mesh));
                            if ct.positions.len() != base_mesh.vertices.len() {
                                *ct = geo_kernel::CornerTable::from_mesh(base_mesh);
                            }
                            let mut ct_touched = 0usize;
                            for world_dab in dab_points.into_iter() {
                                let lp = inv_mat.transform_point3(world_dab);
                                if let Some(b) = geo_kernel::CornerSculptBrush::from_sculpt_settings(
                                    lp,
                                    local_hit_normal,
                                    &active_settings,
                                ) {
                                    ct_touched += ct.apply_sculpt_brush(&b);
                                }
                                if self.sculpt_symmetry_x {
                                    if let Some(b) = geo_kernel::CornerSculptBrush::from_sculpt_settings(
                                        Vec3::new(-lp.x, lp.y, lp.z),
                                        Vec3::new(-local_hit_normal.x, local_hit_normal.y, local_hit_normal.z),
                                        &active_settings,
                                    ) {
                                        ct_touched += ct.apply_sculpt_brush(&b);
                                    }
                                }
                                if self.sculpt_symmetry_y {
                                    if let Some(b) = geo_kernel::CornerSculptBrush::from_sculpt_settings(
                                        Vec3::new(lp.x, -lp.y, lp.z),
                                        Vec3::new(local_hit_normal.x, -local_hit_normal.y, local_hit_normal.z),
                                        &active_settings,
                                    ) {
                                        ct_touched += ct.apply_sculpt_brush(&b);
                                    }
                                }
                                if self.sculpt_symmetry_z {
                                    if let Some(b) = geo_kernel::CornerSculptBrush::from_sculpt_settings(
                                        Vec3::new(lp.x, lp.y, -lp.z),
                                        Vec3::new(local_hit_normal.x, local_hit_normal.y, -local_hit_normal.z),
                                        &active_settings,
                                    ) {
                                        ct_touched += ct.apply_sculpt_brush(&b);
                                    }
                                }
                            }
                            if ct_touched > 0 {
                                ct.sync_positions_and_normals_to_mesh(base_mesh);
                                node.is_dirty = true;
                            }
                            return;
                        }

                        let stamp_dab = |mesh: &mut geo_kernel::Mesh,
                                         pt: Vec3,
                                         norm: Vec3,
                                         motion: Option<Vec3>,
                                         refine_dyntopo: bool| {
                            if self.dyntopo.enabled && refine_dyntopo {
                                let _ = mesh.apply_dyntopo_sculpt(
                                    pt,
                                    norm,
                                    &active_settings,
                                    &self.dyntopo,
                                    motion,
                                );
                            } else if active_settings.brush == geo_kernel::SculptBrush::VdmStamp {
                                let stamp = self.active_vdm_preset.build_stamp(32);
                                mesh.apply_vdm_stamp(
                                    pt,
                                    norm,
                                    active_settings.radius,
                                    active_settings.strength * 0.25,
                                    &stamp,
                                );
                            } else {
                                mesh.apply_sculpt_brush(pt, norm, &active_settings, motion);
                            }
                            if self.polypaint_active {
                                mesh.apply_polypaint_stroke(pt, &self.polypaint_settings);
                            }
                        };

                        let last_dab_idx = dab_points.len().saturating_sub(1);
                        for (dab_idx, world_dab) in dab_points.into_iter().enumerate() {
                            let refine_dyntopo = dab_idx == last_dab_idx;
                            let local_hit_point = inv_mat.transform_point3(world_dab);
                            stamp_dab(
                                base_mesh,
                                local_hit_point,
                                local_hit_normal,
                                local_motion_delta,
                                refine_dyntopo,
                            );

                            if self.sculpt_symmetry_x {
                                stamp_dab(
                                    base_mesh,
                                    Vec3::new(-local_hit_point.x, local_hit_point.y, local_hit_point.z),
                                    Vec3::new(-local_hit_normal.x, local_hit_normal.y, local_hit_normal.z),
                                    local_motion_delta.map(|m| Vec3::new(-m.x, m.y, m.z)),
                                    refine_dyntopo,
                                );
                            }
                            if self.sculpt_symmetry_y {
                                stamp_dab(
                                    base_mesh,
                                    Vec3::new(local_hit_point.x, -local_hit_point.y, local_hit_point.z),
                                    Vec3::new(local_hit_normal.x, -local_hit_normal.y, local_hit_normal.z),
                                    local_motion_delta.map(|m| Vec3::new(m.x, -m.y, m.z)),
                                    refine_dyntopo,
                                );
                            }
                            if self.sculpt_symmetry_z {
                                stamp_dab(
                                    base_mesh,
                                    Vec3::new(local_hit_point.x, local_hit_point.y, -local_hit_point.z),
                                    Vec3::new(local_hit_normal.x, local_hit_normal.y, -local_hit_normal.z),
                                    local_motion_delta.map(|m| Vec3::new(m.x, m.y, -m.z)),
                                    refine_dyntopo,
                                );
                            }
                            if self.radial_symmetry.enabled && self.radial_symmetry.count > 1 {
                                let radial_hits = self
                                    .radial_symmetry
                                    .transform_hit(local_hit_point, local_hit_normal);
                                for (rad_point, rad_norm) in radial_hits.into_iter().skip(1) {
                                    stamp_dab(
                                        base_mesh,
                                        rad_point,
                                        rad_norm,
                                        local_motion_delta,
                                        refine_dyntopo,
                                    );
                                }
                            }
                        }
                        self.scene.mark_dirty(sel_id);
                    }
                }
            }
        }
    }

    pub fn weight_paint_step(&mut self, x: f64, y: f64) {
        let ray = self.get_screen_ray(x, y);
        if let Some(sel_id) = self.selected_node {
            if let Some(node) = self.scene.nodes.get_mut(sel_id) {
                let world_mat = node.world_matrix;
                let inv_mat = world_mat.inverse();
                if let NodeData::Mesh { base_mesh, .. } = &mut node.data {
                    if let Some(hit) = base_mesh.raycast(&ray, &world_mat) {
                        self.last_sculpt_hit = Some((hit.point, hit.normal));
                        let local_hit_point = inv_mat.transform_point3(hit.point);

                        if self.active_vertex_group.is_none() {
                            if let Some(first_vg) = base_mesh.vertex_groups.first() {
                                self.active_vertex_group = Some(first_vg.name.clone());
                            } else {
                                let idx = base_mesh.add_vertex_group("Group.001");
                                self.active_vertex_group =
                                    Some(base_mesh.vertex_groups[idx].name.clone());
                            }
                        }

                        if self.weight_paint_tool == crate::types::WeightPaintTool::NormalizeBrush {
                            base_mesh.apply_normalize_weight_brush(
                                local_hit_point,
                                self.weight_brush_radius,
                                self.weight_brush_strength,
                                self.weight_brush_falloff,
                            );
                            self.scene.mark_dirty(sel_id);
                        } else if let Some(ref group_name) = self.active_vertex_group {
                            base_mesh.apply_weight_brush(
                                group_name,
                                local_hit_point,
                                self.weight_brush_target,
                                self.weight_brush_radius,
                                self.weight_brush_strength,
                                self.weight_brush_falloff,
                            );
                            self.scene.mark_dirty(sel_id);
                        }
                    }
                }
            }
        }
    }

    pub fn vertex_paint_step(&mut self, x: f64, y: f64) {
        let ray = self.get_screen_ray(x, y);
        if let Some(sel_id) = self.selected_node {
            if let Some(node) = self.scene.nodes.get_mut(sel_id) {
                let world_mat = node.world_matrix;
                let inv_mat = world_mat.inverse();
                if let NodeData::Mesh {
                    base_mesh,
                    cached_render_mesh,
                    ..
                } = &mut node.data
                {
                    if let Some(hit) = base_mesh.raycast(&ray, &world_mat) {
                        self.last_sculpt_hit = Some((hit.point, hit.normal));
                        let local_hit_point = inv_mat.transform_point3(hit.point);

                        base_mesh.apply_color_brush(
                            local_hit_point,
                            self.vertex_paint_color,
                            self.vertex_paint_radius,
                            self.vertex_paint_strength,
                            self.vertex_paint_falloff,
                        );
                        *cached_render_mesh = None;
                        self.scene.mark_dirty(sel_id);
                    }
                }
            }
        }
    }

    pub fn texture_paint_step(&mut self, x: f64, y: f64) {
        let ray = self.get_screen_ray(x, y);
        if let Some(sel_id) = self.selected_node {
            if let Some(node) = self.scene.nodes.get_mut(sel_id) {
                let world_mat = node.world_matrix;
                let inv_mat = world_mat.inverse();
                if let NodeData::Mesh { base_mesh, .. } = &mut node.data {
                    if let Some(hit) = base_mesh.raycast(&ray, &world_mat) {
                        self.last_sculpt_hit = Some((hit.point, hit.normal));
                        let local_hit_point = inv_mat.transform_point3(hit.point);

                        let tex = self.paint_textures.entry(sel_id).or_insert_with(|| {
                            geo_kernel::PaintTexture::new(1024, 1024, [220, 220, 220, 255])
                        });

                        base_mesh.paint_texture_3d(local_hit_point, &self.texture_paint_brush, tex);
                        self.scene.mark_dirty(sel_id);
                    }
                }
            }
        }
    }
}
