use bytemuck::{Pod, Zeroable};
use core_math::Vec3;
use geo_kernel::GaussianCloud;
use wgpu::util::DeviceExt;

/// Per-instance GPU data for a 3D Gaussian Splat
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct GpuGaussianInstance {
    pub position_opacity: [f32; 4], // x, y, z, opacity
    pub color_scale: [f32; 4],      // r, g, b, scale_multiplier
    pub cov3d_0: [f32; 4],          // cov_xx, cov_xy, cov_xz, 0.0
    pub cov3d_1: [f32; 4],          // cov_yy, cov_yz, cov_zz, 0.0
}

/// Uniform parameters for the Gaussian Splat rasterization pass
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct GaussianParamsUniform {
    pub viewport_size: [f32; 2],
    pub focal_length: [f32; 2],
    pub splat_scale: f32,
    pub opacity_scale: f32,
    pub pad: [f32; 2],
}

impl Default for GaussianParamsUniform {
    fn default() -> Self {
        Self {
            viewport_size: [1920.0, 1080.0],
            focal_length: [1000.0, 1000.0],
            splat_scale: 1.0,
            opacity_scale: 1.0,
            pad: [0.0; 2],
        }
    }
}

/// GPU-resident representation of a 3D Gaussian Cloud
pub struct GpuGaussianCloud {
    pub instance_buffer: wgpu::Buffer,
    pub splat_count: u32,
    pub cloud: GaussianCloud,
}

impl GpuGaussianCloud {
    pub fn new(device: &wgpu::Device, cloud: GaussianCloud) -> Self {
        let instances = Self::build_instances(&cloud);
        let buffer_size = (instances.len() * std::mem::size_of::<GpuGaussianInstance>()).max(64);
        let instance_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Gaussian Cloud Instance Buffer"),
            size: buffer_size as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        Self {
            instance_buffer,
            splat_count: cloud.splats.len() as u32,
            cloud,
        }
    }

    pub fn upload(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        let instances = Self::build_instances(&self.cloud);
        self.splat_count = instances.len() as u32;
        let required_bytes = (instances.len() * std::mem::size_of::<GpuGaussianInstance>()) as u64;

        if self.instance_buffer.size() < required_bytes.max(64) {
            self.instance_buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Gaussian Cloud Instance Buffer Resized"),
                size: required_bytes.max(64),
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }

        if !instances.is_empty() {
            queue.write_buffer(&self.instance_buffer, 0, bytemuck::cast_slice(&instances));
        }
    }

    pub fn sort_and_upload(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        camera_pos: Vec3,
        camera_dir: Vec3,
    ) {
        self.cloud.sort_by_depth(camera_pos, camera_dir);
        self.upload(device, queue);
    }

    fn build_instances(cloud: &GaussianCloud) -> Vec<GpuGaussianInstance> {
        let mut instances = Vec::with_capacity(cloud.splats.len());
        for s in &cloud.splats {
            let cov = s.compute_covariance_3d();
            instances.push(GpuGaussianInstance {
                position_opacity: [s.position.x, s.position.y, s.position.z, s.opacity],
                color_scale: [s.color[0], s.color[1], s.color[2], 1.0],
                cov3d_0: [cov[0], cov[1], cov[2], 0.0],
                cov3d_1: [cov[3], cov[4], cov[5], 0.0],
            });
        }
        instances
    }
}

/// Pipeline managing billboard rendering and depth-testing for 3D Gaussian Splats
pub struct GaussianPipeline {
    pub pipeline: wgpu::RenderPipeline,
    pub quad_vertex_buffer: wgpu::Buffer,
    pub quad_index_buffer: wgpu::Buffer,
    pub params_buffer: wgpu::Buffer,
    pub params_bind_group: wgpu::BindGroup,
}

