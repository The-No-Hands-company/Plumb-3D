use crate::renderer::ViewportRenderer;
use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct ReferenceVertex {
    position: [f32; 3],
    uv: [f32; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct ReferenceUniform {
    model: [[f32; 4]; 4],
    opacity: f32,
    _pad: [f32; 3],
}

/// Draw call descriptor for a viewport-only orthographic/perspective reference image plane.
pub struct ReferenceImageDrawItem<'a> {
    pub model_matrix: [[f32; 4]; 4],
    pub opacity: f32,
    pub show_in_front: bool,
    pub texture_bind_group: &'a wgpu::BindGroup,
}

pub(crate) struct ReferenceImagePipeline {
    pub tex_layout: wgpu::BindGroupLayout,
    uniform_layout: wgpu::BindGroupLayout,
    pipeline_depth: wgpu::RenderPipeline,
    pipeline_xray: wgpu::RenderPipeline,
    quad_vbo: wgpu::Buffer,
    quad_ibo: wgpu::Buffer,
}

const REFERENCE_IMAGE_WGSL: &str = r#"
struct CameraUniform {
    view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,
};
@group(0) @binding(0) var<uniform> camera: CameraUniform;

struct RefUniform {
    model: mat4x4<f32>,
    opacity: f32,
    _pad0: f32,
    _pad1: f32,
    _pad2: f32,
};
@group(1) @binding(0) var<uniform> ref_u: RefUniform;

@group(2) @binding(0) var ref_tex: texture_2d<f32>;
@group(2) @binding(1) var ref_sampler: sampler;

struct VsOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@location(0) pos: vec3<f32>, @location(1) uv: vec2<f32>) -> VsOut {
    var out: VsOut;
    let world_pos = ref_u.model * vec4<f32>(pos, 1.0);
    out.clip_pos = camera.view_proj * world_pos;
    out.uv = uv;
    return out;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let texel = textureSample(ref_tex, ref_sampler, in.uv);
    let alpha = clamp(texel.a * ref_u.opacity, 0.0, 1.0);
    if (alpha < 0.005) {
        discard;
    }
    return vec4<f32>(texel.rgb, alpha);
}
"#;

impl ReferenceImagePipeline {
    pub(crate) fn new(
        device: &wgpu::Device,
        surface_format: wgpu::TextureFormat,
        camera_layout: &wgpu::BindGroupLayout,
    ) -> Self {
        let uniform_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Reference Image Uniform Layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let tex_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Reference Image Texture Layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Reference Image Shader"),
            source: wgpu::ShaderSource::Wgsl(REFERENCE_IMAGE_WGSL.into()),
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Reference Image Pipeline Layout"),
            bind_group_layouts: &[camera_layout, &uniform_layout, &tex_layout],
            push_constant_ranges: &[],
        });

        let vertex_buffers = [wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<ReferenceVertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute {
                    offset: 0,
                    shader_location: 0,
                    format: wgpu::VertexFormat::Float32x3,
                },
                wgpu::VertexAttribute {
                    offset: 12,
                    shader_location: 1,
                    format: wgpu::VertexFormat::Float32x2,
                },
            ],
        }];

        let make_pipeline = |depth_compare: wgpu::CompareFunction, label: &str| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: "vs_main",
                    buffers: &vertex_buffers,
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: "fs_main",
                    targets: &[Some(wgpu::ColorTargetState {
                        format: surface_format,
                        blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    cull_mode: None,
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: wgpu::TextureFormat::Depth32Float,
                    depth_write_enabled: false,
                    depth_compare,
                    stencil: wgpu::StencilState::default(),
                    bias: wgpu::DepthBiasState::default(),
                }),
                multisample: wgpu::MultisampleState::default(),
                multiview: None,
                cache: None,
            })
        };

        let pipeline_depth = make_pipeline(
            wgpu::CompareFunction::LessEqual,
            "Reference Image Pipeline (Depth)",
        );
        let pipeline_xray = make_pipeline(
            wgpu::CompareFunction::Always,
            "Reference Image Pipeline (In-Front)",
        );

        let verts = [
            ReferenceVertex {
                position: [-0.5, -0.5, 0.0],
                uv: [0.0, 1.0],
            },
            ReferenceVertex {
                position: [0.5, -0.5, 0.0],
                uv: [1.0, 1.0],
            },
            ReferenceVertex {
                position: [0.5, 0.5, 0.0],
                uv: [1.0, 0.0],
            },
            ReferenceVertex {
                position: [-0.5, 0.5, 0.0],
                uv: [0.0, 0.0],
            },
        ];
        let indices: [u16; 6] = [0, 1, 2, 0, 2, 3];

        let quad_vbo = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Reference Quad VBO"),
            contents: bytemuck::cast_slice(&verts),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let quad_ibo = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Reference Quad IBO"),
            contents: bytemuck::cast_slice(&indices),
            usage: wgpu::BufferUsages::INDEX,
        });

        Self {
            tex_layout,
            uniform_layout,
            pipeline_depth,
            pipeline_xray,
            quad_vbo,
            quad_ibo,
        }
    }
}

