//! GPU Compute Progressive Path Tracer pass (`GPU_PATHTRACER_WGSL`) for `ViewportShadingMode::Rendered`.

use geo_kernel::render_delegate::RenderCameraSnapshot;
use render_pathtracer::{GpuCameraUniform, PathTracerDelegate, GPU_PATHTRACER_WGSL};
use wgpu::util::DeviceExt;

use super::blit_shader::{pack_blit_params, ACCUM_BLIT_WGSL};


/// Progressive GPU compute path-tracing pipeline backed by `GPU_PATHTRACER_WGSL`.
pub struct GpuPathTracerPass {
    compute_pipeline: wgpu::ComputePipeline,
    compute_bgl: wgpu::BindGroupLayout,
    blit_pipeline: wgpu::RenderPipeline,
    blit_bgl: wgpu::BindGroupLayout,
    cam_buf: wgpu::Buffer,
    blit_buf: wgpu::Buffer,
    bvh_buf: Option<wgpu::Buffer>,
    tri_buf: Option<wgpu::Buffer>,
    mat_buf: Option<wgpu::Buffer>,
    light_buf: Option<wgpu::Buffer>,
    emissive_buf: Option<wgpu::Buffer>,
    light_count: u32,
    emissive_count: u32,
    accum_tex: Option<(u32, u32, wgpu::Texture, wgpu::TextureView)>,
    compute_bg: Option<wgpu::BindGroup>,
    blit_bg: Option<wgpu::BindGroup>,
    last_scene_hash: u64,
    last_camera_hash: u64,
    last_dof_bits: (u32, u32),
    pub samples_accumulated: u32,
}