impl GaussianPipeline {
    pub fn new(
        device: &wgpu::Device,
        surface_format: wgpu::TextureFormat,
        camera_layout: &wgpu::BindGroupLayout,
    ) -> Self {
        // Quad vertex positions [-2.0, +2.0]
        let quad_vertices: [[f32; 2]; 4] = [
            [-2.0, -2.0],
            [2.0, -2.0],
            [2.0, 2.0],
            [-2.0, 2.0],
        ];

        let quad_indices: [u32; 6] = [0, 1, 2, 0, 2, 3];

        let quad_vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Gaussian Quad Vertex Buffer"),
            contents: bytemuck::cast_slice(&quad_vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });

        let quad_index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Gaussian Quad Index Buffer"),
            contents: bytemuck::cast_slice(&quad_indices),
            usage: wgpu::BufferUsages::INDEX,
        });

        let params_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Gaussian Params Bind Group Layout"),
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

        let params_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Gaussian Params Uniform Buffer"),
            size: std::mem::size_of::<GaussianParamsUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let params_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Gaussian Params Bind Group"),
            layout: &params_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: params_buffer.as_entire_binding(),
            }],
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Gaussian Pipeline Layout"),
            bind_group_layouts: &[camera_layout, &params_layout],
            push_constant_ranges: &[],
        });

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Gaussian Splat Shader Module"),
            source: wgpu::ShaderSource::Wgsl(
                crate::shaders::GAUSSIAN_SPLAT_SHADER.into(),
            ),
        });

        let quad_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<[f32; 2]>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x2,
                offset: 0,
                shader_location: 0,
            }],
        };

        let instance_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<GpuGaussianInstance>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &[
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x4,
                    offset: 0,
                    shader_location: 1,
                },
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x4,
                    offset: 16,
                    shader_location: 2,
                },
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x4,
                    offset: 32,
                    shader_location: 3,
                },
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x4,
                    offset: 48,
                    shader_location: 4,
                },
            ],
        };

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Gaussian Splat Render Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: "vs_main",
                buffers: &[quad_layout, instance_layout],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: "fs_main",
                targets: &[Some(wgpu::ColorTargetState {
                    format: surface_format,
                    blend: Some(wgpu::BlendState {
                        color: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::SrcAlpha,
                            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                            operation: wgpu::BlendOperation::Add,
                        },
                        alpha: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::One,
                            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                            operation: wgpu::BlendOperation::Add,
                        },
                    }),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: false,
                depth_compare: wgpu::CompareFunction::LessEqual,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        Self {
            pipeline,
            quad_vertex_buffer,
            quad_index_buffer,
            params_buffer,
            params_bind_group,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_math::vec3;
    use geo_kernel::GaussianSplat;

    #[test]
    fn test_gaussian_instance_size_and_alignment() {
        assert_eq!(std::mem::size_of::<GpuGaussianInstance>(), 64);
        assert_eq!(std::mem::align_of::<GpuGaussianInstance>(), 4);
    }

    #[test]
    fn test_gaussian_params_uniform_default() {
        let params = GaussianParamsUniform::default();
        assert_eq!(params.viewport_size, [1920.0, 1080.0]);
        assert_eq!(params.splat_scale, 1.0);
        assert_eq!(params.opacity_scale, 1.0);
    }

    #[test]
    fn test_gpu_gaussian_cloud_build_instances() {
        let mut cloud = GaussianCloud::new();
        cloud.splats.push(GaussianSplat {
            position: vec3(1.0, 2.0, 3.0),
            scale: vec3(0.1, 0.1, 0.1),
            rotation: [1.0, 0.0, 0.0, 0.0],
            opacity: 0.9,
            color: [0.8, 0.7, 0.6],
        });

        let instances = GpuGaussianCloud::build_instances(&cloud);
        assert_eq!(instances.len(), 1);
        assert_eq!(instances[0].position_opacity[0], 1.0);
        assert_eq!(instances[0].position_opacity[1], 2.0);
        assert_eq!(instances[0].position_opacity[2], 3.0);
        assert_eq!(instances[0].position_opacity[3], 0.9);
        assert_eq!(instances[0].color_scale[0], 0.8);
    }
}
