use crate::types::UVProjectionType;
use geo_kernel::{EdgeKey, Mesh};
use graph_engine::{Command, NodeData, NodeId, SceneGraph};

#[derive(Debug)]

pub struct MarkSeamCommand {
    pub node_id: NodeId,
    pub edges: Vec<EdgeKey>,
    pub is_seam: bool,
    pub old_seam_states: Vec<(EdgeKey, bool)>,
}

impl Command for MarkSeamCommand {
    fn name(&self) -> &str {
        if self.is_seam {
            "Mark UV Seam(s)"
        } else {
            "Clear UV Seam(s)"
        }
    }

    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        let node = scene.nodes.get_mut(self.node_id).ok_or("Node not found")?;
        if let NodeData::Mesh { base_mesh, .. } = &mut node.data {
            if self.old_seam_states.is_empty() {
                self.old_seam_states = self
                    .edges
                    .iter()
                    .filter_map(|&ek| base_mesh.edges.get(ek).map(|e| (ek, e.is_seam)))
                    .collect();
            }
            base_mesh.mark_seams(&self.edges, self.is_seam);
            scene.mark_dirty(self.node_id);
            Ok(())
        } else {
            Err("Node is not a mesh".into())
        }
    }

    fn undo(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        let node = scene.nodes.get_mut(self.node_id).ok_or("Node not found")?;
        if let NodeData::Mesh { base_mesh, .. } = &mut node.data {
            for &(ek, was_seam) in &self.old_seam_states {
                base_mesh.set_edge_seam(ek, was_seam);
            }
            scene.mark_dirty(self.node_id);
            Ok(())
        } else {
            Err("Node is not a mesh".into())
        }
    }
}

#[derive(Debug)]
pub struct SmartUvProjectCommand {
    pub node_id: NodeId,
    pub angle_threshold_deg: f32,
    pub margin: f32,
    pub old_mesh: Option<Mesh>,
}

impl Command for SmartUvProjectCommand {
    fn name(&self) -> &str {
        "Smart UV Project"
    }

    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        let node = scene.nodes.get_mut(self.node_id).ok_or("Node not found")?;
        if let NodeData::Mesh {
            base_mesh,
            cached_render_mesh,
            ..
        } = &mut node.data
        {
            if self.old_mesh.is_none() {
                self.old_mesh = Some(base_mesh.clone());
            }
            base_mesh.smart_uv_project(self.angle_threshold_deg, self.margin);
            *cached_render_mesh = None;
            scene.mark_dirty(self.node_id);
            Ok(())
        } else {
            Err("Node is not a mesh".into())
        }
    }

    fn undo(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        if let Some(old) = &self.old_mesh {
            let node = scene.nodes.get_mut(self.node_id).ok_or("Node not found")?;
            if let NodeData::Mesh {
                base_mesh,
                cached_render_mesh,
                ..
            } = &mut node.data
            {
                *base_mesh = old.clone();
                *cached_render_mesh = None;
                scene.mark_dirty(self.node_id);
                Ok(())
            } else {
                Err("Node is not a mesh".into())
            }
        } else {
            Err("No snapshot to restore".into())
        }
    }
}

#[derive(Debug)]
pub struct UnwrapSeamsCommand {
    pub node_id: NodeId,
    pub margin: f32,
    pub old_mesh: Option<Mesh>,
}

impl Command for UnwrapSeamsCommand {
    fn name(&self) -> &str {
        "Unwrap UV (Seams)"
    }

    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        let node = scene.nodes.get_mut(self.node_id).ok_or("Node not found")?;
        if let NodeData::Mesh {
            base_mesh,
            cached_render_mesh,
            ..
        } = &mut node.data
        {
            if self.old_mesh.is_none() {
                self.old_mesh = Some(base_mesh.clone());
            }
            base_mesh.unwrap_seams(self.margin);
            *cached_render_mesh = None;
            scene.mark_dirty(self.node_id);
            Ok(())
        } else {
            Err("Node is not a mesh".into())
        }
    }

    fn undo(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        if let Some(old) = &self.old_mesh {
            let node = scene.nodes.get_mut(self.node_id).ok_or("Node not found")?;
            if let NodeData::Mesh {
                base_mesh,
                cached_render_mesh,
                ..
            } = &mut node.data
            {
                *base_mesh = old.clone();
                *cached_render_mesh = None;
                scene.mark_dirty(self.node_id);
                Ok(())
            } else {
                Err("Node is not a mesh".into())
            }
        } else {
            Err("No snapshot to restore".into())
        }
    }
}

#[derive(Debug)]
pub struct UVProjectionCommand {
    pub node_id: NodeId,
    pub projection: UVProjectionType,
    pub old_mesh: Option<Mesh>,
}

