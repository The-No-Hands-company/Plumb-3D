//! Interactive 2-Point Viewport Measure / Caliper Tape & Live CAD Section-Cut Overlay.

use core_math::Vec3;
use graph_engine::{NodeData, NodeId};

use crate::state::AppState;

/// Renders the 2-Point Measure Tape and Live CAD Section-Cut overlays.
pub fn render(state: &mut AppState) {
    render_measure_tool(state);
    render_section_cut_hud(state);
}

fn render_measure_tool(state: &mut AppState) {
    if !state.measure_tool.active {
        return;
    }

    let ctx = state.egui_ctx.clone();
    let width = state.surface_config.width as f32;
    let height = state.surface_config.height as f32;
    let unit_scale = state.unit_scale();
    let unit_suf = state.unit_suffix();

    // Handle click-to-pick in viewport when pointer is not over egui widgets
    if ctx.input(|i| i.pointer.primary_clicked()) && !ctx.wants_pointer_input() {
        if let Some(pos) = ctx.input(|i| i.pointer.interact_pos()) {
            let ray = state.get_screen_ray(pos.x as f64, pos.y as f64);
            let mut best: Option<(f32, Vec3)> = None;
            for (_, node) in &state.scene.nodes {
                if !node.visible {
                    continue;
                }
                if let NodeData::Mesh { base_mesh, .. } = &node.data {
                    if let Some(hit) = base_mesh.raycast(&ray, &node.world_matrix) {
                        if best.is_none_or(|(d, _)| hit.distance < d) {
                            best = Some((hit.distance, hit.point));
                        }
                    }
                }
            }
            if let Some((_, pt)) = best {
                if state.measure_tool.p0.is_none()
                    || (state.measure_tool.p0.is_some() && state.measure_tool.p1.is_some())
                {
                    state.measure_tool.p0 = Some(pt);
                    state.measure_tool.p1 = None;
                } else {
                    state.measure_tool.p1 = Some(pt);
                }
            }
        }
    }

    // Draw 3D points & line in viewport
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("measure_tape_painter"),
    ));
    let accent = egui::Color32::from_rgb(255, 210, 80);

    if let Some(p0) = state.measure_tool.p0 {
        if let Some(s0) = state.camera.world_to_screen(p0, width, height) {
            painter.circle_filled(egui::pos2(s0.x, s0.y), 5.0_f32, accent);
            if let Some(p1) = state.measure_tool.p1 {
                if let Some(s1) = state.camera.world_to_screen(p1, width, height) {
                    painter.circle_filled(egui::pos2(s1.x, s1.y), 5.0_f32, accent);
                    painter.line_segment(
                        [egui::pos2(s0.x, s0.y), egui::pos2(s1.x, s1.y)],
                        egui::Stroke::new(2.0_f32, accent),
                    );
                    let delta = p1 - p0;
                    let dist = delta.length() * unit_scale;
                    let mid = egui::pos2((s0.x + s1.x) * 0.5, (s0.y + s1.y) * 0.5 - 16.0);
                    let txt = format!("{:.2} {}", dist, unit_suf);
                    let rect = egui::Rect::from_center_size(
                        mid,
                        egui::vec2(txt.len() as f32 * 7.0 + 14.0, 20.0),
                    );
                    painter.rect_filled(rect, 4.0, egui::Color32::from_black_alpha(220));
                    painter.rect_stroke(rect, 4.0, egui::Stroke::new(1.0_f32, accent));
                    painter.text(
                        mid,
                        egui::Align2::CENTER_CENTER,
                        txt,
                        egui::FontId::proportional(11.5),
                        egui::Color32::WHITE,
                    );
                }
            }
        }
    }

    // Floating Measure Tape HUD
    let mut active = state.measure_tool.active;
    egui::Area::new(egui::Id::new("measure_tool_hud"))
        .fixed_pos(egui::pos2(160.0, 64.0))
        .order(egui::Order::Foreground)
        .show(&ctx, |ui| {
            egui::Frame::window(&ctx.style())
                .fill(egui::Color32::from_rgba_premultiplied(24, 28, 36, 238))
                .stroke(egui::Stroke::new(1.0_f32, accent))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("Measure Tape").strong().color(accent));
                        if let (Some(p0), Some(p1)) = (state.measure_tool.p0, state.measure_tool.p1) {
                            let d = (p1 - p0) * unit_scale;
                            let len = d.length();
                            let horiz = (d.x * d.x + d.z * d.z).sqrt();
                            let angle = d.y.atan2(horiz).to_degrees();
                            ui.label(format!(
                                "Dist: {:.2} {} (Δ {:.2}, {:.2}, {:.2}) | Slope: {:.1}°",
                                len, unit_suf, d.x, d.y, d.z, angle
                            ));
                        } else if state.measure_tool.p0.is_some() {
                            ui.label("Click 2nd point on model...");
                        } else {
                            ui.label("Click 1st point on model...");
                        }
                        if ui.small_button("Clear").clicked() {
                            state.measure_tool.p0 = None;
                            state.measure_tool.p1 = None;
                        }
                        if ui.small_button("Close").clicked() {
                            active = false;
                        }
                    });
                });
        });
    state.measure_tool.active = active;
}

