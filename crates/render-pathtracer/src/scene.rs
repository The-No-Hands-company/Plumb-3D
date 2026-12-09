use crate::bvh::{BvhNode, RayHit, Triangle};
use crate::material::{Material, TextureSource};
use core_math::{Mat4, Ray, Vec2, Vec3};
use geo_kernel::{Mesh, RenderMesh};
use graph_engine::{LightType, NodeData, SceneGraph};

/// Directional light source for physically based solar illumination in the path tracer
#[derive(Debug, Clone, Copy)]
pub struct DirectionalLightSource {
    pub to_light: Vec3,
    pub color: Vec3,
    pub intensity: f32,
}

/// Point light source for local omnidirectional illumination in the path tracer
#[derive(Debug, Clone, Copy)]
pub struct PointLightSource {
    pub position: Vec3,
    pub color: Vec3,
    pub intensity: f32,
    pub range: f32,
}

/// Spot light source with inner/outer cone falloff in the path tracer.
#[derive(Debug, Clone, Copy)]
pub struct SpotLightSource {
    pub position: Vec3,
    pub direction: Vec3,
    pub color: Vec3,
    pub intensity: f32,
    pub range: f32,
    pub cos_inner: f32,
    pub cos_outer: f32,
}

/// Physical rectangular Area Light source for soft studio illumination & penumbras.
#[derive(Debug, Clone, Copy)]
pub struct AreaLightSource {
    pub corner: Vec3,
    pub edge_u: Vec3,
    pub edge_v: Vec3,
    pub normal: Vec3,
    pub area: f32,
    pub color: Vec3,
    pub intensity: f32,
}

/// Homogeneous atmospheric participating medium (god-rays, aerial perspective).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VolumetricFog {
    pub density: f32,
    pub anisotropy: f32,
    pub scatter_color: Vec3,
    pub max_distance: f32,
}

impl Default for VolumetricFog {
    fn default() -> Self {
        Self {
            density: 0.0,
            anisotropy: 0.35,
            scatter_color: Vec3::new(0.85, 0.90, 1.0),
            max_distance: 60.0,
        }
    }
}

/// Production Ray Tracing Scene holding the BVH geometry, materials, and light sources
pub struct PathTracerScene {
    pub bvh: BvhNode,
    pub materials: Vec<Material>,
    pub emissive_triangles: Vec<Triangle>,
    pub directional_lights: Vec<DirectionalLightSource>,
    pub point_lights: Vec<PointLightSource>,
    pub spot_lights: Vec<SpotLightSource>,
    pub area_lights: Vec<AreaLightSource>,
    pub volumetric_fog: Option<VolumetricFog>,
    pub sun_direction: Option<Vec3>,
    pub sun_color: Vec3,
    pub sun_intensity: f32,
    pub background_zenith: Option<Vec3>,
    pub background_horizon: Option<Vec3>,
    pub background_ground: Option<Vec3>,
    pub environment_map: Option<TextureSource>,
    pub environment_intensity: f32,
    pub env_table: Option<crate::env_map::EnvImportanceTable>,
    pub bevel_radius: f32,
    pub enable_starfield: bool,
}

impl PathTracerScene {
    pub fn new(triangles: Vec<Triangle>, materials: Vec<Material>) -> Self {
        let emissive_triangles: Vec<Triangle> = triangles
            .iter()
            .copied()
            .filter(|t| {
                materials
                    .get(t.material_id)
                    .is_some_and(|m| m.is_emissive())
            })
            .collect();

        let bvh = BvhNode::build(triangles, 4);

        Self {
            bvh,
            materials,
            emissive_triangles,
            directional_lights: Vec::new(),
            point_lights: Vec::new(),
            spot_lights: Vec::new(),
            area_lights: Vec::new(),
            volumetric_fog: None,
            sun_direction: None,
            sun_color: Vec3::new(1.0, 0.95, 0.8),
            sun_intensity: 1.0,
            background_zenith: None,
            background_horizon: None,
            background_ground: None,
            environment_map: None,
            environment_intensity: 1.0,
            env_table: None,
            bevel_radius: 0.0,
            enable_starfield: false,
        }
    }

