//! Core `AppState` domain methods (status, theme, units, associative sketch sync, modal edit).

use super::definition::AppState;
use super::types::*;
use graph_engine::NodeId;
use std::collections::HashMap;
use std::time::Instant;

impl AppState {
    pub fn set_status_message(&mut self, msg: impl Into<String>) {
        self.status_toast = Some((msg.into(), Instant::now()));
    }

    /// Executes a history command and surfaces any failure to the viewport status toast.
    pub fn execute_command(&mut self, cmd: Box<dyn graph_engine::Command>) -> bool {
        match self.history.execute(cmd, &mut self.scene) {
            Ok(()) => true,
            Err(err) => {
                self.set_status_message(format!("Command failed: {err}"));
                false
            }
        }
    }

    pub fn set_theme(&mut self, theme: crate::ui::theme::ThemePreset) {
        self.current_theme = theme;
        crate::ui::theme::apply_theme(&self.egui_ctx, theme);
    }

    pub fn unit_scale(&self) -> f32 {
        match self.scene_unit {
            geo_kernel::UnitType::Mm => 1000.0,
            geo_kernel::UnitType::Cm => 100.0,
            geo_kernel::UnitType::In => 39.3701,
            _ => 1.0,
        }
    }

    pub fn unit_suffix(&self) -> &'static str {
        match self.scene_unit {
            geo_kernel::UnitType::Mm => "mm",
            geo_kernel::UnitType::Cm => "cm",
            geo_kernel::UnitType::In => "in",
            _ => "m",
        }
    }

    /// Re-solves linked CAD sketches and regenerates downstream extruded solids.
    pub fn sync_sketch_solids(&mut self) {
        self.sketch_solid_links.retain(|solid_id, link| {
            self.scene.nodes.get(*solid_id).is_some()
                && self.scene.nodes.get(link.sketch_id).is_some()
        });
        let links: Vec<(NodeId, SketchSolidLink)> = self
            .sketch_solid_links
            .iter()
            .map(|(&k, &v)| (k, v))
            .collect();
        let mut any_updated = false;
        for (solid_id, link) in links {
            let regenerated = self.scene.nodes.get(link.sketch_id).and_then(|n| {
                if let graph_engine::NodeData::Sketch { sketch, .. } = &n.data {
                    let mut solved = sketch.clone();
                    let _ = geo_kernel::solve_sketch(&mut solved, geo_kernel::SolverConfig::default());
                    match link.op {
                        SketchFeatureOp::Extrude => geo_kernel::extrude_sketch(&solved, link.depth).ok(),
                        SketchFeatureOp::Revolve => geo_kernel::revolve_sketch(
                            &solved,
                            core_math::Vec2::ZERO,
                            core_math::Vec2::Y,
                            link.depth.to_radians().clamp(0.1, std::f32::consts::TAU),
                            32,
                        )
                        .ok(),
                        SketchFeatureOp::Sweep { path_node_id } => {
                            let path_pts: Option<Vec<core_math::Vec3>> =
                                self.scene.nodes.get(path_node_id).and_then(|pn| {
                                    if let graph_engine::NodeData::Curve { spline, .. } = &pn.data {
                                        Some(if spline.points.len() >= 2 {
                                            spline.sample(12)
                                        } else {
                                            spline.points.iter().map(|bp| bp.position).collect()
                                        })
                                    } else {
                                        None
                                    }
                                });
                            path_pts.and_then(|pts| geo_kernel::sweep_sketch_along_points(&solved, &pts).ok())
                        }
                        SketchFeatureOp::Loft { other_sketch_id } => {
                            let other = self.scene.nodes.get(other_sketch_id).and_then(|on| {
                                if let graph_engine::NodeData::Sketch { sketch: sk2, .. } = &on.data {
                                    let mut s2 = sk2.clone();
                                    let _ = geo_kernel::solve_sketch(&mut s2, geo_kernel::SolverConfig::default());
                                    Some(s2)
                                } else {
                                    None
                                }
                            });
                            other.and_then(|s2| geo_kernel::loft_sketches(&solved, &s2).ok())
                        }
                    }
                } else {
                    None
                }
            });
            if let Some(new_mesh) = regenerated {
                if let Some(solid_node) = self.scene.nodes.get_mut(solid_id) {
                    if let graph_engine::NodeData::Mesh {
                        base_mesh,
                        cached_render_mesh,
                        ..
                    } = &mut solid_node.data
                    {
                        *base_mesh = new_mesh;
                        *cached_render_mesh = None;
                        self.scene.mark_dirty(solid_id);
                        any_updated = true;
                    }
                }
            }
        }
        if any_updated {
            self.sync_gpu_meshes();
        }
    }

    /// Starts a live modal viewport edit (Bevel / Inset / Solidify) on the active mesh.
    pub fn start_modal_edit(&mut self, kind: ModalEditKind) {
        let Some(sel_id) = self.selected_node else {
            return;
        };
        let old_mesh = match self.scene.nodes.get(sel_id).map(|n| &n.data) {
            Some(graph_engine::NodeData::Mesh { base_mesh, .. }) => base_mesh.clone(),
            _ => return,
        };
        let default_amount = match kind {
            ModalEditKind::Bevel => 0.08,
            ModalEditKind::Inset => 0.12,
            ModalEditKind::Solidify => 0.15,
            ModalEditKind::LoopCut => 0.5,
            ModalEditKind::EdgeSlide | ModalEditKind::VertexSlide => 0.0,
            ModalEditKind::Bridge | ModalEditKind::GridFill => 0.0,
            ModalEditKind::ShrinkFatten => 0.05,
        };
        let default_segments = match kind {
            ModalEditKind::Bridge => 1,
            ModalEditKind::GridFill => 2,
            _ => 2,
        };
        self.modal_edit = Some(ModalEditState {
            kind,
            node_id: sel_id,
            old_mesh,
            amount: default_amount,
            segments: default_segments,
            even: false,
            clamp: true,
        });
    }

    /// Pushes Design Table variable values to linked Sketch constraints, Extrude depths, and ModifierStack parameters.
    pub fn apply_design_table_variables(&mut self, vars: &[(String, f32)]) -> usize {
        if vars.is_empty() {
            return 0;
        }
        let lookup: HashMap<String, f32> = vars
            .iter()
            .filter(|(_, v)| v.is_finite() && *v > 0.0)
            .map(|(k, v)| (k.to_lowercase(), *v))
            .collect();
        let mut updated = 0usize;

        if let Some(&depth_val) = lookup
            .get("extrudedepth")
            .or_else(|| lookup.get("depth"))
            .or_else(|| lookup.get("height"))
        {
            for link in self.sketch_solid_links.values_mut() {
                link.depth = depth_val.max(0.01);
                updated += 1;
            }
        }

        let bevel_val = lookup
            .get("bevel")
            .or_else(|| lookup.get("fillet"))
            .or_else(|| lookup.get("chamfer"))
            .copied();
        let thick_val = lookup
            .get("thickness")
            .or_else(|| lookup.get("wall"))
            .copied();
        let length_val = lookup.get("length").copied();
        let width_val = lookup.get("width").copied();
        let rad_val = lookup
            .get("radius")
            .copied()
            .or_else(|| lookup.get("diameter").map(|d| d * 0.5));

        let node_ids: Vec<NodeId> = self.scene.nodes.keys().collect();
        for id in node_ids {
            if let Some(node) = self.scene.nodes.get_mut(id) {
                match &mut node.data {
                    graph_engine::NodeData::Mesh {
                        modifier_stack,
                        cached_render_mesh,
                        ..
                    } => {
                        let mut mod_changed = false;
                        for m in modifier_stack.modifiers_mut() {
                            if let (Some(bw), Some(bev)) = (bevel_val, m.downcast_mut::<geo_kernel::modifiers::generate::BevelModifier>()) {
                                bev.width = bw.clamp(0.001, 5.0);
                                mod_changed = true;
                                updated += 1;
                            }
                            if let (Some(tw), Some(sol)) = (thick_val, m.downcast_mut::<geo_kernel::modifiers::generate::SolidifyModifier>()) {
                                sol.thickness = tw;
                                mod_changed = true;
                                updated += 1;
                            }
                        }
                        if mod_changed {
                            *cached_render_mesh = None;
                            self.scene.mark_dirty(id);
                        }
                    }
                    graph_engine::NodeData::Sketch {
                        sketch,
                        cached_render_mesh,
                    } => {
                        let mut sk_changed = false;
                        for c in &mut sketch.constraints {
                            match &mut c.kind {
                                geo_kernel::ConstraintType::Distance { distance, .. }
                                | geo_kernel::ConstraintType::HorizontalDistance { distance, .. } => {
                                    if let Some(lv) = length_val.or(width_val).or(rad_val) {
                                        *distance = lv;
                                        sk_changed = true;
                                        updated += 1;
                                    }
                                }
                                geo_kernel::ConstraintType::VerticalDistance { distance, .. } => {
                                    if let Some(wv) = width_val {
                                        *distance = wv;
                                        sk_changed = true;
                                        updated += 1;
                                    }
                                }
                                geo_kernel::ConstraintType::Angle { angle_rad, .. } => {
                                    if let Some(av) = lookup.get("angle").copied() {
                                        *angle_rad = av.to_radians();
                                        sk_changed = true;
                                        updated += 1;
                                    }
                                }
                                _ => {}
                            }
                        }
                        if sk_changed {
                            let _ = geo_kernel::solve_sketch(
                                sketch,
                                geo_kernel::SolverConfig::default(),
                            );
                            *cached_render_mesh = None;
                            self.scene.mark_dirty(id);
                        }
                    }
                    _ => {}
                }
            }
        }

        if updated > 0 {
            self.sync_sketch_solids();
            self.sync_gpu_meshes();
        }
        updated
    }
}