fn apply_section_cut(state: &mut AppState) {
    let ids: Vec<NodeId> = state.scene.nodes.keys().collect();
    for id in ids {
        let Some(orig) = state.section_cut.original_meshes.get(&id).cloned() else {
            continue;
        };
        if let Some(node) = state.scene.nodes.get_mut(id) {
            if let NodeData::Mesh {
                base_mesh,
                cached_render_mesh,
                ..
            } = &mut node.data
            {
                let mut clipped = orig.clone();
                let to_remove: Vec<_> = clipped
                    .faces
                    .keys()
                    .filter(|&fk| {
                        let wc = node
                            .world_matrix
                            .transform_point3(clipped.face_centroid(fk));
                        wc[state.section_cut.axis] > state.section_cut.offset
                    })
                    .collect();
                let had_removed = !to_remove.is_empty();
                for fk in to_remove {
                    clipped.delete_face(fk);
                }
                if state.section_cut.cap_fill && had_removed {
                    let ax = state.section_cut.axis;
                    let (u_ax, v_ax) = match ax {
                        0 => (1, 2),
                        1 => (0, 2),
                        _ => (0, 1),
                    };
                    let mut boundary_pts: Vec<(geo_kernel::VertexKey, Vec3)> = clipped
                        .edges
                        .iter()
                        .filter_map(|(_, e)| {
                            let he0 = clipped.half_edges.get(e.half_edge)?;
                            let is_boundary = he0.face.is_none()
                                || clipped
                                    .half_edges
                                    .get(he0.twin)
                                    .is_none_or(|t| t.face.is_none());
                            if is_boundary {
                                Some((he0.origin, clipped.vertices[he0.origin].position))
                            } else {
                                None
                            }
                        })
                        .collect();
                    boundary_pts.sort_by_key(|(vk, _)| *vk);
                    boundary_pts.dedup_by_key(|(vk, _)| *vk);
                    if boundary_pts.len() >= 3 {
                        let centroid = boundary_pts
                            .iter()
                            .fold(Vec3::ZERO, |acc, (_, p)| acc + *p)
                            / boundary_pts.len() as f32;
                        boundary_pts.sort_by(|(_, a), (_, b)| {
                            let ang_a = (a[v_ax] - centroid[v_ax]).atan2(a[u_ax] - centroid[u_ax]);
                            let ang_b = (b[v_ax] - centroid[v_ax]).atan2(b[u_ax] - centroid[u_ax]);
                            ang_a
                                .partial_cmp(&ang_b)
                                .unwrap_or(std::cmp::Ordering::Equal)
                        });
                        let cap_vks: Vec<_> = boundary_pts.into_iter().map(|(vk, _)| vk).collect();
                        let _ = clipped.add_face(&cap_vks);
                        let _ = clipped.recalculate_face_normals(false);
                    }
                }
                *base_mesh = clipped;
                *cached_render_mesh = None;
                state.scene.mark_dirty(id);
            }
        }
    }
    state.sync_gpu_meshes();
}

fn restore_section_cut(state: &mut AppState) {
    let originals: Vec<(NodeId, geo_kernel::Mesh)> =
        state.section_cut.original_meshes.drain().collect();
    for (id, orig) in originals {
        if let Some(node) = state.scene.nodes.get_mut(id) {
            if let NodeData::Mesh {
                base_mesh,
                cached_render_mesh,
                ..
            } = &mut node.data
            {
                *base_mesh = orig;
                *cached_render_mesh = None;
                state.scene.mark_dirty(id);
            }
        }
    }
    state.sync_gpu_meshes();
}

/// Toggles live CAD Section-Cut on/off safely, caching/restoring original meshes.
pub fn toggle_section_cut(state: &mut AppState) {
    if state.section_cut.enabled {
        state.section_cut.enabled = false;
        restore_section_cut(state);
    } else {
        state.section_cut.original_meshes.clear();
        for (id, node) in &state.scene.nodes {
            if node.visible {
                if let NodeData::Mesh { base_mesh, .. } = &node.data {
                    state.section_cut.original_meshes.insert(id, base_mesh.clone());
                }
            }
        }
        state.section_cut.enabled = true;
        apply_section_cut(state);
    }
}

fn render_section_cut_hud(state: &mut AppState) {
    if !state.section_cut.enabled {
        return;
    }
    let ctx = state.egui_ctx.clone();
    let mut changed = false;
    let mut close = false;
    let unit_suf = state.unit_suffix();
    let unit_scale = state.unit_scale();

    egui::Area::new(egui::Id::new("section_cut_hud"))
        .fixed_pos(egui::pos2(160.0, 102.0))
        .order(egui::Order::Foreground)
        .show(&ctx, |ui| {
            egui::Frame::window(&ctx.style())
                .fill(egui::Color32::from_rgba_premultiplied(24, 28, 36, 238))
                .stroke(egui::Stroke::new(
                    1.0_f32,
                    egui::Color32::from_rgb(100, 220, 180),
                ))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("CAD Section Cut")
                                .strong()
                                .color(egui::Color32::from_rgb(100, 220, 180)),
                        );
                        for (lbl, ax) in [("X", 0usize), ("Y", 1usize), ("Z", 2usize)] {
                            if ui.selectable_label(state.section_cut.axis == ax, lbl).clicked() {
                                state.section_cut.axis = ax;
                                changed = true;
                            }
                        }
                        let cur_disp = state.section_cut.offset * unit_scale;
                        if ui
                            .add(
                                egui::Slider::new(&mut state.section_cut.offset, -3.0..=3.0)
                                    .text(format!("({:.2} {})", cur_disp, unit_suf)),
                            )
                            .changed()
                        {
                            changed = true;
                        }
                        if ui
                            .checkbox(&mut state.section_cut.cap_fill, "Cap Fill")
                            .changed()
                        {
                            changed = true;
                        }
                        if ui.small_button("Exit Section").clicked() {
                            close = true;
                        }
                    });
                });
        });

    if close {
        state.section_cut.enabled = false;
        restore_section_cut(state);
    } else if changed {
        apply_section_cut(state);
    }
}