    /// Rebuilds the 2D importance sampling table for the active environment map / sky dome.
    pub fn rebuild_env_importance(&mut self) {
        self.env_table = Some(crate::env_map::EnvImportanceTable::build_from_fn(64, 32, |d| {
            self.sky_radiance(d)
        }));
    }

    /// Registers a physical rectangular area light (softbox) into the scene.
    pub fn add_area_light(
        &mut self,
        corner: Vec3,
        edge_u: Vec3,
        edge_v: Vec3,
        color: Vec3,
        intensity: f32,
    ) {
        let cross = edge_u.cross(edge_v);
        let area = cross.length();
        if area <= 1e-6 {
            return;
        }
        self.area_lights.push(AreaLightSource {
            corner,
            edge_u,
            edge_v,
            normal: cross / area,
            area,
            color,
            intensity,
        });
    }

    /// Sets the micro-chamfer bevel radius for rounded edge normal perturbation.
    pub fn with_bevel_radius(mut self, radius: f32) -> Self {
        self.bevel_radius = radius.max(0.0);
        self
    }

    /// Sets an equirectangular environment texture map (e.g. 360 photographic Milky Way panorama)
    pub fn with_environment_map(mut self, tex: TextureSource) -> Self {
        self.environment_map = Some(tex);
        self.rebuild_env_importance();
        self
    }

    /// Loads an equirectangular photographic skybox file from disk
    pub fn with_environment_map_path(mut self, path: &str) -> Self {
        if let Ok(img) = image::open(path) {
            let rgba = img.to_rgba8();
            self.environment_map = Some(TextureSource::Image {
                width: rgba.width(),
                height: rgba.height(),
                data: std::sync::Arc::new(rgba.into_raw()),
            });
            self.rebuild_env_importance();
        }
        self
    }

    /// Sets custom background environment gradient (zenith, horizon, ground)
    pub fn with_background(mut self, zenith: Vec3, horizon: Vec3, ground: Vec3) -> Self {
        self.background_zenith = Some(zenith);
        self.background_horizon = Some(horizon);
        self.background_ground = Some(ground);
        self
    }

    /// Configures the scene for deep celestial nocturnal space with zero daytime glare.
    pub fn with_night_sky(mut self) -> Self {
        self.background_zenith = Some(Vec3::new(0.001, 0.002, 0.004));
        self.background_horizon = Some(Vec3::new(0.002, 0.003, 0.006));
        self.background_ground = Some(Vec3::splat(0.0005));
        self.enable_starfield = true;
        self
    }

    /// Sets the physical sun direction, color, and intensity for atmospheric sky evaluation.
    pub fn with_sun(mut self, direction: Vec3, color: Vec3, intensity: f32) -> Self {
        self.sun_direction = Some(direction.normalize_or_zero());
        self.sun_color = color;
        self.sun_intensity = intensity.max(0.0);
        self
    }

