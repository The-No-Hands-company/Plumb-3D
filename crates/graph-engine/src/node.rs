use core_math::{Mat4, Transform, Vec3};
use geo_kernel::geometry_payload::{GeometryHandle, GeometryPayload, SoaMesh};
use geo_kernel::{Mesh, ModifierStack, ProfileShape, RenderMesh, ShadingMode, Sketch, Spline};
use slotmap::new_key_type;

use crate::material::{LightType, Material};

new_key_type! {
    pub struct NodeId;
}

/// Type of entity represented in the scene DAG
#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
pub enum NodeData {
    Transform,
    Mesh {
        base_mesh: Mesh,
        modifier_stack: ModifierStack,
        shading_mode: ShadingMode,
        cached_render_mesh: Option<RenderMesh>,
        materials: Vec<Material>,
    },
    Camera {
        fov_y_radians: f32,
        z_near: f32,
        z_far: f32,
        aspect_ratio: f32,
        orthographic: bool,
        ortho_size: f32,
    },
    Light {
        light_type: LightType,
        color: Vec3,
        intensity: f32,
        range: f32,
        spot_inner_angle_radians: f32,
        spot_outer_angle_radians: f32,
    },
    Joint {
        length: f32,
        radius: f32,
    },
    Curve {
        spline: Spline,
        bevel_radius: f32,
        bevel_resolution: usize,
        cached_render_mesh: Option<RenderMesh>,
        profile_shape: ProfileShape,
    },
    Sketch {
        sketch: Sketch,
        cached_render_mesh: Option<RenderMesh>,
    },
}

/// A node in the Maya-style Directed Acyclic Graph (DAG) scene hierarchy
#[derive(Debug)]
pub struct SceneNode {
    pub name: String,
    pub local_transform: Transform,
    pub world_matrix: Mat4,
    pub parent: Option<NodeId>,
    pub children: Vec<NodeId>,
    pub data: NodeData,
    /// Optional Copy-on-Write shared geometry handle for zero-copy instancing & hybrid payloads.
    pub shared_geometry: Option<GeometryHandle>,
    /// Maya-style dirty bit for caching world transforms and geometry evaluation
    pub is_dirty: bool,
    pub visible: bool,
    /// Per-object wireframe display override (`None` = use global viewport setting).
    pub wireframe_override: Option<bool>,
}

impl SceneNode {
    pub fn new_transform(name: impl Into<String>, transform: Transform) -> Self {
        Self {
            name: name.into(),
            local_transform: transform,
            world_matrix: transform.to_matrix(),
            parent: None,
            children: Vec::new(),
            data: NodeData::Transform,
            shared_geometry: None,
            is_dirty: true,
            visible: true,
            wireframe_override: None,
        }
    }

    pub fn new_mesh(name: impl Into<String>, transform: Transform, base_mesh: Mesh) -> Self {
        Self {
            name: name.into(),
            local_transform: transform,
            world_matrix: transform.to_matrix(),
            parent: None,
            children: Vec::new(),
            data: NodeData::Mesh {
                base_mesh,
                modifier_stack: ModifierStack::new(),
                shading_mode: ShadingMode::Flat,
                cached_render_mesh: None,
                materials: vec![Material::default()],
            },
            shared_geometry: None,
            is_dirty: true,
            visible: true,
            wireframe_override: None,
        }
    }

    pub fn new_camera(
        name: impl Into<String>,
        transform: Transform,
        fov_y: f32,
        aspect: f32,
    ) -> Self {
        Self {
            name: name.into(),
            local_transform: transform,
            world_matrix: transform.to_matrix(),
            parent: None,
            children: Vec::new(),
            data: NodeData::Camera {
                fov_y_radians: fov_y,
                z_near: 0.1,
                z_far: 1000.0,
                aspect_ratio: aspect,
                orthographic: false,
                ortho_size: 10.0,
            },
            shared_geometry: None,
            is_dirty: true,
            visible: true,
            wireframe_override: None,
        }
    }

    pub fn new_directional_light(
        name: impl Into<String>,
        transform: Transform,
        color: Vec3,
        intensity: f32,
    ) -> Self {
        Self {
            name: name.into(),
            local_transform: transform,
            world_matrix: transform.to_matrix(),
            parent: None,
            children: Vec::new(),
            data: NodeData::Light {
                light_type: LightType::Directional,
                color,
                intensity,
                range: 100.0,
                spot_inner_angle_radians: 0.0,
                spot_outer_angle_radians: 0.0,
            },
            shared_geometry: None,
            is_dirty: true,
            visible: true,
            wireframe_override: None,
        }
    }

    pub fn new_point_light(
        name: impl Into<String>,
        transform: Transform,
        color: Vec3,
        intensity: f32,
        range: f32,
    ) -> Self {
        Self {
            name: name.into(),
            local_transform: transform,
            world_matrix: transform.to_matrix(),
            parent: None,
            children: Vec::new(),
            data: NodeData::Light {
                light_type: LightType::Point,
                color,
                intensity,
                range,
                spot_inner_angle_radians: 0.0,
                spot_outer_angle_radians: 0.0,
            },
            shared_geometry: None,
            is_dirty: true,
            visible: true,
            wireframe_override: None,
        }
    }

    pub fn new_spot_light(
        name: impl Into<String>,
        transform: Transform,
        color: Vec3,
        intensity: f32,
        range: f32,
        inner_angle: f32,
        outer_angle: f32,
    ) -> Self {
        Self {
            name: name.into(),
            local_transform: transform,
            world_matrix: transform.to_matrix(),
            parent: None,
            children: Vec::new(),
            data: NodeData::Light {
                light_type: LightType::Spot,
                color,
                intensity,
                range,
                spot_inner_angle_radians: inner_angle,
                spot_outer_angle_radians: outer_angle,
            },
            shared_geometry: None,
            is_dirty: true,
            visible: true,
            wireframe_override: None,
        }
    }