impl GpuPathTracerPass {
    /// Initializes the GPU compute path tracer if the device supports `Rgba32Float` read-write storage.
    #[must_use]
    pub fn try_new(device: &wgpu::Device, target_format: wgpu::TextureFormat) -> Option<Self> {
        if !device
            .features()
            .contains(wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES)
        {
            return None;
        }

        let compute_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("gpu_pt_compute_shader"),
            source: wgpu::ShaderSource::Wgsl(GPU_PATHTRACER_WGSL.into()),
        });
        let compute_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("gpu_pt_compute_bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::StorageTexture {
                        access: wgpu::StorageTextureAccess::ReadWrite,
                        format: wgpu::TextureFormat::Rgba32Float,
                        view_dimension: wgpu::TextureViewDimension::D2,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 5,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 6,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let compute_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("gpu_pt_compute_layout"),
            bind_group_layouts: &[&compute_bgl],
            push_constant_ranges: &[],
        });
        let compute_pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("gpu_pt_compute_pipeline"),
            layout: Some(&compute_layout),
            module: &compute_shader,
            entry_point: "main",
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            cache: None,
        });

        let blit_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("gpu_pt_blit_shader"),
            source: wgpu::ShaderSource::Wgsl(ACCUM_BLIT_WGSL.into()),
        });
        let blit_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("gpu_pt_blit_bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let blit_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("gpu_pt_blit_layout"),
            bind_group_layouts: &[&blit_bgl],
            push_constant_ranges: &[],
        });
        let blit_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("gpu_pt_blit_pipeline"),
            layout: Some(&blit_layout),
            vertex: wgpu::VertexState {
                module: &blit_shader,
                entry_point: "vs_main",
                buffers: &[],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &blit_shader,
                entry_point: "fs_main",
                targets: &[Some(wgpu::ColorTargetState {
                    format: target_format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        let zero_cam = GpuCameraUniform {
            origin: [0.0; 3],
            fov_rad: 0.8,
            forward: [0.0, 0.0, -1.0],
            aspect: 1.5,
            up: [0.0, 1.0, 0.0],
            frame_idx: 0,
            right: [1.0, 0.0, 0.0],
            sample_seed: 1,
            sky_top: [0.22, 0.38, 0.72, 1.0],
            sky_horizon: [0.55, 0.64, 0.78, 1.0],
            sky_ground: [0.10, 0.11, 0.13, 1.0],
            sun_dir: [0.55, 0.80, 0.35, 2.4],
            sun_color: [1.0, 0.96, 0.88, 1.0],
            light_count: 0,
            aperture_radius: 0.0,
            focal_distance: 10.0,
            emissive_tri_count: 0,
        };
        let cam_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("gpu_pt_cam_buf"),
            contents: zero_cam.as_bytes(),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let zero_blit = pack_blit_params(1.0, 0.18, 1.15);
        let blit_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("gpu_pt_blit_buf"),
            contents: &zero_blit,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        Some(Self {
            compute_pipeline,
            compute_bgl,
            blit_pipeline,
            blit_bgl,
            cam_buf,
            blit_buf,
            bvh_buf: None,
            tri_buf: None,
            mat_buf: None,
            light_buf: None,
            emissive_buf: None,
            light_count: 0,
            emissive_count: 0,
            accum_tex: None,
            compute_bg: None,
            blit_bg: None,
            last_scene_hash: 0,
            last_camera_hash: 0,
            last_dof_bits: (0, 0),
            samples_accumulated: 0,
        })
    }

    /// Dispatches one GPU compute sample pass (if `< max_samples`) and blits to `target_view`.
    #[allow(clippy::too_many_arguments)]
    pub fn dispatch_and_blit(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        target_view: &wgpu::TextureView,
        width: u32,
        height: u32,
        cam: &RenderCameraSnapshot,
        delegate: &PathTracerDelegate,
        max_samples: u32,
        aperture_radius: f32,
        focal_distance: f32,
        exposure: f32,
    ) -> Option<u32> {
        if width == 0 || height == 0 {
            return None;
        }
        let scene_hash = delegate.last_scene_hash();
        let cam_hash = cam.content_hash();

        let scene_changed = self.bvh_buf.is_none() || scene_hash != self.last_scene_hash;
        if scene_changed {
            let (bvh, tris, mats, emissives, e_count) =
                delegate.pack_for_gpu_bytes_with_emissives()?;
            self.bvh_buf = Some(device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("gpu_pt_bvh"),
                contents: &bvh,
                usage: wgpu::BufferUsages::STORAGE,
            }));
            self.tri_buf = Some(device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("gpu_pt_tris"),
                contents: &tris,
                usage: wgpu::BufferUsages::STORAGE,
            }));
            self.mat_buf = Some(device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("gpu_pt_mats"),
                contents: &mats,
                usage: wgpu::BufferUsages::STORAGE,
            }));
            self.emissive_buf = Some(device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("gpu_pt_emissive_tris"),
                contents: &emissives,
                usage: wgpu::BufferUsages::STORAGE,
            }));
            self.emissive_count = e_count;
            let (light_bytes, l_count) = delegate.pack_lights_for_gpu_bytes();
            self.light_buf = Some(device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("gpu_pt_lights"),
                contents: &light_bytes,
                usage: wgpu::BufferUsages::STORAGE,
            }));
            self.light_count = l_count;
            self.last_scene_hash = scene_hash;
            self.samples_accumulated = 0;
            self.compute_bg = None;
        }

        let size_changed = self
            .accum_tex
            .as_ref()
            .is_none_or(|(w, h, _, _)| *w != width || *h != height);
        if size_changed {
            let tex = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("gpu_pt_accum_tex"),
                size: wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba32Float,
                usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
            self.blit_bg = Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("gpu_pt_blit_bg"),
                layout: &self.blit_bgl,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: self.blit_buf.as_entire_binding(),
                    },
                ],
            }));
            self.accum_tex = Some((width, height, tex, view));
            self.compute_bg = None;
            self.samples_accumulated = 0;
        }

        let dof_bits = (aperture_radius.to_bits(), focal_distance.to_bits());
        if cam_hash != self.last_camera_hash || dof_bits != self.last_dof_bits {
            self.last_camera_hash = cam_hash;
            self.last_dof_bits = dof_bits;
            self.samples_accumulated = 0;
        }

        if self.compute_bg.is_none() {
            let (Some(bvh), Some(tri), Some(mat), Some(light), Some(emissive), Some((_, _, _, view))) = (
                &self.bvh_buf,
                &self.tri_buf,
                &self.mat_buf,
                &self.light_buf,
                &self.emissive_buf,
                &self.accum_tex,
            ) else {
                return None;
            };
            self.compute_bg = Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("gpu_pt_compute_bg"),
                layout: &self.compute_bgl,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: self.cam_buf.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: bvh.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: tri.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: mat.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 4,
                        resource: wgpu::BindingResource::TextureView(view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 5,
                        resource: light.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 6,
                        resource: emissive.as_entire_binding(),
                    },
                ],
            }));
        }

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("gpu_pt_encoder"),
        });

        if self.samples_accumulated < max_samples {
            let (sky_top, sky_horizon, sky_ground, sun_dir, sun_color) = delegate.gpu_env_params();
            let cam_uni = GpuCameraUniform {
                origin: cam.origin.to_array(),
                fov_rad: cam.fov_y_rad,
                forward: cam.forward.to_array(),
                aspect: cam.aspect,
                up: cam.up.to_array(),
                frame_idx: self.samples_accumulated,
                right: cam.right.to_array(),
                sample_seed: self.samples_accumulated.wrapping_mul(1973).wrapping_add(1),
                sky_top,
                sky_horizon,
                sky_ground,
                sun_dir,
                sun_color,
                light_count: self.light_count,
                aperture_radius: aperture_radius.max(0.0),
                focal_distance: focal_distance.max(0.2),
                emissive_tri_count: self.emissive_count,
            };
            queue.write_buffer(&self.cam_buf, 0, cam_uni.as_bytes());

            if let Some(bg) = &self.compute_bg {
                let mut cpass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                    label: Some("gpu_pt_cpass"),
                    timestamp_writes: None,
                });
                cpass.set_pipeline(&self.compute_pipeline);
                cpass.set_bind_group(0, bg, &[]);
                cpass.dispatch_workgroups(width.div_ceil(8), height.div_ceil(8), 1);
            }
            self.samples_accumulated += 1;
        }

        let blit_params = pack_blit_params(exposure.clamp(0.05, 16.0), 0.18, 1.15);
        queue.write_buffer(&self.blit_buf, 0, &blit_params);

        if let Some(blit_bg) = &self.blit_bg {
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("gpu_pt_blit_rpass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            rpass.set_pipeline(&self.blit_pipeline);
            rpass.set_bind_group(0, blit_bg, &[]);
            rpass.draw(0..3, 0..1);
        }

        queue.submit(std::iter::once(encoder.finish()));
        Some(self.samples_accumulated)
    }
}