    /// Intersects a ray against the scene BVH
    pub fn intersect(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<RayHit> {
        self.bvh.intersect(ray, t_min, t_max)
    }

    /// Builds a path tracer scene directly from the DCC SceneGraph (no synthetic floor or skybox).
    pub fn from_scene_graph(scene: &SceneGraph) -> Self {
        Self::from_scene_graph_with_floor(scene, false)
    }

    /// Builds a path tracer scene from the DCC SceneGraph, optionally adding a studio ground plane.
    pub fn from_scene_graph_with_floor(scene: &SceneGraph, include_studio_floor: bool) -> Self {
        let mut triangles = Vec::new();
        let mut materials = Vec::new();
        let mut directional_lights = Vec::new();
        let mut point_lights = Vec::new();
        let mut spot_lights = Vec::new();
        let mut sun_direction = None;
        let mut sun_color = Vec3::new(1.0, 0.95, 0.85);
        let mut sun_intensity = 1.0_f32;

        // Default studio materials
        let mat_white = materials.len();
        materials.push(Material::lambertian(Vec3::splat(0.75)));
        let _mat_gold = materials.len();
        materials.push(Material::metal(Vec3::new(1.0, 0.78, 0.34), 0.2));

        // Iterate all visible mesh, shared_geometry, curve, and light nodes in the scene graph
        for node in scene.nodes.values() {
            if !node.visible {
                continue;
            }
            let world_mat = node.world_matrix;
            let normal_mat = world_mat.inverse().transpose();

            if let Some(shared) = &node.shared_geometry {
                use geo_kernel::geometry_payload::{GeometryPayload, SoaMesh};
                use geo_kernel::mandelbulb::{generate_mandelbulb_mesh, MandelbulbParams};
                use geo_kernel::sdf::{SdfNode, SdfPrimitive};
                match shared.payload() {
                    GeometryPayload::Soa(soa) => {
                        append_soa_triangles_to_scene(
                            soa,
                            world_mat,
                            normal_mat,
                            mat_white,
                            &mut triangles,
                        );
                        continue;
                    }
                    GeometryPayload::HalfEdge(he) => {
                        let soa = SoaMesh::from_half_edge(he);
                        append_soa_triangles_to_scene(
                            &soa,
                            world_mat,
                            normal_mat,
                            mat_white,
                            &mut triangles,
                        );
                        continue;
                    }
                    GeometryPayload::Sdf(sdf) => {
                        if let SdfNode::Primitive(SdfPrimitive::Mandelbulb {
                            power,
                            iterations,
                            bailout,
                            radius,
                            color,
                        }) = sdf.as_ref()
                        {
                            let mat_id = materials.len();
                            materials.push(Material::principled(
                                Vec3::from_array(*color),
                                0.15,
                                0.35,
                                1.45,
                                0.0,
                                Vec3::ZERO,
                            ));
                            let baked = generate_mandelbulb_mesh(&MandelbulbParams {
                                power: *power,
                                iterations: *iterations,
                                bailout: *bailout,
                                scale: *radius,
                                resolution: 48,
                            });
                            let soa = SoaMesh::from_half_edge(&baked);
                            append_soa_triangles_to_scene(
                                &soa,
                                world_mat,
                                normal_mat,
                                mat_id,
                                &mut triangles,
                            );
                            continue;
                        }
                    }
                    GeometryPayload::Meshlet(_) | GeometryPayload::Vdb(_) => {}
                }
            }

            match &node.data {
                NodeData::Mesh {
                    base_mesh,
                    cached_render_mesh,
                    materials: node_mats,
                    ..
                } => {
                    let mut mat_offset_map = Vec::new();
                    if node_mats.is_empty() {
                        mat_offset_map.push(mat_white);
                    } else {
                        for m in node_mats {
                            let idx = materials.len();
                            let base_col =
                                Vec3::new(m.base_color[0], m.base_color[1], m.base_color[2]);
                            let tex_src = if let Some(ref path) = m.albedo_texture_path {
                                if let Ok(img) = image::open(path) {
                                    let rgba = img.to_rgba8();
                                    TextureSource::Image {
                                        width: rgba.width(),
                                        height: rgba.height(),
                                        data: std::sync::Arc::new(rgba.into_raw()),
                                    }
                                } else {
                                    TextureSource::Constant(base_col)
                                }
                            } else {
                                match m.texture_pattern {
                                    1 => TextureSource::Checkerboard {
                                        color_a: base_col,
                                        color_b: base_col * 0.35,
                                        scale: 16.0,
                                    },
                                    2 => TextureSource::Grid {
                                        line_color: Vec3::splat(1.0),
                                        cell_color: base_col,
                                        scale: 10.0,
                                    },
                                    3 => TextureSource::Triplanar {
                                        line_color: Vec3::new(0.9, 0.95, 1.0),
                                        cell_color: base_col,
                                        scale: 2.0,
                                    },
                                    4 => TextureSource::Rings {
                                        color_a: base_col,
                                        color_b: base_col * 0.25,
                                        scale: 16.0,
                                    },
                                    5 => TextureSource::Marble {
                                        color_a: base_col,
                                        color_b: Vec3::splat(0.95),
                                        scale: 8.0,
                                    },
                                    _ => TextureSource::Constant(base_col),
                                }
                            };

                            let transmission = if m.transmission > 0.01 {
                                m.transmission.clamp(0.0, 1.0)
                            } else if m.base_color[3] < 0.99 {
                                1.0 - m.base_color[3]
                            } else {
                                0.0
                            };
                            let emission = if m.emissive > 0.01 {
                                base_col * (m.emissive * 10.0)
                            } else {
                                Vec3::ZERO
                            };

                            let norm_src = if let Some(ref path) = m.normal_texture_path {
                                if let Ok(img) = image::open(path) {
                                    let rgba = img.to_rgba8();
                                    Some(TextureSource::Image {
                                        width: rgba.width(),
                                        height: rgba.height(),
                                        data: std::sync::Arc::new(rgba.into_raw()),
                                    })
                                } else {
                                    None
                                }
                            } else {
                                None
                            };

                            let pt_mat = if m.subsurface > 0.01 {
                                Material::subsurface(
                                    tex_src,
                                    Vec3::from_array(m.subsurface_color),
                                    Vec3::new(0.036, 0.014, 0.008),
                                    m.roughness,
                                    m.subsurface.clamp(0.0, 1.0),
                                )
                            } else {
                                Material::principled_full(
                                    tex_src,
                                    norm_src,
                                    m.metallic,
                                    m.roughness,
                                    m.ior.clamp(1.0, 2.5),
                                    transmission,
                                    emission,
                                    m.clearcoat,
                                    0.0,
                                )
                            };
                            materials.push(pt_mat);
                            mat_offset_map.push(idx);
                        }
                    }

                    if let Some(render_mesh) = cached_render_mesh {
                        append_render_mesh_triangles(
                            render_mesh,
                            world_mat,
                            normal_mat,
                            &mat_offset_map,
                            &mut triangles,
                        );
                    } else {
                        append_mesh_triangles(
                            base_mesh,
                            world_mat,
                            normal_mat,
                            &mat_offset_map,
                            &mut triangles,
                        );
                    }
                }
                NodeData::Curve {
                    cached_render_mesh: Some(render_mesh),
                    ..
                } => {
                    let mat_offset_map = vec![_mat_gold];
                    append_render_mesh_triangles(
                        render_mesh,
                        world_mat,
                        normal_mat,
                        &mat_offset_map,
                        &mut triangles,
                    );
                }
                NodeData::Light {
                    light_type,
                    color,
                    intensity,
                    range,
                    spot_inner_angle_radians,
                    spot_outer_angle_radians,
                } => {
                    let light_pos = world_mat.transform_point3(Vec3::ZERO);
                    if *light_type == LightType::Directional {
                        let fwd = -world_mat.transform_vector3(Vec3::Z).normalize_or_zero();
                        let to_light = if fwd.length_squared() > 1e-4 {
                            -fwd
                        } else {
                            Vec3::new(0.5, 0.8, 0.3).normalize()
                        };
                        directional_lights.push(DirectionalLightSource {
                            to_light,
                            color: *color,
                            intensity: *intensity,
                        });
                        if sun_direction.is_none() {
                            sun_direction = Some(to_light);
                            sun_color = *color;
                            sun_intensity = *intensity;
                        }
                    } else if *light_type == LightType::Point {
                        point_lights.push(PointLightSource {
                            position: light_pos,
                            color: *color,
                            intensity: *intensity,
                            range: range.max(0.1),
                        });
                    } else {
                        let dir = (-world_mat.transform_vector3(Vec3::Z)).normalize_or_zero();
                        let cos_i = spot_inner_angle_radians.cos();
                        let cos_o = spot_outer_angle_radians.cos().min(cos_i - 0.01);
                        spot_lights.push(SpotLightSource {
                            position: light_pos,
                            direction: if dir.length_squared() > 1e-4 { dir } else { -Vec3::Y },
                            color: *color,
                            intensity: *intensity,
                            range: range.max(0.1),
                            cos_inner: cos_i,
                            cos_outer: cos_o,
                        });
                    }
                }
                _ => {}
            }
        }

        // Only add soft ceiling area light if NO emissive meshes AND NO directional lights exist
        let has_emissive = triangles.iter().any(|t| {
            materials
                .get(t.material_id)
                .is_some_and(|m| m.is_emissive())
        });
        let has_illumination = has_emissive || !directional_lights.is_empty();
        if !has_illumination {
            let light_y = 6.0_f32;
            let light_size = 2.0_f32;
            let mat_light = materials.len();
            materials.push(Material::Emissive {
                radiance: Vec3::splat(12.0),
            });

            let p0 = Vec3::new(-light_size, light_y, -light_size);
            let p1 = Vec3::new(light_size, light_y, -light_size);
            let p2 = Vec3::new(light_size, light_y, light_size);
            let p3 = Vec3::new(-light_size, light_y, light_size);
            let n_down = -Vec3::Y;

            triangles.push(Triangle::new(
                p0,
                p1,
                p2,
                n_down,
                n_down,
                n_down,
                Vec2::ZERO,
                Vec2::X,
                Vec2::ONE,
                mat_light,
            ));
            triangles.push(Triangle::new(
                p0,
                p2,
                p3,
                n_down,
                n_down,
                n_down,
                Vec2::ZERO,
                Vec2::ONE,
                Vec2::Y,
                mat_light,
            ));
        }

        // Automatic celestial night-sky detection for lunar or nocturnal scenes
        let is_night_scene = scene.nodes.values().any(|n| {
            let name = n.name.to_lowercase();
            name.contains("moon")
                || name.contains("lunar")
                || name.contains("space")
                || name.contains("night")
        });

        // 3-Point Studio Lighting Rig & Shadow Catcher Floor
        if !is_night_scene {
            if !has_illumination {
                directional_lights.push(DirectionalLightSource {
                    to_light: Vec3::new(0.55, 0.75, 0.45).normalize(),
                    color: Vec3::new(1.0, 0.96, 0.90),
                    intensity: 2.8,
                });
                directional_lights.push(DirectionalLightSource {
                    to_light: Vec3::new(-0.65, 0.35, 0.55).normalize(),
                    color: Vec3::new(0.78, 0.86, 1.0),
                    intensity: 1.1,
                });
                directional_lights.push(DirectionalLightSource {
                    to_light: Vec3::new(0.0, 0.65, -0.85).normalize(),
                    color: Vec3::new(1.0, 1.0, 1.0),
                    intensity: 2.2,
                });
                if sun_direction.is_none() {
                    sun_direction = Some(directional_lights[0].to_light);
                    sun_color = directional_lights[0].color;
                    sun_intensity = directional_lights[0].intensity;
                }
            }

            // Studio Ground Shadow-Catcher Floor Pedestal
            let min_y = triangles
                .iter()
                .flat_map(|t| [t.v0.y, t.v1.y, t.v2.y])
                .fold(f32::INFINITY, f32::min);
            let max_r = triangles
                .iter()
                .flat_map(|t| {
                    [
                        t.v0.x.hypot(t.v0.z),
                        t.v1.x.hypot(t.v1.z),
                        t.v2.x.hypot(t.v2.z),
                    ]
                })
                .fold(0.0_f32, f32::max);
            let has_ground = triangles
                .iter()
                .any(|t| t.n0.y > 0.95 && (t.v0.y - min_y).abs() < 0.05 && t.v0.x.abs() > 5.0);

            if include_studio_floor && min_y.is_finite() && !triangles.is_empty() && !has_ground {
                let floor_y = min_y - 0.005;
                let floor_size = (max_r * 3.5).clamp(15.0, 100.0);
                let mat_floor = materials.len();
                materials.push(Material::principled(
                    TextureSource::Constant(Vec3::new(0.18, 0.20, 0.23)),
                    0.05,
                    0.72,
                    1.5,
                    0.0,
                    Vec3::ZERO,
                ));

                let p0 = Vec3::new(-floor_size, floor_y, -floor_size);
                let p1 = Vec3::new(floor_size, floor_y, -floor_size);
                let p2 = Vec3::new(floor_size, floor_y, floor_size);
                let p3 = Vec3::new(-floor_size, floor_y, floor_size);
                let n_up = Vec3::Y;

                triangles.push(Triangle::new(
                    p0,
                    p1,
                    p2,
                    n_up,
                    n_up,
                    n_up,
                    Vec2::ZERO,
                    Vec2::X,
                    Vec2::ONE,
                    mat_floor,
                ));
                triangles.push(Triangle::new(
                    p0,
                    p2,
                    p3,
                    n_up,
                    n_up,
                    n_up,
                    Vec2::ZERO,
                    Vec2::ONE,
                    Vec2::Y,
                    mat_floor,
                ));
            }
        }

        let mut pt_scene = Self::new(triangles, materials);
        pt_scene.directional_lights = directional_lights;
        pt_scene.point_lights = point_lights;
        pt_scene.spot_lights = spot_lights;
        if let Some(sun_dir) = sun_direction {
            pt_scene = pt_scene.with_sun(sun_dir, sun_color, sun_intensity);
        }

        if is_night_scene {
            pt_scene = pt_scene.with_night_sky();
        }

        pt_scene
    }

    /// Computes atmospheric studio sky radiance with physical sun disk & Mie forward scattering
    pub fn sky_radiance(&self, ray_dir: Vec3) -> Vec3 {
        if let Some(env_map) = &self.environment_map {
            let theta = ray_dir.z.atan2(ray_dir.x);
            let phi = ray_dir.y.asin();
            let u = (theta / std::f32::consts::TAU + 0.5).rem_euclid(1.0);
            let v = (0.5 - phi / std::f32::consts::PI).clamp(0.0, 1.0);
            let sample = env_map.evaluate(core_math::Vec2::new(u, v), Vec3::ZERO, Vec3::Y);
            return sample * self.environment_intensity;
        }

        let y = ray_dir.y.clamp(-1.0, 1.0);
        let t = 0.5 * (y + 1.0);
        let zenith = self
            .background_zenith
            .unwrap_or(Vec3::new(0.22, 0.24, 0.28));
        let horizon = self
            .background_horizon
            .unwrap_or(Vec3::new(0.34, 0.36, 0.40));
        let ground = self
            .background_ground
            .unwrap_or(Vec3::new(0.12, 0.13, 0.15));

        let mut ambient = if y >= 0.0 {
            horizon * (1.0 - t) + zenith * t
        } else {
            ground * (-y) + horizon * (1.0 + y)
        };

        if self.enable_starfield {
            // Stable celestial starfield: discretize spherical coordinates to avoid spatial aliasing
            let theta = ray_dir.z.atan2(ray_dir.x);
            let phi = ray_dir.y.asin();
            let u_star = (theta / std::f32::consts::TAU + 0.5) * 360.0;
            let v_star = (phi / std::f32::consts::PI + 0.5) * 180.0;
            let cell_x = u_star.floor();
            let cell_y = v_star.floor();
            let frac_x = u_star - cell_x - 0.5;
            let frac_y = v_star - cell_y - 0.5;

            // Stable pseudo-random star position and magnitude per grid cell
            let h = ((cell_x * 127.1 + cell_y * 311.7).sin() * 43758.545)
                .fract()
                .abs();
            if h > 0.94 {
                let offset_x = ((cell_x * 269.5 + cell_y * 183.3).sin() * 43758.545).fract() * 0.35;
                let offset_y = ((cell_x * 419.2 + cell_y * 371.9).sin() * 43758.545).fract() * 0.35;
                let dx = frac_x - offset_x;
                let dy = frac_y - offset_y;
                let dist_sq = dx * dx + dy * dy;
                let radius_sq = 0.08;
                if dist_sq < radius_sq {
                    let falloff = (1.0 - dist_sq / radius_sq).powi(3);
                    let mag = ((h - 0.94) / 0.06).powf(1.8) * 2.2;
                    let star_color = if h > 0.985 {
                        Vec3::new(0.85, 0.92, 1.25)
                    } else if h > 0.965 {
                        Vec3::new(1.15, 1.05, 0.90)
                    } else {
                        Vec3::new(1.20, 0.85, 0.70)
                    };
                    ambient += star_color * (mag * falloff);
                }
            }

            // Subtle cosmic nebula dust veil
            let neb1 = ((ray_dir.x * 2.5 + 1.2).sin()
                * (ray_dir.y * 2.5 + 0.8).cos()
                * (ray_dir.z * 2.5).sin())
            .abs();
            let neb2 = ((ray_dir.x * 5.0 - 0.4).cos() * (ray_dir.y * 5.0 + 2.1).sin()).abs();
            let neb_density = (neb1 * 0.6 + neb2 * 0.4).powi(2) * 0.012;
            ambient += Vec3::new(0.002, 0.004, 0.009) * neb_density;

            if let Some(sun_dir) = self.sun_direction {
                let cos_angle = ray_dir.dot(sun_dir);
                if cos_angle > 0.9995 {
                    ambient += self.sun_color * (self.sun_intensity * 20.0);
                }
            }
        } else if let Some(sun_dir) = self.sun_direction {
            let cos_angle = ray_dir.dot(sun_dir);
            if cos_angle > 0.0 {
                // Atmospheric Mie forward scattering haze glow
                let glow =
                    (cos_angle.powf(32.0) * 0.4 + cos_angle.powf(128.0) * 1.0) * self.sun_intensity;
                ambient += self.sun_color * glow;

                // Solar disk
                if cos_angle > 0.9995 {
                    ambient += self.sun_color * (self.sun_intensity * 20.0);
                }
            }
        }

        ambient
    }
}

fn fix_uv_seam(uv0: Vec2, uv1: Vec2, uv2: Vec2) -> (Vec2, Vec2, Vec2) {
    let mut u0 = uv0.x;
    let mut u1 = uv1.x;
    let mut u2 = uv2.x;
    let max_u = u0.max(u1).max(u2);
    let min_u = u0.min(u1).min(u2);
    if max_u - min_u > 0.5 {
        if u0 < 0.5 {
            u0 += 1.0;
        }
        if u1 < 0.5 {
            u1 += 1.0;
        }
        if u2 < 0.5 {
            u2 += 1.0;
        }
    }
    (
        Vec2::new(u0, uv0.y),
        Vec2::new(u1, uv1.y),
        Vec2::new(u2, uv2.y),
    )
}

fn append_render_mesh_triangles(
    render_mesh: &RenderMesh,
    world_mat: Mat4,
    normal_mat: Mat4,
    mat_map: &[usize],
    triangles: &mut Vec<Triangle>,
) {
    let default_mat = *mat_map.first().unwrap_or(&0);
    for chunk in render_mesh.indices.as_chunks::<3>().0 {
        let i0 = chunk[0] as usize;
        let i1 = chunk[1] as usize;
        let i2 = chunk[2] as usize;

        if i0 >= render_mesh.vertices.len()
            || i1 >= render_mesh.vertices.len()
            || i2 >= render_mesh.vertices.len()
        {
            continue;
        }

        let v0 = &render_mesh.vertices[i0];
        let v1 = &render_mesh.vertices[i1];
        let v2 = &render_mesh.vertices[i2];

        let p0 = world_mat.transform_point3(Vec3::from_slice(&v0.position));
        let p1 = world_mat.transform_point3(Vec3::from_slice(&v1.position));
        let p2 = world_mat.transform_point3(Vec3::from_slice(&v2.position));

        let n0 = normal_mat
            .transform_vector3(Vec3::from_slice(&v0.normal))
            .normalize_or_zero();
        let n1 = normal_mat
            .transform_vector3(Vec3::from_slice(&v1.normal))
            .normalize_or_zero();
        let n2 = normal_mat
            .transform_vector3(Vec3::from_slice(&v2.normal))
            .normalize_or_zero();

        let uv0 = Vec2::from_slice(&v0.uv);
        let uv1 = Vec2::from_slice(&v1.uv);
        let uv2 = Vec2::from_slice(&v2.uv);
        let (fix_uv0, fix_uv1, fix_uv2) = fix_uv_seam(uv0, uv1, uv2);

        let mat_id = mat_map.first().copied().unwrap_or(default_mat);
        triangles.push(Triangle::new(
            p0, p1, p2, n0, n1, n2, fix_uv0, fix_uv1, fix_uv2, mat_id,
        ));
    }
}

fn append_mesh_triangles(
    mesh: &Mesh,
    world_mat: Mat4,
    normal_mat: Mat4,
    mat_map: &[usize],
    triangles: &mut Vec<Triangle>,
) {
    let default_mat = *mat_map.first().unwrap_or(&0);
    for fk in mesh.faces.keys() {
        let v_keys = mesh.face_vertices(fk);
        if v_keys.len() < 3 {
            continue;
        }

        let face_mat_slot = mesh.faces.get(fk).map_or(0, |f| f.material_id as usize);
        let mat_id = mat_map.get(face_mat_slot).copied().unwrap_or(default_mat);

        let v0_key = v_keys[0];
        let p0 = world_mat.transform_point3(mesh.vertices[v0_key].position);
        let n0 = normal_mat
            .transform_vector3(mesh.vertices[v0_key].normal)
            .normalize_or_zero();
        let uv0 = mesh.vertices[v0_key].uv;

        for i in 1..(v_keys.len() - 1) {
            let v1_key = v_keys[i];
            let v2_key = v_keys[i + 1];

            let p1 = world_mat.transform_point3(mesh.vertices[v1_key].position);
            let n1 = normal_mat
                .transform_vector3(mesh.vertices[v1_key].normal)
                .normalize_or_zero();
            let uv1 = mesh.vertices[v1_key].uv;

            let p2 = world_mat.transform_point3(mesh.vertices[v2_key].position);
            let n2 = normal_mat
                .transform_vector3(mesh.vertices[v2_key].normal)
                .normalize_or_zero();
            let uv2 = mesh.vertices[v2_key].uv;

            let (fix_uv0, fix_uv1, fix_uv2) = fix_uv_seam(uv0, uv1, uv2);
            triangles.push(Triangle::new(
                p0, p1, p2, n0, n1, n2, fix_uv0, fix_uv1, fix_uv2, mat_id,
            ));
        }
    }
}

fn append_soa_triangles_to_scene(
    soa: &geo_kernel::geometry_payload::SoaMesh,
    world_mat: Mat4,
    normal_mat: Mat4,
    mat_id: usize,
    triangles: &mut Vec<Triangle>,
) {
    for &[i0_u, i1_u, i2_u] in soa.indices.as_chunks::<3>().0 {
        let (i0, i1, i2) = (i0_u as usize, i1_u as usize, i2_u as usize);
        let (Some(&lp0), Some(&lp1), Some(&lp2)) = (
            soa.positions.get(i0),
            soa.positions.get(i1),
            soa.positions.get(i2),
        ) else {
            continue;
        };
        let p0 = world_mat.transform_point3(lp0);
        let p1 = world_mat.transform_point3(lp1);
        let p2 = world_mat.transform_point3(lp2);
        let n0 = normal_mat
            .transform_vector3(soa.normals.get(i0).copied().unwrap_or(Vec3::Y))
            .normalize_or_zero();
        let n1 = normal_mat
            .transform_vector3(soa.normals.get(i1).copied().unwrap_or(Vec3::Y))
            .normalize_or_zero();
        let n2 = normal_mat
            .transform_vector3(soa.normals.get(i2).copied().unwrap_or(Vec3::Y))
            .normalize_or_zero();
        let uv0 = soa.uvs.get(i0).copied().unwrap_or(Vec2::ZERO);
        let uv1 = soa.uvs.get(i1).copied().unwrap_or(Vec2::ZERO);
        let uv2 = soa.uvs.get(i2).copied().unwrap_or(Vec2::ZERO);
        triangles.push(Triangle::new(p0, p1, p2, n0, n1, n2, uv0, uv1, uv2, mat_id));
    }
}