impl Command for UVProjectionCommand {
    fn name(&self) -> &str {
        "Generate UV Projection"
    }

    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        if let Some(node) = scene.nodes.get_mut(self.node_id) {
            if let NodeData::Mesh {
                base_mesh,
                cached_render_mesh,
                ..
            } = &mut node.data
            {
                if self.old_mesh.is_none() {
                    self.old_mesh = Some(base_mesh.clone());
                }
                match self.projection {
                    UVProjectionType::Planar(axis) => base_mesh.generate_planar_uv(axis),
                    UVProjectionType::Box => base_mesh.generate_box_uv(),
                    UVProjectionType::Cylindrical(axis) => base_mesh.generate_cylindrical_uv(axis),
                    UVProjectionType::Spherical => base_mesh.generate_spherical_uv(),
                }
                *cached_render_mesh = None;
                scene.mark_dirty(self.node_id);
                Ok(())
            } else {
                Err("Node is not a mesh".into())
            }
        } else {
            Err("Node not found".into())
        }
    }

    fn undo(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        if let Some(old) = &self.old_mesh {
            if let Some(node) = scene.nodes.get_mut(self.node_id) {
                if let NodeData::Mesh {
                    base_mesh,
                    cached_render_mesh,
                    ..
                } = &mut node.data
                {
                    *base_mesh = old.clone();
                    *cached_render_mesh = None;
                    scene.mark_dirty(self.node_id);
                    Ok(())
                } else {
                    Err("Node is not a mesh".into())
                }
            } else {
                Err("Node not found".into())
            }
        } else {
            Err("No snapshot to restore".into())
        }
    }
}

#[derive(Debug)]
pub struct PackUvIslandsCommand {
    pub node_id: NodeId,
    pub margin: f32,
    pub old_mesh: Option<Mesh>,
}

impl Command for PackUvIslandsCommand {
    fn name(&self) -> &str {
        "Pack UV Islands"
    }

    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        let node = scene.nodes.get_mut(self.node_id).ok_or("Node not found")?;
        if let NodeData::Mesh {
            base_mesh,
            cached_render_mesh,
            ..
        } = &mut node.data
        {
            if self.old_mesh.is_none() {
                self.old_mesh = Some(base_mesh.clone());
            }
            base_mesh.pack_existing_uvs(self.margin);
            *cached_render_mesh = None;
            scene.mark_dirty(self.node_id);
            Ok(())
        } else {
            Err("Node is not a mesh".into())
        }
    }

    fn undo(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        if let Some(old) = &self.old_mesh {
            let node = scene.nodes.get_mut(self.node_id).ok_or("Node not found")?;
            if let NodeData::Mesh {
                base_mesh,
                cached_render_mesh,
                ..
            } = &mut node.data
            {
                *base_mesh = old.clone();
                *cached_render_mesh = None;
                scene.mark_dirty(self.node_id);
                Ok(())
            } else {
                Err("Node is not a mesh".into())
            }
        } else {
            Err("No snapshot to restore".into())
        }
    }
}

#[derive(Debug)]
pub struct PackUvUdimCommand {
    pub node_id: NodeId,
    pub margin: f32,
    pub old_mesh: Option<Mesh>,
}

impl Command for PackUvUdimCommand {
    fn name(&self) -> &str {
        "Pack UV Islands (UDIM)"
    }

    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        let node = scene.nodes.get_mut(self.node_id).ok_or("Node not found")?;
        if let NodeData::Mesh {
            base_mesh,
            cached_render_mesh,
            ..
        } = &mut node.data
        {
            if self.old_mesh.is_none() {
                self.old_mesh = Some(base_mesh.clone());
            }
            let cfg = geo_kernel::uv::UdimPackConfig {
                margin: self.margin.clamp(0.0, 0.25),
                ..Default::default()
            };
            base_mesh
                .pack_existing_uvs_udim(cfg)
                .map_err(|e| format!("UDIM pack failed: {e}"))?;
            *cached_render_mesh = None;
            scene.mark_dirty(self.node_id);
            Ok(())
        } else {
            Err("Node is not a mesh".into())
        }
    }

    fn undo(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        if let Some(old) = &self.old_mesh {
            let node = scene.nodes.get_mut(self.node_id).ok_or("Node not found")?;
            if let NodeData::Mesh {
                base_mesh,
                cached_render_mesh,
                ..
            } = &mut node.data
            {
                *base_mesh = old.clone();
                *cached_render_mesh = None;
                scene.mark_dirty(self.node_id);
                Ok(())
            } else {
                Err("Node is not a mesh".into())
            }
        } else {
            Err("No snapshot to restore".into())
        }
    }
}