    pub fn new_joint(
        name: impl Into<String>,
        transform: Transform,
        length: f32,
        radius: f32,
    ) -> Self {
        Self {
            name: name.into(),
            local_transform: transform,
            world_matrix: transform.to_matrix(),
            parent: None,
            children: Vec::new(),
            data: NodeData::Joint {
                length: length.max(0.01),
                radius: radius.max(0.005),
            },
            shared_geometry: None,
            is_dirty: true,
            visible: true,
            wireframe_override: None,
        }
    }

    pub fn new_curve(name: impl Into<String>, transform: Transform, spline: Spline) -> Self {
        Self {
            name: name.into(),
            local_transform: transform,
            world_matrix: transform.to_matrix(),
            parent: None,
            children: Vec::new(),
            data: NodeData::Curve {
                spline,
                bevel_radius: 0.05,
                bevel_resolution: 8,
                cached_render_mesh: None,
                profile_shape: ProfileShape::Circle,
            },
            shared_geometry: None,
            is_dirty: true,
            visible: true,
            wireframe_override: None,
        }
    }

    pub fn new_sketch(name: impl Into<String>, transform: Transform, sketch: Sketch) -> Self {
        Self {
            name: name.into(),
            local_transform: transform,
            world_matrix: transform.to_matrix(),
            parent: None,
            children: Vec::new(),
            data: NodeData::Sketch {
                sketch,
                cached_render_mesh: None,
            },
            shared_geometry: None,
            is_dirty: true,
            visible: true,
            wireframe_override: None,
        }
    }

    /// Duplicate this node with a new name and a translational offset.
    pub fn duplicate(&self, name: impl Into<String>, offset: Vec3) -> Self {
        let mut new_transform = self.local_transform;
        new_transform.translation += offset;
        let data = match &self.data {
            NodeData::Transform => NodeData::Transform,
            NodeData::Mesh {
                base_mesh,
                shading_mode,
                materials,
                ..
            } => NodeData::Mesh {
                base_mesh: base_mesh.clone(),
                modifier_stack: ModifierStack::new(),
                shading_mode: *shading_mode,
                cached_render_mesh: None,
                materials: materials.clone(),
            },
            NodeData::Camera {
                fov_y_radians,
                z_near,
                z_far,
                aspect_ratio,
                orthographic,
                ortho_size,
            } => NodeData::Camera {
                fov_y_radians: *fov_y_radians,
                z_near: *z_near,
                z_far: *z_far,
                aspect_ratio: *aspect_ratio,
                orthographic: *orthographic,
                ortho_size: *ortho_size,
            },
            NodeData::Light {
                light_type,
                color,
                intensity,
                range,
                spot_inner_angle_radians,
                spot_outer_angle_radians,
            } => NodeData::Light {
                light_type: *light_type,
                color: *color,
                intensity: *intensity,
                range: *range,
                spot_inner_angle_radians: *spot_inner_angle_radians,
                spot_outer_angle_radians: *spot_outer_angle_radians,
            },
            NodeData::Joint { length, radius } => NodeData::Joint {
                length: *length,
                radius: *radius,
            },
            NodeData::Curve {
                spline,
                bevel_radius,
                bevel_resolution,
                profile_shape,
                ..
            } => NodeData::Curve {
                spline: spline.clone(),
                bevel_radius: *bevel_radius,
                bevel_resolution: *bevel_resolution,
                cached_render_mesh: None,
                profile_shape: *profile_shape,
            },
            NodeData::Sketch { sketch, .. } => NodeData::Sketch {
                sketch: sketch.clone(),
                cached_render_mesh: None,
            },
        };

        Self {
            name: name.into(),
            local_transform: new_transform,
            world_matrix: new_transform.to_matrix(),
            parent: self.parent,
            children: Vec::new(),
            data,
            shared_geometry: self.shared_geometry.clone(),
            is_dirty: true,
            visible: self.visible,
            wireframe_override: self.wireframe_override,
        }
    }

    /// Creates a lightweight zero-copy instance node backed by a shared `GeometryHandle`.
    #[must_use]
    pub fn new_shared_instance(
        name: impl Into<String>,
        transform: Transform,
        handle: GeometryHandle,
    ) -> Self {
        Self {
            name: name.into(),
            local_transform: transform,
            world_matrix: transform.to_matrix(),
            parent: None,
            children: Vec::new(),
            data: NodeData::Transform,
            shared_geometry: Some(handle),
            is_dirty: true,
            visible: true,
            wireframe_override: None,
        }
    }

    /// Ensures this node has a `GeometryHandle` (converting `base_mesh` to `SoaMesh` lazily if
    /// needed) and returns a new zero-copy instance sharing the exact same `Arc<GeometryPayload>`.
    pub fn instantiate_shared(&mut self, name: impl Into<String>, offset: Vec3) -> Self {
        if self.shared_geometry.is_none() {
            if let NodeData::Mesh { base_mesh, .. } = &self.data {
                let soa = SoaMesh::from_half_edge(base_mesh);
                self.shared_geometry = Some(GeometryHandle::new(GeometryPayload::from_soa(soa)));
            }
        }
        let mut t = self.local_transform;
        t.translation += offset;
        Self {
            name: name.into(),
            local_transform: t,
            world_matrix: t.to_matrix(),
            parent: self.parent,
            children: Vec::new(),
            data: NodeData::Transform,
            shared_geometry: self.shared_geometry.clone(),
            is_dirty: true,
            visible: self.visible,
            wireframe_override: self.wireframe_override,
        }
    }
}
