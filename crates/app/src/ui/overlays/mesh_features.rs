use graph_engine::NodeData;

use crate::state::AppState;
use crate::types::*;

pub fn render(state: &mut AppState) {
    // 1. Render UV Seams Overlay in Edit Mode (Bright Crimson Red lines)
    if state.interaction_mode == InteractionMode::Edit {
        if let Some(sel_id) = state.selected_node {
            if let Some(node) = state.scene.nodes.get(sel_id) {
                if let NodeData::Mesh { base_mesh, .. } = &node.data {
                    let width = state.surface_config.width as f32;
                    let height = state.surface_config.height as f32;
                    let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
                        egui::Order::Foreground,
                        egui::Id::new("uv_seams_overlay"),
                    ));

                    for (_ek, edge) in &base_mesh.edges {
                        if edge.is_seam {
                            let he = &base_mesh.half_edges[edge.half_edge];
                            let p0 = node
                                .world_matrix
                                .transform_point3(base_mesh.vertices[he.origin].position);
                            let p1 = node
                                .world_matrix
                                .transform_point3(base_mesh.vertices[he.target].position);
                            if let (Some(s0), Some(s1)) = (
                                state.camera.world_to_screen(p0, width, height),
                                state.camera.world_to_screen(p1, width, height),
                            ) {
                                painter.line_segment(
                                    [egui::pos2(s0.x, s0.y), egui::pos2(s1.x, s1.y)],
                                    egui::Stroke::new(
                                        2.8_f32,
                                        egui::Color32::from_rgb(255, 50, 50),
                                    ),
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    // 2. Render Creased and Sharp Edges & Vertices in Edit Mode (Blender Shift+E / Shift+V Crease / Maya Hard Edges)
    if state.interaction_mode == InteractionMode::Edit {
        if let Some(sel_id) = state.selected_node {
            if let Some(node) = state.scene.nodes.get(sel_id) {
                if let NodeData::Mesh { base_mesh, .. } = &node.data {
                    let width = state.surface_config.width as f32;
                    let height = state.surface_config.height as f32;
                    let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
                        egui::Order::Foreground,
                        egui::Id::new("crease_sharp_overlay"),
                    ));

                    for (_ek, edge) in &base_mesh.edges {
                        if edge.crease_weight > 0.0 || edge.is_sharp {
                            let he = &base_mesh.half_edges[edge.half_edge];
                            let p0 = node
                                .world_matrix
                                .transform_point3(base_mesh.vertices[he.origin].position);
                            let p1 = node
                                .world_matrix
                                .transform_point3(base_mesh.vertices[he.target].position);
                            if let (Some(s0), Some(s1)) = (
                                state.camera.world_to_screen(p0, width, height),
                                state.camera.world_to_screen(p1, width, height),
                            ) {
                                let (color, stroke_w) = if edge.crease_weight > 0.0 {
                                    (
                                        egui::Color32::from_rgb(217, 70, 239),
                                        1.8 + edge.crease_weight * 2.5,
                                    )
                                } else {
                                    (egui::Color32::from_rgb(6, 182, 212), 2.2)
                                };
                                painter.line_segment(
                                    [egui::pos2(s0.x, s0.y), egui::pos2(s1.x, s1.y)],
                                    egui::Stroke::new(stroke_w, color),
                                );
                            }
                        }
                    }

                    // Render Vertex Crease Halos
                    for (_vk, vertex) in &base_mesh.vertices {
                        if vertex.crease_weight > 0.0 {
                            let p = node.world_matrix.transform_point3(vertex.position);
                            if let Some(s) = state.camera.world_to_screen(p, width, height) {
                                let pos = egui::pos2(s.x, s.y);
                                let halo_r = 4.0 + vertex.crease_weight * 3.5;
                                painter.circle_stroke(
                                    pos,
                                    halo_r,
                                    egui::Stroke::new(
                                        1.8_f32,
                                        egui::Color32::from_rgb(56, 189, 248),
                                    ),
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    // 3. Render Subdivision Control Cage Overlay in Edit Mode (3ds Max Subd Cage / Blender Optimal Display Cage)
    if state.show_subd_cage && state.interaction_mode == InteractionMode::Edit {
        if let Some(sel_id) = state.selected_node {
            if let Some(node) = state.scene.nodes.get(sel_id) {
                if let NodeData::Mesh {
                    base_mesh,
                    modifier_stack,
                    ..
                } = &node.data
                {
                    let has_subdiv = modifier_stack.modifiers().iter().any(|m| {
                        m.is_enabled() && (m.name() == "Subdivide" || m.name() == "Catmull-Clark")
                    });

                    if has_subdiv {
                        let width = state.surface_config.width as f32;
                        let height = state.surface_config.height as f32;
                        let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
                            egui::Order::Foreground,
                            egui::Id::new("subd_control_cage_overlay"),
                        ));

                        // 1. Draw control cage edges
                        for (ek, edge) in &base_mesh.edges {
                            let he = &base_mesh.half_edges[edge.half_edge];
                            let p0 = node
                                .world_matrix
                                .transform_point3(base_mesh.vertices[he.origin].position);
                            let p1 = node
                                .world_matrix
                                .transform_point3(base_mesh.vertices[he.target].position);
                            if let (Some(s0), Some(s1)) = (
                                state.camera.world_to_screen(p0, width, height),
                                state.camera.world_to_screen(p1, width, height),
                            ) {
                                let is_selected = state.selected_edges.contains(&ek);
                                let (color, stroke_w) = if is_selected {
                                    (egui::Color32::from_rgb(255, 230, 80), 2.5_f32)
                                } else {
                                    (egui::Color32::from_rgb(255, 150, 40), 1.4_f32)
                                };
                                painter.line_segment(
                                    [egui::pos2(s0.x, s0.y), egui::pos2(s1.x, s1.y)],
                                    egui::Stroke::new(stroke_w, color),
                                );
                            }
                        }

                        // 2. Draw control cage vertices
                        for (vk, v) in &base_mesh.vertices {
                            let p = node.world_matrix.transform_point3(v.position);
                            if let Some(s) = state.camera.world_to_screen(p, width, height) {
                                let pos = egui::pos2(s.x, s.y);
                                let is_selected = state.selected_vertices.contains(&vk);
                                if is_selected {
                                    painter.circle_filled(
                                        pos,
                                        4.5_f32,
                                        egui::Color32::from_rgb(255, 230, 80),
                                    );
                                    painter.circle_stroke(
                                        pos,
                                        4.5_f32,
                                        egui::Stroke::new(1.5_f32, egui::Color32::WHITE),
                                    );
                                } else {
                                    painter.circle_filled(
                                        pos,
                                        3.0_f32,
                                        egui::Color32::from_rgb(255, 150, 40),
                                    );
                                    painter.circle_stroke(
                                        pos,
                                        3.0_f32,
                                        egui::Stroke::new(1.0_f32, egui::Color32::BLACK),
                                    );
                                }
                            }
                        }

                        // 3. Status indicator pill in top overlay
                        let cage_pill_rect = egui::Rect::from_min_size(
                            egui::pos2(width - 290.0, 45.0),
                            egui::vec2(275.0, 24.0),
                        );
                        painter.rect_filled(
                            cage_pill_rect,
                            4.0,
                            egui::Color32::from_black_alpha(200),
                        );
                        painter.rect_stroke(
                            cage_pill_rect,
                            4.0,
                            egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(255, 150, 40)),
                        );
                        painter.text(
                            cage_pill_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            format!(
                                "SUBD CONTROL CAGE | Optimal: {}",
                                if state.optimal_display { "ON" } else { "OFF" }
                            ),
                            egui::FontId::proportional(11.0),
                            egui::Color32::from_rgb(255, 220, 160),
                        );
                    }
                }
            }
        }
    }

    // 4. Render Face Normals Overlay (Blender Edit Mode: Face Normals Whiskers)
    if state.show_face_normals && state.interaction_mode == InteractionMode::Edit {
        if let Some(sel_id) = state.selected_node {
            if let Some(node) = state.scene.nodes.get(sel_id) {
                if let NodeData::Mesh { base_mesh, .. } = &node.data {
                    let width = state.surface_config.width as f32;
                    let height = state.surface_config.height as f32;
                    let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
                        egui::Order::Foreground,
                        egui::Id::new("face_normals_overlay"),
                    ));

                    let normal_mat = node.world_matrix.inverse().transpose();
                    let len = state.normal_display_length;
                    for (fk, face) in &base_mesh.faces {
                        let local_c = base_mesh.face_centroid(fk);
                        let world_c = node.world_matrix.transform_point3(local_c);
                        let world_n = normal_mat
                            .transform_vector3(face.normal)
                            .normalize_or_zero();
                        let world_tip = world_c + world_n * len;

                        if let (Some(s0), Some(s1)) = (
                            state.camera.world_to_screen(world_c, width, height),
                            state.camera.world_to_screen(world_tip, width, height),
                        ) {
                            painter.line_segment(
                                [egui::pos2(s0.x, s0.y), egui::pos2(s1.x, s1.y)],
                                egui::Stroke::new(1.6_f32, egui::Color32::from_rgb(6, 182, 212)),
                            );
                            painter.circle_filled(
                                egui::pos2(s1.x, s1.y),
                                2.2_f32,
                                egui::Color32::from_rgb(34, 211, 238),
                            );
                        }
                    }
                }
            }
        }
    }

    // 5. Render Vertex Normals Overlay (Blender Edit Mode: Vertex Normals Whiskers)
    if state.show_vertex_normals && state.interaction_mode == InteractionMode::Edit {
        if let Some(sel_id) = state.selected_node {
            if let Some(node) = state.scene.nodes.get(sel_id) {
                if let NodeData::Mesh { base_mesh, .. } = &node.data {
                    let width = state.surface_config.width as f32;
                    let height = state.surface_config.height as f32;
                    let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
                        egui::Order::Foreground,
                        egui::Id::new("vertex_normals_overlay"),
                    ));

                    let normal_mat = node.world_matrix.inverse().transpose();
                    let len = state.normal_display_length;
                    for (_vk, vertex) in &base_mesh.vertices {
                        let world_p = node.world_matrix.transform_point3(vertex.position);
                        let world_n = normal_mat
                            .transform_vector3(vertex.normal)
                            .normalize_or_zero();
                        let world_tip = world_p + world_n * len;

                        if let (Some(s0), Some(s1)) = (
                            state.camera.world_to_screen(world_p, width, height),
                            state.camera.world_to_screen(world_tip, width, height),
                        ) {
                            painter.line_segment(
                                [egui::pos2(s0.x, s0.y), egui::pos2(s1.x, s1.y)],
                                egui::Stroke::new(1.4_f32, egui::Color32::from_rgb(96, 165, 250)),
                            );
                        }
                    }
                }
            }
        }
    }

    // 6. Render Architectural CAD Dimension Line Overlay between Selected Vertices
    if state.interaction_mode == InteractionMode::Edit && state.selected_vertices.len() == 2 {
        if let Some(sel_id) = state.selected_node {
            if let Some(node) = state.scene.nodes.get(sel_id) {
                if let NodeData::Mesh { base_mesh, .. } = &node.data {
                    let mut iter = state.selected_vertices.iter();
                    if let (Some(&v0), Some(&v1)) = (iter.next(), iter.next()) {
                    if let (Some(vert0), Some(vert1)) =
                        (base_mesh.vertices.get(v0), base_mesh.vertices.get(v1))
                    {
                        let w0 = node.world_matrix.transform_point3(vert0.position);
                        let w1 = node.world_matrix.transform_point3(vert1.position);
                        let width = state.surface_config.width as f32;
                        let height = state.surface_config.height as f32;

                        if let (Some(s0), Some(s1)) = (
                            state.camera.world_to_screen(w0, width, height),
                            state.camera.world_to_screen(w1, width, height),
                        ) {
                            let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
                                egui::Order::Foreground,
                                egui::Id::new("cad_dimension_overlay"),
                            ));

                            let p_a = egui::pos2(s0.x, s0.y);
                            let p_b = egui::pos2(s1.x, s1.y);
                            let stroke =
                                egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(255, 215, 100));

                            // Main dimension line
                            painter.line_segment([p_a, p_b], stroke);

                            // End tick marks
                            let dir = (p_b - p_a).normalized();
                            let perp = egui::vec2(-dir.y, dir.x) * 6.0_f32;
                            painter.line_segment([p_a - perp, p_a + perp], stroke);
                            painter.line_segment([p_b - perp, p_b + perp], stroke);

                            // Distance text badge at midpoint
                            let mid = p_a + (p_b - p_a) * 0.5_f32;
                            let dist_3d = (w1 - w0).length();
                            let text = format!("{:.3}m", dist_3d);

                            let text_color = egui::Color32::from_rgb(255, 240, 180);
                            let bg_color = egui::Color32::from_rgba_premultiplied(15, 18, 25, 230);
                            let font_id = egui::FontId::monospace(11.0);

                            let text_galley = painter.layout_no_wrap(text, font_id, text_color);
                            let pad = egui::vec2(6.0_f32, 3.0_f32);
                            let badge_rect =
                                egui::Rect::from_center_size(mid, text_galley.size() + pad);

                            painter.rect_filled(badge_rect, 4.0_f32, bg_color);
                            painter.rect_stroke(
                                badge_rect,
                                4.0_f32,
                                egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(255, 215, 100)),
                            );
                            painter.galley(badge_rect.min + pad * 0.5_f32, text_galley, text_color);
                        }
                    }
                    }
                }
            }
        }
    }

    // 7. Render 3-Point Vertex CAD Corner Angle Overlay (Edit Mode: 3 Selected Vertices)
    if state.interaction_mode == InteractionMode::Edit && state.selected_vertices.len() == 3 {
        if let Some(sel_id) = state.selected_node {
            if let Some(node) = state.scene.nodes.get(sel_id) {
                if let NodeData::Mesh { base_mesh, .. } = &node.data {
                    let mut iter = state.selected_vertices.iter();
                    if let (Some(&v0), Some(&v1), Some(&v2)) =
                        (iter.next(), iter.next(), iter.next())
                    {
                        if let (Some(vert0), Some(vert1), Some(vert2)) = (
                            base_mesh.vertices.get(v0),
                            base_mesh.vertices.get(v1),
                            base_mesh.vertices.get(v2),
                        ) {
                        let w0 = node.world_matrix.transform_point3(vert0.position);
                        let w1 = node.world_matrix.transform_point3(vert1.position);
                        let w2 = node.world_matrix.transform_point3(vert2.position);
                        let width = state.surface_config.width as f32;
                        let height = state.surface_config.height as f32;

                        // Find vertex apex: the vertex that is connected to both others via edges, or w1 as default
                        let (apex_w, a_w, b_w) = {
                            let connected_0_1 = base_mesh.find_edge(v0, v1).is_some();
                            let connected_0_2 = base_mesh.find_edge(v0, v2).is_some();
                            let connected_1_2 = base_mesh.find_edge(v1, v2).is_some();

                            if connected_0_1 && connected_0_2 {
                                (w0, w1, w2)
                            } else if connected_1_2 && connected_0_2 {
                                (w2, w0, w1)
                            } else {
                                (w1, w0, w2)
                            }
                        };

                        let u = (a_w - apex_w).normalize_or_zero();
                        let v = (b_w - apex_w).normalize_or_zero();
                        let dot = u.dot(v).clamp(-1.0, 1.0);
                        let angle_rad = dot.acos();
                        let angle_deg = angle_rad.to_degrees();

                        if let (Some(s_apex), Some(s_a), Some(s_b)) = (
                            state.camera.world_to_screen(apex_w, width, height),
                            state.camera.world_to_screen(a_w, width, height),
                            state.camera.world_to_screen(b_w, width, height),
                        ) {
                            let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
                                egui::Order::Foreground,
                                egui::Id::new("cad_angle_overlay"),
                            ));

                            let p_c = egui::pos2(s_apex.x, s_apex.y);
                            let p_a = egui::pos2(s_a.x, s_a.y);
                            let p_b = egui::pos2(s_b.x, s_b.y);

                            let stroke =
                                egui::Stroke::new(1.8_f32, egui::Color32::from_rgb(250, 204, 21));

                            // Ray lines connecting apex to arms
                            let dir_a = (p_a - p_c).normalized();
                            let dir_b = (p_b - p_c).normalized();
                            let arm_len = 28.0_f32;
                            painter.line_segment([p_c, p_c + dir_a * arm_len], stroke);
                            painter.line_segment([p_c, p_c + dir_b * arm_len], stroke);

                            // Arc curve representing the angle
                            let mid_dir = (dir_a + dir_b).normalized();
                            let arc_pt = p_c + mid_dir * (arm_len * 0.85);
                            painter.line_segment([p_c + dir_a * (arm_len * 0.7), arc_pt], stroke);
                            painter.line_segment([arc_pt, p_c + dir_b * (arm_len * 0.7)], stroke);

                            // Angle badge
                            let text = format!("∠ {:.1}°", angle_deg);
                            let text_color = egui::Color32::from_rgb(254, 240, 138);
                            let bg_color = egui::Color32::from_rgba_premultiplied(20, 24, 33, 230);
                            let font_id = egui::FontId::monospace(11.0);

                            let text_galley = painter.layout_no_wrap(text, font_id, text_color);
                            let pad = egui::vec2(6.0_f32, 3.0_f32);
                            let badge_pos = p_c + mid_dir * (arm_len + 16.0);
                            let badge_rect =
                                egui::Rect::from_center_size(badge_pos, text_galley.size() + pad);

                            painter.rect_filled(badge_rect, 4.0_f32, bg_color);
                            painter.rect_stroke(
                                badge_rect,
                                4.0_f32,
                                egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(250, 204, 21)),
                            );
                            painter.galley(badge_rect.min + pad * 0.5_f32, text_galley, text_color);
                        }
                        }
                    }
                }
            }
        }
    }

    // 8. Render Selected Edge Length Calipers (Edit Mode, Edge Selection Level)
    if state.interaction_mode == InteractionMode::Edit
        && !state.selected_edges.is_empty()
        && state.sub_element_level == SubElementLevel::Edge
    {
        if let Some(sel_id) = state.selected_node {
            if let Some(node) = state.scene.nodes.get(sel_id) {
                if let NodeData::Mesh { base_mesh, .. } = &node.data {
                    let width = state.surface_config.width as f32;
                    let height = state.surface_config.height as f32;
                    let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
                        egui::Order::Foreground,
                        egui::Id::new("cad_edge_length_overlay"),
                    ));

                    // Show length badges for selected edges (capped at 16 to avoid visual clutter)
                    for &ek in state.selected_edges.iter().take(16) {
                        if let Some(edge) = base_mesh.edges.get(ek) {
                            let he = &base_mesh.half_edges[edge.half_edge];
                            let p0 = node
                                .world_matrix
                                .transform_point3(base_mesh.vertices[he.origin].position);
                            let p1 = node
                                .world_matrix
                                .transform_point3(base_mesh.vertices[he.target].position);

                            let mid = (p0 + p1) * 0.5_f32;
                            let len_3d = (p1 - p0).length();

                            if let Some(s_mid) = state.camera.world_to_screen(mid, width, height) {
                                let badge_center = egui::pos2(s_mid.x, s_mid.y - 10.0);
                                let text = format!("{:.3}m", len_3d);
                                let text_color = egui::Color32::from_rgb(255, 230, 140);
                                let bg_color =
                                    egui::Color32::from_rgba_premultiplied(18, 22, 30, 220);
                                let font_id = egui::FontId::monospace(10.0);

                                let text_galley = painter.layout_no_wrap(text, font_id, text_color);
                                let pad = egui::vec2(5.0_f32, 2.5_f32);
                                let badge_rect = egui::Rect::from_center_size(
                                    badge_center,
                                    text_galley.size() + pad,
                                );

                                painter.rect_filled(badge_rect, 3.0_f32, bg_color);
                                painter.rect_stroke(
                                    badge_rect,
                                    3.0_f32,
                                    egui::Stroke::new(
                                        0.8_f32,
                                        egui::Color32::from_rgb(250, 204, 21),
                                    ),
                                );
                                painter.galley(
                                    badge_rect.min + pad * 0.5_f32,
                                    text_galley,
                                    text_color,
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    // 9. Render Selected Face Total Surface Area Badge (Edit Mode, Face Selection Level)
    if state.interaction_mode == InteractionMode::Edit
        && !state.selected_faces.is_empty()
        && state.sub_element_level == SubElementLevel::Face
    {
        if let Some(sel_id) = state.selected_node {
            if let Some(node) = state.scene.nodes.get(sel_id) {
                if let NodeData::Mesh { base_mesh, .. } = &node.data {
                    let width = state.surface_config.width as f32;
                    let height = state.surface_config.height as f32;
                    let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
                        egui::Order::Foreground,
                        egui::Id::new("cad_face_area_overlay"),
                    ));

                    let mut total_area = 0.0_f32;
                    let mut centroid_sum = core_math::Vec3::ZERO;
                    let mut face_count = 0;

                    for &fk in &state.selected_faces {
                        if base_mesh.faces.get(fk).is_some() {
                            let face_verts = base_mesh.face_vertices(fk);
                            if face_verts.len() >= 3 {
                                // Compute polygon 3D area using cross products
                                let mut local_poly_area = 0.0_f32;
                                let v0 = node
                                    .world_matrix
                                    .transform_point3(base_mesh.vertices[face_verts[0]].position);
                                for i in 1..(face_verts.len() - 1) {
                                    let v1 = node.world_matrix.transform_point3(
                                        base_mesh.vertices[face_verts[i]].position,
                                    );
                                    let v2 = node.world_matrix.transform_point3(
                                        base_mesh.vertices[face_verts[i + 1]].position,
                                    );
                                    let cross = (v1 - v0).cross(v2 - v0);
                                    local_poly_area += 0.5_f32 * cross.length();
                                }
                                total_area += local_poly_area;

                                let c = node
                                    .world_matrix
                                    .transform_point3(base_mesh.face_centroid(fk));
                                centroid_sum += c;
                                face_count += 1;
                            }
                        }
                    }

                    if face_count > 0 {
                        let avg_centroid = centroid_sum / (face_count as f32);
                        if let Some(s_c) = state.camera.world_to_screen(avg_centroid, width, height)
                        {
                            let badge_pos = egui::pos2(s_c.x, s_c.y - 16.0);
                            let text = if face_count == 1 {
                                format!("Area: {:.4} m²", total_area)
                            } else {
                                format!("Total Area: {:.4} m² ({} Faces)", total_area, face_count)
                            };
                            let text_color = egui::Color32::from_rgb(186, 230, 253);
                            let bg_color = egui::Color32::from_rgba_premultiplied(12, 28, 48, 230);
                            let font_id = egui::FontId::monospace(11.0);

                            let text_galley = painter.layout_no_wrap(text, font_id, text_color);
                            let pad = egui::vec2(6.0_f32, 3.5_f32);
                            let badge_rect =
                                egui::Rect::from_center_size(badge_pos, text_galley.size() + pad);

                            painter.rect_filled(badge_rect, 4.0_f32, bg_color);
                            painter.rect_stroke(
                                badge_rect,
                                4.0_f32,
                                egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(56, 189, 248)),
                            );
                            painter.galley(badge_rect.min + pad * 0.5_f32, text_galley, text_color);
                        }
                    }
                }
            }
        }
    }

    if state.show_mesh_diagnostics {
        render_mesh_diagnostics_overlay(state);
    }
    if state.show_line_art {
        render_line_art_overlay(state);
    }
}

fn render_line_art_overlay(state: &AppState) {
    let width = state.surface_config.width as f32;
    let height = state.surface_config.height as f32;
    let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("line_art_freestyle_overlay"),
    ));
    let view_dir = state.camera.forward();
    let ink = egui::Stroke::new(1.6_f32, egui::Color32::from_rgb(15, 18, 22));
    for node in state.scene.nodes.values() {
        if !node.visible {
            continue;
        }
        if let NodeData::Mesh { base_mesh, .. } = &node.data {
            let local_view = node
                .world_matrix
                .inverse()
                .transform_vector3(view_dir)
                .normalize_or_zero();
            let segments = geo_kernel::line_art::extract_line_art_contours(
                base_mesh,
                local_view,
                35.0_f32.to_radians(),
            );
            for (p0, p1) in segments {
                let w0 = node.world_matrix.transform_point3(p0);
                let w1 = node.world_matrix.transform_point3(p1);
                if let (Some(s0), Some(s1)) = (
                    state.camera.world_to_screen(w0, width, height),
                    state.camera.world_to_screen(w1, width, height),
                ) {
                    painter.line_segment([egui::pos2(s0.x, s0.y), egui::pos2(s1.x, s1.y)], ink);
                }
            }
        }
    }
}

