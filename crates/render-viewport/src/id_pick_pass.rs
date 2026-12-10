use crate::floating_origin::FloatingOriginScratch;
use crate::id_pick::{decode_pick_pixel_r32uint, PickTargetId, ID_PICK_WGSL};
use crate::pipeline;
use crate::types::MeshDrawCall;
use bytemuck::{Pod, Zeroable};
use core_math::{Mat4, Vec3};

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct PickUniforms {
    view_proj: [f32; 16],
    model: [f32; 16],
    target_id: u32,
    _pad0: u32,
    _pad1: u32,
    _pad2: u32,
}

/// Cached offscreen `R32Uint` + `Depth32Float` render targets and 1-pixel readback buffer.
struct IdPickTargets {
    width: u32,
    height: u32,
    color_tex: wgpu::Texture,
    color_view: wgpu::TextureView,
    _depth_tex: wgpu::Texture,
    depth_view: wgpu::TextureView,
    readback_buf: wgpu::Buffer,
}

/// GPU `R32Uint` offscreen picking pipeline wired to [`ID_PICK_WGSL`].
pub struct IdPickPass {
    pipeline: wgpu::RenderPipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    uniform_pool: Vec<(wgpu::Buffer, wgpu::BindGroup)>,
    targets: Option<IdPickTargets>,
}

