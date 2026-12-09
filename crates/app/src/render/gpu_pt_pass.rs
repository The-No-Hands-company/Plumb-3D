//! GPU Compute Progressive Path Tracer pass (`GPU_PATHTRACER_WGSL`) for `ViewportShadingMode::Rendered`.

use geo_kernel::render_delegate::RenderCameraSnapshot;
use render_pathtracer::{GpuCameraUniform, PathTracerDelegate, GPU_PATHTRACER_WGSL};
use wgpu::util::DeviceExt;

fn pack_blit_params(exposure: f32, bloom_intensity: f32, bloom_threshold: f32) -> [u8; 16] {
    let mut bytes = [0u8; 16];
    bytes[0..4].copy_from_slice(&exposure.to_le_bytes());
    bytes[4..8].copy_from_slice(&bloom_intensity.to_le_bytes());
    bytes[8..12].copy_from_slice(&bloom_threshold.to_le_bytes());
    bytes
}

const ACCUM_BLIT_WGSL: &str = r#"
struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vid: u32) -> VsOut {
    var positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 3.0, -1.0),
        vec2<f32>(-1.0,  3.0)
    );
    let p = positions[vid];
    var out: VsOut;
    out.pos = vec4<f32>(p, 0.0, 1.0);
    out.uv = vec2<f32>(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
    return out;
}

@group(0) @binding(0)
var t_accum: texture_2d<f32>;
@group(0) @binding(1)
var<uniform> blit_params: BlitParams;

struct BlitParams {
    exposure: f32,
    bloom_intensity: f32,
    bloom_threshold: f32,
    pad: f32,
};

fn agx_tonemap(col: vec3<f32>) -> vec3<f32> {
    let agx_mat = mat3x3<f32>(
        vec3<f32>(0.84247906, 0.04232824, 0.04237565),
        vec3<f32>(0.07843360, 0.87846864, 0.07843360),
        vec3<f32>(0.07922375, 0.07916613, 0.87914297),
    );
    let agx_outset = mat3x3<f32>(
        vec3<f32>( 1.19687900, -0.05289685, -0.05297163),
        vec3<f32>(-0.09802088,  1.15190313, -0.09804345),
        vec3<f32>(-0.09902974, -0.09896118,  1.15107368),
    );
    var v = agx_mat * max(col, vec3<f32>(1e-6));
    let min_ev = -12.47393;
    let max_ev = 4.026069;
    v = clamp(log2(max(v, vec3<f32>(1e-6))), vec3<f32>(min_ev), vec3<f32>(max_ev));
    let t = (v - min_ev) / (max_ev - min_ev);
    let t2 = t * t;
    let t4 = t2 * t2;
    let s = 15.5 * t4 * t2 - 40.14 * t4 * t + 31.96 * t4 - 6.868 * t2 * t + 0.4298 * t2 + 0.1191 * t - 0.00232;
    let out = agx_outset * s;
    return clamp(pow(max(out, vec3<f32>(0.0)), vec3<f32>(2.2)), vec3<f32>(0.0), vec3<f32>(1.0));
}

fn bilateral_atrous_sample(coord: vec2<i32>, dims_i: vec2<i32>) -> vec3<f32> {
    let center = textureLoad(t_accum, coord, 0).rgb;
    let c_lum = dot(center, vec3<f32>(0.2126, 0.7152, 0.0722));
    var sum = center;
    var w_sum = 1.0;

    for (var dy = -1; dy <= 1; dy = dy + 1) {
        for (var dx = -1; dx <= 1; dx = dx + 1) {
            if (dx == 0 && dy == 0) {
                continue;
            }
            let sc = clamp(coord + vec2<i32>(dx * 2, dy * 2), vec2<i32>(0), dims_i - vec2<i32>(1));
            let tap = textureLoad(t_accum, sc, 0).rgb;
            let t_lum = dot(tap, vec3<f32>(0.2126, 0.7152, 0.0722));
            let d = abs(t_lum - c_lum);
            let w = exp(-(d * d) / max(0.08 * (c_lum + 0.15), 0.005)) * 0.65;
            sum += tap * w;
            w_sum += w;
        }
    }
    return sum / w_sum;
}

fn sample_hdr_bloom(coord: vec2<i32>, dims_i: vec2<i32>, threshold: f32) -> vec3<f32> {
    var bloom = vec3<f32>(0.0);
    var w_sum = 0.0;
    var offsets = array<vec2<i32>, 8>(
        vec2<i32>(-4, 0), vec2<i32>(4, 0), vec2<i32>(0, -4), vec2<i32>(0, 4),
        vec2<i32>(-3, -3), vec2<i32>(3, -3), vec2<i32>(-3, 3), vec2<i32>(3, 3),
    );
    for (var i = 0u; i < 8u; i = i + 1u) {
        let sc = clamp(coord + offsets[i], vec2<i32>(0), dims_i - vec2<i32>(1));
        let col = textureLoad(t_accum, sc, 0).rgb * blit_params.exposure;
        let lum = dot(col, vec3<f32>(0.2126, 0.7152, 0.0722));
        let excess = max(lum - threshold, 0.0) / max(lum, 1e-4);
        let w = select(0.55, 1.0, i < 4u);
        bloom += col * excess * w;
        w_sum += w;
    }
    return bloom / max(w_sum, 1.0);
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let dims = vec2<f32>(textureDimensions(t_accum));
    let dims_i = vec2<i32>(dims);
    let coord = clamp(vec2<i32>(in.uv * dims), vec2<i32>(0), dims_i - vec2<i32>(1));
    let hdr = bilateral_atrous_sample(coord, dims_i) * max(blit_params.exposure, 0.01);
    let bloom = sample_hdr_bloom(coord, dims_i, blit_params.bloom_threshold);
    let combined = hdr + bloom * blit_params.bloom_intensity;
    let mapped = agx_tonemap(combined);
    var srgb = pow(mapped, vec3<f32>(1.0 / 2.2));
    // 1-LSB triangular Interleaved Gradient Noise (IGN) dithering to eliminate 8-bit banding
    let ign = fract(52.9829189 * fract(dot(vec2<f32>(coord), vec2<f32>(0.06711056, 0.00583715))));
    srgb = clamp(srgb + vec3<f32>((ign - 0.5) / 255.0), vec3<f32>(0.0), vec3<f32>(1.0));
    return vec4<f32>(srgb, 1.0);
}
"#;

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