impl ViewportRenderer {
    /// Uploads RGBA8 image data as a GPU texture bind group for a Viewport Reference Image Plane.
    #[must_use]
    pub fn create_reference_texture_bind_group(
        &self,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> wgpu::BindGroup {
        let size = wgpu::Extent3d {
            width: width.max(1),
            height: height.max(1),
            depth_or_array_layers: 1,
        };
        let texture = self.device.create_texture_with_data(
            &self.queue,
            &wgpu::TextureDescriptor {
                label: Some("Viewport Reference Image Texture"),
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8UnormSrgb,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            },
            wgpu::util::TextureDataOrder::LayerMajor,
            rgba,
        );
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = self.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Reference Image Sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Reference Image Texture Bind Group"),
            layout: &self.reference_pipeline.tex_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        })
    }

    /// Renders viewport-only reference image planes with alpha blending.
    pub fn render_reference_images(
        &self,
        view: &wgpu::TextureView,
        depth_view: &wgpu::TextureView,
        items: &[ReferenceImageDrawItem<'_>],
    ) {
        if items.is_empty() {
            return;
        }

        let mut uniform_bind_groups = Vec::with_capacity(items.len());
        for item in items {
            let uniform = ReferenceUniform {
                model: item.model_matrix,
                opacity: item.opacity.clamp(0.0, 1.0),
                _pad: [0.0; 3],
            };
            let buf = self
                .device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("Reference Image Uniform"),
                    contents: bytemuck::bytes_of(&uniform),
                    usage: wgpu::BufferUsages::UNIFORM,
                });
            uniform_bind_groups.push(self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("Reference Image Uniform BG"),
                layout: &self.reference_pipeline.uniform_layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: buf.as_entire_binding(),
                }],
            }));
        }

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Reference Image Encoder"),
            });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Reference Image Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            pass.set_vertex_buffer(0, self.reference_pipeline.quad_vbo.slice(..));
            pass.set_index_buffer(
                self.reference_pipeline.quad_ibo.slice(..),
                wgpu::IndexFormat::Uint16,
            );

            for (idx, item) in items.iter().enumerate() {
                let pipe = if item.show_in_front {
                    &self.reference_pipeline.pipeline_xray
                } else {
                    &self.reference_pipeline.pipeline_depth
                };
                pass.set_pipeline(pipe);
                pass.set_bind_group(0, &self.camera_bind_group, &[]);
                pass.set_bind_group(1, &uniform_bind_groups[idx], &[]);
                pass.set_bind_group(2, item.texture_bind_group, &[]);
                pass.draw_indexed(0..6, 0, 0..1);
            }
        }
        self.queue.submit(std::iter::once(encoder.finish()));
    }
}