impl IdPickPass {
    /// Creates a new offscreen ID-picking pipeline using [`ID_PICK_WGSL`].
    #[must_use]
    pub fn new(device: &wgpu::Device) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ID Pick Shader"),
            source: wgpu::ShaderSource::Wgsl(ID_PICK_WGSL.into()),
        });

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ID Pick Bind Group Layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ID Pick Pipeline Layout"),
            bind_group_layouts: &[&bind_group_layout],
            push_constant_ranges: &[],
        });

        let vertex_layout = pipeline::create_vertex_layout();
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("ID Pick Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: "vs_main",
                buffers: &[vertex_layout],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: "fs_main",
                targets: &[Some(wgpu::ColorTargetState {
                    format: wgpu::TextureFormat::R32Uint,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                cull_mode: Some(wgpu::Face::Back),
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        Self {
            pipeline,
            bind_group_layout,
            uniform_pool: Vec::new(),
            targets: None,
        }
    }

    /// Renders `(PickTargetId, &MeshDrawCall)` pairs into an `R32Uint` target texture view.
    pub fn render(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        target_view: &wgpu::TextureView,
        depth_view: &wgpu::TextureView,
        view_proj: Mat4,
        items: &[(PickTargetId, &MeshDrawCall)],
    ) {
        while self.uniform_pool.len() < items.len() {
            let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("ID Pick Uniform Buffer"),
                size: std::mem::size_of::<PickUniforms>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("ID Pick Bind Group"),
                layout: &self.bind_group_layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: buffer.as_entire_binding(),
                }],
            });
            self.uniform_pool.push((buffer, bind_group));
        }

        let vp = view_proj.to_cols_array();
        for (idx, (id, call)) in items.iter().enumerate() {
            let u = PickUniforms {
                view_proj: vp,
                model: call.model_matrix.to_cols_array(),
                target_id: id.raw(),
                _pad0: 0,
                _pad1: 0,
                _pad2: 0,
            };
            queue.write_buffer(&self.uniform_pool[idx].0, 0, bytemuck::bytes_of(&u));
        }

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("ID Pick Encoder"),
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("ID Pick Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                occlusion_query_set: None,
                timestamp_writes: None,
            });
            pass.set_pipeline(&self.pipeline);
            for (idx, (_, call)) in items.iter().enumerate() {
                pass.set_bind_group(0, &self.uniform_pool[idx].1, &[]);
                pass.set_vertex_buffer(0, call.mesh.vertex_buffer.slice(..));
                pass.set_index_buffer(call.mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..call.mesh.index_count, 0, 0..1);
            }
        }
        queue.submit(std::iter::once(encoder.finish()));
    }

    /// Decodes a picked target ID from a mapped `R32Uint` readback buffer.
    #[must_use]
    pub fn decode_pixel(
        bytes: &[u8],
        width: u32,
        height: u32,
        padded_bytes_per_row: u32,
        x: u32,
        y: u32,
    ) -> Option<PickTargetId> {
        decode_pick_pixel_r32uint(bytes, width, height, padded_bytes_per_row, x, y)
    }

    fn ensure_targets(&mut self, device: &wgpu::Device, width: u32, height: u32) -> &IdPickTargets {
        let needs_recreate = self
            .targets
            .as_ref()
            .is_none_or(|t| t.width != width || t.height != height);
        if needs_recreate {
            let size = wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            };
            let color_tex = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("ID Pick Color Target"),
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::R32Uint,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
            });
            let color_view = color_tex.create_view(&wgpu::TextureViewDescriptor::default());
            let depth_tex = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("ID Pick Depth Target"),
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Depth32Float,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            });
            let depth_view = depth_tex.create_view(&wgpu::TextureViewDescriptor::default());
            let readback_buf = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("ID Pick Readback Buffer"),
                size: wgpu::COPY_BYTES_PER_ROW_ALIGNMENT as u64,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            self.targets = Some(IdPickTargets {
                width,
                height,
                color_tex,
                color_view,
                _depth_tex: depth_tex,
                depth_view,
                readback_buf,
            });
        }
        self.targets
            .as_ref()
            .unwrap_or_else(|| unreachable!("targets initialized above"))
    }

    /// Renders `items` into the cached `R32Uint` target and reads back the single pixel `(x, y)`.
    pub fn pick_at(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        width: u32,
        height: u32,
        x: u32,
        y: u32,
        view_proj: Mat4,
        items: &[(PickTargetId, &MeshDrawCall)],
    ) -> Option<PickTargetId> {
        if width == 0 || height == 0 || x >= width || y >= height || items.is_empty() {
            return None;
        }
        self.ensure_targets(device, width, height);
        while self.uniform_pool.len() < items.len() {
            let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("ID Pick Uniform Buffer"),
                size: std::mem::size_of::<PickUniforms>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("ID Pick Bind Group"),
                layout: &self.bind_group_layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: buffer.as_entire_binding(),
                }],
            });
            self.uniform_pool.push((buffer, bind_group));
        }

        let vp = view_proj.to_cols_array();
        for (idx, (id, call)) in items.iter().enumerate() {
            let u = PickUniforms {
                view_proj: vp,
                model: call.model_matrix.to_cols_array(),
                target_id: id.raw(),
                _pad0: 0,
                _pad1: 0,
                _pad2: 0,
            };
            queue.write_buffer(&self.uniform_pool[idx].0, 0, bytemuck::bytes_of(&u));
        }

        let t = self.targets.as_ref()?;
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("ID Pick Encoder"),
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("ID Pick Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &t.color_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &t.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                occlusion_query_set: None,
                timestamp_writes: None,
            });
            pass.set_pipeline(&self.pipeline);
            for (idx, (_, call)) in items.iter().enumerate() {
                pass.set_bind_group(0, &self.uniform_pool[idx].1, &[]);
                pass.set_vertex_buffer(0, call.mesh.vertex_buffer.slice(..));
                pass.set_index_buffer(call.mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..call.mesh.index_count, 0, 0..1);
            }
        }
        encoder.copy_texture_to_buffer(
            wgpu::ImageCopyTexture {
                texture: &t.color_tex,
                mip_level: 0,
                origin: wgpu::Origin3d { x, y, z: 0 },
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::ImageCopyBuffer {
                buffer: &t.readback_buf,
                layout: wgpu::ImageDataLayout {
                    offset: 0,
                    bytes_per_row: Some(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT),
                    rows_per_image: Some(1),
                },
            },
            wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
        );
        queue.submit(std::iter::once(encoder.finish()));

        let slice = t.readback_buf.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |res| {
            let _ = tx.send(res);
        });
        device.poll(wgpu::Maintain::Wait);
        if rx.recv().ok()?.is_err() {
            return None;
        }
        let picked = {
            let data = slice.get_mapped_range();
            decode_pick_pixel_r32uint(&data, 1, 1, wgpu::COPY_BYTES_PER_ROW_ALIGNMENT, 0, 0)
        };
        t.readback_buf.unmap();
        picked
    }
}

/// Computes camera-relative `f32` model translations from double-precision world origins
/// using [`FloatingOriginScratch`] to prevent jitter at large world coordinates.
#[must_use]
pub fn compute_camera_relative_origins<'a>(
    scratch: &'a mut FloatingOriginScratch,
    camera_world_origin: [f64; 3],
    object_world_origins: &[[f64; 3]],
) -> &'a [Vec3] {
    scratch.prepare_camera_relative(object_world_origins, camera_world_origin)
}