fn render_mesh_diagnostics_overlay(state: &AppState) {
    let Some(sel_id) = state.selected_node else {
        return;
    };
    let Some(node) = state.scene.nodes.get(sel_id) else {
        return;
    };
    let NodeData::Mesh { base_mesh, .. } = &node.data else {
        return;
    };

    let width = state.surface_config.width as f32;
    let height = state.surface_config.height as f32;
    let painter = state.egui_ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("mesh_diagnostics_overlay"),
    ));

    let non_manifold: std::collections::HashSet<_> =
        base_mesh.select_non_manifold_edges().into_iter().collect();
    let boundary: std::collections::HashSet<_> =
        base_mesh.select_boundary_edges().into_iter().collect();

    for (ek, edge) in &base_mesh.edges {
        let color = if non_manifold.contains(&ek) {
            Some((2.6_f32, egui::Color32::from_rgb(255, 40, 220)))
        } else if boundary.contains(&ek) {
            Some((2.0_f32, egui::Color32::from_rgb(40, 220, 255)))
        } else {
            None
        };
        let Some((stroke_w, col)) = color else {
            continue;
        };
        let he = &base_mesh.half_edges[edge.half_edge];
        let p0 = node
            .world_matrix
            .transform_point3(base_mesh.vertices[he.origin].position);
        let p1 = node
            .world_matrix
            .transform_point3(base_mesh.vertices[he.target].position);
        if let (Some(s0), Some(s1)) = (
            state.camera.world_to_screen(p0, width, height),
            state.camera.world_to_screen(p1, width, height),
        ) {
            painter.line_segment([egui::pos2(s0.x, s0.y), egui::pos2(s1.x, s1.y)], egui::Stroke::new(stroke_w, col));
        }
    }

    for fk in base_mesh.select_ngon_faces() {
        let verts = base_mesh.face_vertices(fk);
        if verts.is_empty() {
            continue;
        }
        let centroid = verts
            .iter()
            .filter_map(|&vk| base_mesh.vertices.get(vk).map(|v| v.position))
            .fold(core_math::Vec3::ZERO, |acc, p| acc + p)
            / (verts.len() as f32);
        let world_c = node.world_matrix.transform_point3(centroid);
        if let Some(sc) = state.camera.world_to_screen(world_c, width, height) {
            painter.circle_filled(egui::pos2(sc.x, sc.y), 4.5, egui::Color32::from_rgb(255, 190, 40));
        }
    }

    for vk in base_mesh.select_pole_vertices(5) {
        if let Some(v) = base_mesh.vertices.get(vk) {
            let wp = node.world_matrix.transform_point3(v.position);
            if let Some(sc) = state.camera.world_to_screen(wp, width, height) {
                painter.circle_filled(egui::pos2(sc.x, sc.y), 4.0, egui::Color32::from_rgb(255, 60, 60));
            }
        }
    }

    for v in base_mesh.vertices.values().take(1500) {
        let wp = node.world_matrix.transform_point3(v.position);
        let wn = node.world_matrix.transform_vector3(v.normal).normalize_or_zero();
        let tip = wp + wn * 0.12;
        if let (Some(s0), Some(s1)) = (
            state.camera.world_to_screen(wp, width, height),
            state.camera.world_to_screen(tip, width, height),
        ) {
            painter.line_segment(
                [egui::pos2(s0.x, s0.y), egui::pos2(s1.x, s1.y)],
                egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(90, 170, 255)),
            );
        }
    }
}
