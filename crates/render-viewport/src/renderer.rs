use crate::camera::ViewportCamera;
use crate::pipeline;
pub use crate::types::*;
use geo_kernel::RenderMesh;
use std::sync::Arc;
use wgpu::util::DeviceExt;

pub struct ViewportRenderer {
    pub device: Arc<wgpu::Device>,
    pub queue: Arc<wgpu::Queue>,
    mesh_pipeline: wgpu::RenderPipeline,
    udim_mesh_pipeline: wgpu::RenderPipeline,
    wireframe_pipeline: wgpu::RenderPipeline,
    pub(crate) gizmo_pipeline: wgpu::RenderPipeline,
    pub(crate) gizmo_solid_pipeline: wgpu::RenderPipeline,
    shadow_pipeline: wgpu::RenderPipeline,
    grid_pipeline: wgpu::RenderPipeline,
    pub(crate) camera_bind_group_layout: wgpu::BindGroupLayout,
    pub(crate) model_bind_group_layout: wgpu::BindGroupLayout,
    pub texture_bind_group_layout: wgpu::BindGroupLayout,
    pub udim_texture_bind_group_layout: wgpu::BindGroupLayout,
    pub default_texture_bind_group: wgpu::BindGroup,
    camera_buffer: wgpu::Buffer,
    pub(crate) camera_bind_group: wgpu::BindGroup,
    lights_buffer: wgpu::Buffer,
    lights_bind_group_layout: wgpu::BindGroupLayout,
    lights_bind_group: wgpu::BindGroup,
    grid_vertex_buffer: wgpu::Buffer,
    _shadow_texture: wgpu::Texture,
    shadow_view: wgpu::TextureView,
    shadow_sampler: wgpu::Sampler,
    _env_texture: wgpu::Texture,
    env_sampler: wgpu::Sampler,
    pub(crate) reference_pipeline: crate::reference_render::ReferenceImagePipeline,
    model_uniform_pool: Vec<(wgpu::Buffer, wgpu::BindGroup)>,
    id_pick_pass: crate::IdPickPass,
    pub floating_origin_scratch: crate::FloatingOriginScratch,
    pub clip_region: Option<([f32; 3], [f32; 3])>,
    pub lookdev_env: crate::LookDevEnvConfig,
    pub loaded_hdri: Option<crate::LoadedHdriSummary>,
    udim_mesh_bind_groups: std::collections::HashMap<usize, wgpu::BindGroup>,
}

impl ViewportRenderer {
    pub fn new(
        device: Arc<wgpu::Device>,
        queue: Arc<wgpu::Queue>,
        surface_format: wgpu::TextureFormat,
    ) -> Self {
        let (camera_layout, camera_buffer, camera_bind_group) =
            pipeline::create_camera_resources(&device);
        let model_bind_group_layout = pipeline::create_model_layout(&device);
        let texture_bind_group_layout = pipeline::create_texture_layout(&device);
        let udim_texture_bind_group_layout = crate::lookdev_udim::create_udim_texture_layout(&device);
        let vertex_layout = pipeline::create_vertex_layout();

        // High-resolution 2048x2048 shadow depth map & PCF comparison sampler
        let shadow_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Shadow Map Texture"),
            size: wgpu::Extent3d {
                width: 2048,
                height: 2048,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let shadow_view = shadow_texture.create_view(&wgpu::TextureViewDescriptor::default());

        let shadow_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Shadow Comparison Sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Nearest,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });

        let (_env_texture, env_view) = crate::hdri_ibl::create_default_hdri_texture(&device, &queue);
        let env_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("LookDev HDRI Sampler"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        let (lights_layout, lights_buffer, lights_bind_group) = pipeline::create_lights_resources(
            &device,
            &shadow_view,
            &shadow_sampler,
            &env_view,
            &env_sampler,
        );

        let mesh_pipeline = pipeline::create_mesh_pipeline(
            &device,
            surface_format,
            &camera_layout,
            &model_bind_group_layout,
            &lights_layout,
            &texture_bind_group_layout,
            &vertex_layout,
        );
        let udim_mesh_pipeline = crate::lookdev_udim::create_udim_mesh_pipeline(
            &device,
            surface_format,
            &camera_layout,
            &model_bind_group_layout,
            &lights_layout,
            &udim_texture_bind_group_layout,
            &vertex_layout,
        );

        let wireframe_pipeline = pipeline::create_wireframe_pipeline(
            &device,
            surface_format,
            &camera_layout,
            &model_bind_group_layout,
            &vertex_layout,
        );

        let gizmo_pipeline = pipeline::create_gizmo_pipeline(
            &device,
            surface_format,
            &camera_layout,
            &model_bind_group_layout,
            &vertex_layout,
        );

        let gizmo_solid_pipeline = pipeline::create_solid_gizmo_pipeline(
            &device,
            surface_format,
            &camera_layout,
            &model_bind_group_layout,
            &vertex_layout,
        );

        let shadow_pipeline = pipeline::create_shadow_pipeline(
            &device,
            &camera_layout,
            &model_bind_group_layout,
            &vertex_layout,
        );

        let (grid_pipeline, grid_vertex_buffer) =
            pipeline::create_grid_pipeline(&device, surface_format, &camera_layout);

        // Create 1x1 default textures: white albedo, flat normal [128, 128, 255, 255], and white roughness/metallic
        let albedo_tex = device.create_texture_with_data(
            &queue,
            &wgpu::TextureDescriptor {
                label: Some("Default Albedo Texture"),
                size: wgpu::Extent3d {
                    width: 1,
                    height: 1,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8UnormSrgb,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            },
            wgpu::util::TextureDataOrder::LayerMajor,
            &[255, 255, 255, 255],
        );
        let albedo_view = albedo_tex.create_view(&wgpu::TextureViewDescriptor::default());

        let normal_tex = device.create_texture_with_data(
            &queue,
            &wgpu::TextureDescriptor {
                label: Some("Default Normal Texture"),
                size: wgpu::Extent3d {
                    width: 1,
                    height: 1,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8UnormSrgb,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            },
            wgpu::util::TextureDataOrder::LayerMajor,
            &[128, 128, 255, 255],
        );
        let normal_view = normal_tex.create_view(&wgpu::TextureViewDescriptor::default());

        let rm_tex = device.create_texture_with_data(
            &queue,
            &wgpu::TextureDescriptor {
                label: Some("Default Roughness Metallic Texture"),
                size: wgpu::Extent3d {
                    width: 1,
                    height: 1,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8UnormSrgb,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            },
            wgpu::util::TextureDataOrder::LayerMajor,
            &[255, 255, 255, 255],
        );
        let rm_view = rm_tex.create_view(&wgpu::TextureViewDescriptor::default());

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Default Texture Sampler"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        let default_texture_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Default Texture Bind Group"),
            layout: &texture_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&albedo_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&normal_view),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::TextureView(&rm_view),
                },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });

        let reference_pipeline = crate::reference_render::ReferenceImagePipeline::new(
            &device,
            surface_format,
            &camera_layout,
        );

        let id_pick_pass = crate::IdPickPass::new(&device);

        Self {
            device,
            queue,
            mesh_pipeline,
            udim_mesh_pipeline,
            wireframe_pipeline,
            gizmo_pipeline,
            gizmo_solid_pipeline,
            shadow_pipeline,
            grid_pipeline,
            camera_bind_group_layout: camera_layout,
            model_bind_group_layout,
            texture_bind_group_layout,
            udim_texture_bind_group_layout,
            default_texture_bind_group,
            camera_buffer,
            camera_bind_group,
            lights_buffer,
            lights_bind_group_layout: lights_layout,
            lights_bind_group,
            grid_vertex_buffer,
            _shadow_texture: shadow_texture,
            shadow_view,
            shadow_sampler,
            _env_texture,
            env_sampler,
            reference_pipeline,
            model_uniform_pool: Vec::with_capacity(64),
            id_pick_pass,
            floating_origin_scratch: crate::FloatingOriginScratch::with_capacity(64),
            clip_region: None,
            lookdev_env: crate::LookDevEnvConfig::default(),
            loaded_hdri: None,
            udim_mesh_bind_groups: std::collections::HashMap::new(),
        }
    }

    /// Renders `items` to the offscreen `R32Uint` ID buffer and returns the picked target at `(x, y)`.
    pub fn pick_object_at(
        &mut self,
        width: u32,
        height: u32,
        x: u32,
        y: u32,
        view_proj: core_math::Mat4,
        items: &[(crate::PickTargetId, &MeshDrawCall)],
    ) -> Option<crate::PickTargetId> {
        self.id_pick_pass
            .pick_at(&self.device, &self.queue, width, height, x, y, view_proj, items)
    }

    fn ensure_model_uniform_slot(&mut self, slot: usize, data: &ModelUniform) {
        if slot >= self.model_uniform_pool.len() {
            let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Pooled Model Uniform Buffer"),
                size: std::mem::size_of::<ModelUniform>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("Pooled Model Bind Group"),
                layout: &self.model_bind_group_layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: buffer.as_entire_binding(),
                }],
            });
            self.model_uniform_pool.push((buffer, bind_group));
        }
        self.queue
            .write_buffer(&self.model_uniform_pool[slot].0, 0, bytemuck::bytes_of(data));
    }

    /// Upload a CPU RenderMesh into GPU buffers
    pub fn upload_mesh(&self, render_mesh: &RenderMesh) -> GpuMesh {
        let vertex_buffer = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("Mesh Vertex Buffer"),
                contents: bytemuck::cast_slice(&render_mesh.vertices),
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            });

        let index_buffer = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("Mesh Index Buffer"),
                contents: bytemuck::cast_slice(&render_mesh.indices),
                usage: wgpu::BufferUsages::INDEX,
            });

        let wireframe_index_buffer =
            self.device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("Wireframe Index Buffer"),
                    contents: bytemuck::cast_slice(&render_mesh.wireframe_indices),
                    usage: wgpu::BufferUsages::INDEX,
                });

        GpuMesh {
            vertex_buffer,
            vertex_count: render_mesh.vertices.len() as u32,
            index_buffer,
            index_count: render_mesh.indices.len() as u32,
            wireframe_index_buffer,
            wireframe_index_count: render_mesh.wireframe_indices.len() as u32,
            submeshes: render_mesh.submeshes.clone(),
        }
    }

    /// Streams updated vertex data in-place into an existing [`GpuMesh`] without reallocating
    /// buffers or re-uploading indices. Returns `false` if the vertex count changed.
    pub fn update_mesh_vertices(
        &self,
        gpu_mesh: &GpuMesh,
        vertices: &[geo_kernel::GpuVertex],
    ) -> bool {
        if vertices.len() != gpu_mesh.vertex_count as usize {
            return false;
        }
        crate::stream_dirty_slice(&self.queue, &gpu_mesh.vertex_buffer, 0, vertices);
        true
    }

    /// Streams only the modified `[start_vertex .. start_vertex + slice.len()]` vertex range to GPU.
    pub fn update_mesh_vertex_slice(
        &self,
        gpu_mesh: &GpuMesh,
        start_vertex: usize,
        slice: &[geo_kernel::GpuVertex],
    ) -> bool {
        if slice.is_empty() || start_vertex + slice.len() > gpu_mesh.vertex_count as usize {
            return false;
        }
        crate::stream_dirty_slice(&self.queue, &gpu_mesh.vertex_buffer, start_vertex, slice);
        true
    }

    /// Render the viewport scene
    #[allow(clippy::too_many_arguments)]
    pub fn render_scene(
        &mut self,
        target_view: &wgpu::TextureView,
        depth_view: &wgpu::TextureView,
        camera: &ViewportCamera,
        meshes: &[MeshDrawCall],
        lights: &[GpuLight],
        show_grid: bool,
        shading_mode: ViewportShadingMode,
        lighting_mode: crate::types::ViewportLightingMode,
        exposure: f32,
        tonemapping: TonemappingMode,
        cavity_intensity: f32,
    ) {
        self.render_scene_in_rect(
            target_view,
            depth_view,
            camera,
            meshes,
            lights,
            show_grid,
            shading_mode,
            lighting_mode,
            exposure,
            tonemapping,
            cavity_intensity,
            None,
            true,
        );
    }

    /// Render the viewport scene into an optional `[x, y, width, height]` sub-viewport
    /// (used by Quad View `Ctrl+Alt+Q`), optionally preserving prior quadrants (`clear_target = false`).
    #[allow(clippy::too_many_arguments)]
    pub fn render_scene_in_rect(
        &mut self,
        target_view: &wgpu::TextureView,
        depth_view: &wgpu::TextureView,
        camera: &ViewportCamera,
        meshes: &[MeshDrawCall],
        lights: &[GpuLight],
        show_grid: bool,
        shading_mode: ViewportShadingMode,
        lighting_mode: crate::types::ViewportLightingMode,
        exposure: f32,
        tonemapping: TonemappingMode,
        cavity_intensity: f32,
        viewport_rect: Option<[f32; 4]>,
        clear_target: bool,
    ) {
        // Compute directional light view-projection matrix for shadows
        let using_scene_lights = lighting_mode == crate::types::ViewportLightingMode::SceneOnly
            || (lighting_mode == crate::types::ViewportLightingMode::Auto && !lights.is_empty());
        let sun_dir = if using_scene_lights {
            lights
                .iter()
                .find(|l| l.position[3] == 0.0 && l.spot_params[2] > 0.0)
                .map(|l| {
                    core_math::Vec3::new(l.direction[0], l.direction[1], l.direction[2])
                        .normalize_or_zero()
                })
                .filter(|d| d.length_squared() > 0.1)
                .map(|d| if d.y > 0.0 { d } else { -d })
                .unwrap_or_else(|| core_math::Vec3::new(0.577, 0.707, 0.408).normalize())
        } else {
            let view_dir = (camera.eye_position() - camera.target).normalize_or_zero();
            let up_ref = if view_dir.y.abs() > 0.99 {
                core_math::Vec3::Z
            } else {
                core_math::Vec3::Y
            };
            let cam_right = up_ref.cross(view_dir).normalize_or_zero();
            let cam_up = view_dir.cross(cam_right);
            if lighting_mode == crate::types::ViewportLightingMode::Headlight {
                (view_dir * 0.85 + cam_right * 0.25 + cam_up * 0.45).normalize_or_zero()
            } else {
                (view_dir * 0.65 + cam_right * 0.55 + cam_up * 0.52).normalize_or_zero()
            }
        };

        let center = camera.target;
        let light_pos = center + sun_dir * 30.0;
        let light_view = core_math::Mat4::look_at_rh(light_pos, center, core_math::Vec3::Y);
        let light_proj = core_math::Mat4::orthographic_rh(-20.0, 20.0, -20.0, 20.0, 1.0, 70.0);
        let light_view_proj = light_proj * light_view;

        // Update camera uniform
        let eye = camera.eye_position();
        let vp = camera.view_projection_matrix();
        let inv_vp = vp.inverse();
        let camera_data = CameraUniform {
            view_proj: vp.to_cols_array(),
            eye_pos: [eye.x, eye.y, eye.z, 1.0],
            viewport_params: [
                shading_mode.as_shader_id(),
                exposure.max(0.01),
                tonemapping.as_shader_id(),
                cavity_intensity.max(0.0),
            ],
            light_view_proj: light_view_proj.to_cols_array(),
            inv_view_proj: inv_vp.to_cols_array(),
        };
        self.queue
            .write_buffer(&self.camera_buffer, 0, bytemuck::bytes_of(&camera_data));

        // Update lights uniform (light_count[1] encodes ViewportLightingMode)
        let mut lights_data = LightsUniform::default();
        let num_lights = lights.len().min(MAX_SCENE_LIGHTS);
        lights_data.light_count[0] = num_lights as u32;
        lights_data.light_count[1] = lighting_mode.as_shader_id();
        let [lz, lw] = self.lookdev_env.pack_to_light_zw();
        lights_data.light_count[2] = lz;
        lights_data.light_count[3] = lw;
        for (i, &l) in lights.iter().take(MAX_SCENE_LIGHTS).enumerate() {
            lights_data.lights[i] = l;
        }
        if let Some((c_min, c_max)) = self.clip_region {
            lights_data.clip_min = [c_min[0], c_min[1], c_min[2], 1.0];
            lights_data.clip_max = [c_max[0], c_max[1], c_max[2], 1.0];
        }
        self.queue
            .write_buffer(&self.lights_buffer, 0, bytemuck::bytes_of(&lights_data));

        // Pre-populate pooled ModelUniform buffers & bind groups before opening render passes
        // (zero per-frame GPU buffer/bind-group allocations in steady state).
        let mut slot_cursor = 0_usize;
        let mut shadow_slots = Vec::with_capacity(meshes.len());
        let mut submesh_slot_ranges = Vec::with_capacity(meshes.len());
        let mut wire_slots = Vec::with_capacity(meshes.len());
        for item in meshes {
            let base_data = ModelUniform {
                model: item.model_matrix.to_cols_array(),
                color: item.color,
                material: item.material,
            };
            let base_slot = slot_cursor;
            slot_cursor += 1;
            self.ensure_model_uniform_slot(base_slot, &base_data);
            shadow_slots.push(base_slot);

            if !item.mesh.submeshes.is_empty() && !item.submesh_materials.is_empty() {
                let start = slot_cursor;
                for submesh in &item.mesh.submeshes {
                    let sm = item
                        .submesh_materials
                        .get(submesh.material_id as usize)
                        .copied()
                        .unwrap_or(SubMeshMaterial {
                            color: item.color,
                            material: item.material,
                        });
                    let sm_data = ModelUniform {
                        model: item.model_matrix.to_cols_array(),
                        color: sm.color,
                        material: sm.material,
                    };
                    let s = slot_cursor;
                    slot_cursor += 1;
                    self.ensure_model_uniform_slot(s, &sm_data);
                }
                submesh_slot_ranges.push(Some(start..slot_cursor));
            } else {
                submesh_slot_ranges.push(None);
            }

            if item.show_wireframe && item.mesh.wireframe_index_count > 0 {
                let wire_flags = item.material[3] as u32;
                let is_active_wire = (wire_flags & 32u32) != 0;
                let wire_col = if is_active_wire {
                    [0.95, 0.62, 0.22, 0.58]
                } else {
                    [0.10, 0.12, 0.16, 0.50]
                };
                let wire_data = ModelUniform {
                    model: item.model_matrix.to_cols_array(),
                    color: wire_col,
                    material: [0.0, 1.0, 0.0, 0.0],
                };
                let w_slot = slot_cursor;
                slot_cursor += 1;
                self.ensure_model_uniform_slot(w_slot, &wire_data);
                wire_slots.push(Some(w_slot));
            } else {
                wire_slots.push(None);
            }
        }

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Viewport Render Encoder"),
            });

        // 1. Directional Shadow Pass (depth-only)
        {
            let mut shadow_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Viewport Shadow Pass"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.shadow_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            shadow_pass.set_pipeline(&self.shadow_pipeline);
            shadow_pass.set_bind_group(0, &self.camera_bind_group, &[]);
            for (idx, item) in meshes.iter().enumerate() {
                shadow_pass.set_bind_group(1, &self.model_uniform_pool[shadow_slots[idx]].1, &[]);
                shadow_pass.set_vertex_buffer(0, item.mesh.vertex_buffer.slice(..));
                shadow_pass
                    .set_index_buffer(item.mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                shadow_pass.draw_indexed(0..item.mesh.index_count, 0, 0..1);
            }
        }

        // 2. Main Color Pass
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Viewport Main Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: if clear_target {
                            wgpu::LoadOp::Clear(wgpu::Color {
                                r: 0.18,
                                g: 0.19,
                                b: 0.21,
                                a: 1.0,
                            })
                        } else {
                            wgpu::LoadOp::Load
                        },
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: if clear_target {
                            wgpu::LoadOp::Clear(1.0)
                        } else {
                            wgpu::LoadOp::Load
                        },
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                occlusion_query_set: None,
                timestamp_writes: None,
            });

            if let Some([vx, vy, vw, vh]) = viewport_rect {
                let w_clamped = vw.max(1.0);
                let h_clamped = vh.max(1.0);
                pass.set_viewport(vx, vy, w_clamped, h_clamped, 0.0, 1.0);
                pass.set_scissor_rect(
                    vx.max(0.0) as u32,
                    vy.max(0.0) as u32,
                    w_clamped as u32,
                    h_clamped as u32,
                );
            }

            // 1. Render Ground Grid
            if show_grid {
                pass.set_pipeline(&self.grid_pipeline);
                pass.set_bind_group(0, &self.camera_bind_group, &[]);
                pass.set_vertex_buffer(0, self.grid_vertex_buffer.slice(..));
                pass.draw(0..6, 0..1);
            }

            // 2. Render Meshes
            for (idx, item) in meshes.iter().enumerate() {
                let mesh = item.mesh;

                // Shaded Pass (route UDIM multi-tile meshes through udim_mesh_pipeline)
                let mesh_ptr = (mesh as *const GpuMesh) as usize;
                if let Some(udim_bg) = self.udim_mesh_bind_groups.get(&mesh_ptr) {
                    pass.set_pipeline(&self.udim_mesh_pipeline);
                    pass.set_bind_group(0, &self.camera_bind_group, &[]);
                    pass.set_bind_group(2, &self.lights_bind_group, &[]);
                    pass.set_bind_group(3, udim_bg, &[]);
                } else {
                    pass.set_pipeline(&self.mesh_pipeline);
                    pass.set_bind_group(0, &self.camera_bind_group, &[]);
                    pass.set_bind_group(2, &self.lights_bind_group, &[]);
                    let tex_bg = item
                        .texture_bind_group
                        .unwrap_or(&self.default_texture_bind_group);
                    pass.set_bind_group(3, tex_bg, &[]);
                }
                pass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
                pass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);

                if let Some(ref sm_range) = submesh_slot_ranges[idx] {
                    for (submesh, slot) in mesh.submeshes.iter().zip(sm_range.clone()) {
                        pass.set_bind_group(1, &self.model_uniform_pool[slot].1, &[]);
                        pass.draw_indexed(
                            submesh.index_start..(submesh.index_start + submesh.index_count),
                            0,
                            0..1,
                        );
                    }
                } else {
                    pass.set_bind_group(1, &self.model_uniform_pool[shadow_slots[idx]].1, &[]);
                    pass.draw_indexed(0..mesh.index_count, 0, 0..1);
                }

                // Wireframe Pass
                if let Some(w_slot) = wire_slots[idx] {
                    pass.set_pipeline(&self.wireframe_pipeline);
                    pass.set_bind_group(0, &self.camera_bind_group, &[]);
                    pass.set_bind_group(1, &self.model_uniform_pool[w_slot].1, &[]);
                    pass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
                    pass.set_index_buffer(
                        mesh.wireframe_index_buffer.slice(..),
                        wgpu::IndexFormat::Uint32,
                    );
                    pass.draw_indexed(0..mesh.wireframe_index_count, 0, 0..1);
                }
            }
        }

        self.queue.submit(std::iter::once(encoder.finish()));
    }

    /// Uploads RGBA8 pixel data to a 2D GPU texture and returns the texture and its default view.
    pub fn create_texture_from_rgba(
        &self,
        width: u32,
        height: u32,
        rgba: &[u8],
        label: &str,
    ) -> (wgpu::Texture, wgpu::TextureView) {
        let size = wgpu::Extent3d {
            width: width.max(1),
            height: height.max(1),
            depth_or_array_layers: 1,
        };
        let texture = self.device.create_texture_with_data(
            &self.queue,
            &wgpu::TextureDescriptor {
                label: Some(label),
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8UnormSrgb,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            },
            wgpu::util::TextureDataOrder::LayerMajor,
            rgba,
        );
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        (texture, view)
    }

    /// Creates a UDIM `texture_2d_array<f32>` bind group for full-res multi-tile PBR rendering.
    #[must_use]
    pub fn create_udim_texture_bind_group(
        &self,
        albedo_array: &wgpu::TextureView,
        normal_array: &wgpu::TextureView,
        rm_array: &wgpu::TextureView,
    ) -> wgpu::BindGroup {
        crate::lookdev_udim::create_udim_texture_bind_group(
            &self.device,
            &self.udim_texture_bind_group_layout,
            albedo_array,
            normal_array,
            rm_array,
        )
    }

    /// Uploads an equirectangular `.hdr`/`.exr` texture to GPU IBL and binds it into LookDev.
    pub fn load_hdri_environment(&mut self, path: &std::path::Path) -> Result<String, String> {
        let (tex, view, summary) =
            crate::hdri_ibl::upload_equirectangular_hdri_texture(&self.device, &self.queue, path)?;
        self.lights_bind_group = pipeline::build_lights_bind_group(
            &self.device,
            &self.lights_bind_group_layout,
            &self.lights_buffer,
            &self.shadow_view,
            &self.shadow_sampler,
            &view,
            &self.env_sampler,
        );
        self._env_texture = tex;
        self.lookdev_env = crate::hdri_ibl::config_from_hdri(&summary, self.lookdev_env);
        let label = summary.label.clone();
        self.loaded_hdri = Some(summary);
        Ok(label)
    }

    /// Registers a multi-tile UDIM `texture_2d_array` bind group for `mesh` so `render_scene`
    /// renders it natively through `udim_mesh_pipeline`.
    pub fn set_udim_bind_group_for_mesh(&mut self, mesh: &GpuMesh, bg: wgpu::BindGroup) {
        self.udim_mesh_bind_groups
            .insert((mesh as *const GpuMesh) as usize, bg);
    }

    /// Clears all per-mesh UDIM bind group overrides.
    pub fn clear_udim_bind_groups(&mut self) {
        self.udim_mesh_bind_groups.clear();
    }

    /// Returns the live `texture_2d_array<f32>` UDIM render pipeline.
    #[must_use]
    pub fn udim_mesh_pipeline(&self) -> &wgpu::RenderPipeline {
        &self.udim_mesh_pipeline
    }

    /// Creates a PBR texture bind group for custom albedo, normal, and roughness/metallic views.
    pub fn create_pbr_texture_bind_group(
        &self,
        albedo_view: &wgpu::TextureView,
        normal_view: &wgpu::TextureView,
        rm_view: &wgpu::TextureView,
    ) -> wgpu::BindGroup {
        let sampler = self.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("PBR Material Texture Sampler"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Custom PBR Texture Bind Group"),
            layout: &self.texture_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(albedo_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(normal_view),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::TextureView(rm_view),
                },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        })
    }
}
