use geo_kernel::{Mesh, VertexKey};
use graph_engine::{Command, NodeData, NodeId, SceneGraph};


#[derive(Debug)]
pub struct RotateUvsCommand {
    pub node_id: NodeId,
    pub clockwise: bool,
    pub old_mesh: Option<Mesh>,
}

impl Command for RotateUvsCommand {
    fn name(&self) -> &str {
        if self.clockwise {
            "Rotate UVs CW"
        } else {
            "Rotate UVs CCW"
        }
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
            base_mesh.rotate_uvs_90(self.clockwise);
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
pub struct FlipUvsCommand {
    pub node_id: NodeId,
    pub horizontal: bool,
    pub old_mesh: Option<Mesh>,
}

impl Command for FlipUvsCommand {
    fn name(&self) -> &str {
        if self.horizontal {
            "Flip UVs Horizontally"
        } else {
            "Flip UVs Vertically"
        }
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
            base_mesh.flip_uvs(self.horizontal);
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
pub struct ScaleUvsCommand {
    pub node_id: NodeId,
    pub factor: f32,
    pub old_mesh: Option<Mesh>,
}

impl Command for ScaleUvsCommand {
    fn name(&self) -> &str {
        "Scale UVs"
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
            base_mesh.scale_uvs(self.factor);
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

/// Laplacian UV relaxation command to minimize distortion.
#[derive(Debug)]
pub struct RelaxUvsCommand {
    pub node_id: NodeId,
    pub iterations: usize,
    pub factor: f32,
    pub old_mesh: Option<Mesh>,
}

impl Command for RelaxUvsCommand {
    fn name(&self) -> &str {
        "Relax UVs"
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
            base_mesh.relax_uvs(self.iterations, self.factor);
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

/// Command to pin or unpin UV vertices in the 2D canvas to lock them during unwrapping or relaxation.
#[derive(Debug)]
pub struct PinUvsCommand {
    pub node_id: NodeId,
    pub vertices: Vec<VertexKey>,
    pub pin: bool,
    pub old_pinned_states: Vec<(VertexKey, bool)>,
}

impl Command for PinUvsCommand {
    fn name(&self) -> &str {
        if self.pin {
            "Pin UV Vertices"
        } else {
            "Unpin UV Vertices"
        }
    }

    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        let node = scene.nodes.get_mut(self.node_id).ok_or("Node not found")?;
        if let NodeData::Mesh { base_mesh, .. } = &mut node.data {
            if self.old_pinned_states.is_empty() {
                self.old_pinned_states = self
                    .vertices
                    .iter()
                    .filter_map(|&vk| base_mesh.vertices.get(vk).map(|v| (vk, v.uv_pinned)))
                    .collect();
            }
            for &vk in &self.vertices {
                if let Some(v) = base_mesh.vertices.get_mut(vk) {
                    v.uv_pinned = self.pin;
                }
            }
            scene.mark_dirty(self.node_id);
            Ok(())
        } else {
            Err("Node is not a mesh".into())
        }
    }

    fn undo(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        let node = scene.nodes.get_mut(self.node_id).ok_or("Node not found")?;
        if let NodeData::Mesh { base_mesh, .. } = &mut node.data {
            for &(vk, was_pinned) in &self.old_pinned_states {
                if let Some(v) = base_mesh.vertices.get_mut(vk) {
                    v.uv_pinned = was_pinned;
                }
            }
            scene.mark_dirty(self.node_id);
            Ok(())
        } else {
            Err("Node is not a mesh".into())
        }
    }
}

/// Command to move UV vertex coordinates interactively with full undo/redo.
#[derive(Debug)]
pub struct MoveUvVertexCommand {
    pub node_id: NodeId,
    pub vertex: VertexKey,
    pub new_uv: core_math::Vec2,
    pub old_uv: core_math::Vec2,
}

impl Command for MoveUvVertexCommand {
    fn name(&self) -> &str {
        "Move UV Vertex"
    }

    fn execute(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        let node = scene.nodes.get_mut(self.node_id).ok_or("Node not found")?;
        if let NodeData::Mesh {
            base_mesh,
            cached_render_mesh,
            ..
        } = &mut node.data
        {
            if let Some(v) = base_mesh.vertices.get_mut(self.vertex) {
                v.uv = self.new_uv;
            }
            *cached_render_mesh = None;
            scene.mark_dirty(self.node_id);
            Ok(())
        } else {
            Err("Node is not a mesh".into())
        }
    }

    fn undo(&mut self, scene: &mut SceneGraph) -> Result<(), String> {
        let node = scene.nodes.get_mut(self.node_id).ok_or("Node not found")?;
        if let NodeData::Mesh {
            base_mesh,
            cached_render_mesh,
            ..
        } = &mut node.data
        {
            if let Some(v) = base_mesh.vertices.get_mut(self.vertex) {
                v.uv = self.old_uv;
            }
            *cached_render_mesh = None;
            scene.mark_dirty(self.node_id);
            Ok(())
        } else {
            Err("Node is not a mesh".into())
        }
    }
}
