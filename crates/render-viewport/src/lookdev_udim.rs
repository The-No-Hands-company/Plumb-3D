//! Native UDIM `texture_2d_array` render pipeline + LookDev HDRI & Bloom configuration.

use crate::shaders::build_udim_mesh_shader;

/// Built-in equirectangular-style studio lighting environments for LookDev parity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StudioHdriPreset {
    #[default]
    StudioSoftbox,
    OutdoorSun,
    DungeonTorch,
    OvercastSky,
}

impl StudioHdriPreset {
    pub const ALL: [Self; 4] = [
        Self::StudioSoftbox,
        Self::OutdoorSun,
        Self::DungeonTorch,
        Self::OvercastSky,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::StudioSoftbox => "Studio Softbox",
            Self::OutdoorSun => "Outdoor Sun",
            Self::DungeonTorch => "Dungeon Torch",
            Self::OvercastSky => "Overcast Sky",
        }
    }

    #[must_use]
    pub const fn id(self) -> u32 {
        match self {
            Self::StudioSoftbox => 0,
            Self::OutdoorSun => 1,
            Self::DungeonTorch => 2,
            Self::OvercastSky => 3,
        }
    }
}

/// LookDev environment rotation, intensity, and HDR emissive bloom configuration.
#[derive(Debug, Clone, Copy)]
pub struct LookDevEnvConfig {
    pub preset: StudioHdriPreset,
    pub rotation_deg: f32,
    pub intensity: f32,
    pub bloom_strength: f32,
    pub use_custom_hdri_tex: bool,
}

impl Default for LookDevEnvConfig {
    fn default() -> Self {
        Self {
            preset: StudioHdriPreset::StudioSoftbox,
            rotation_deg: 0.0,
            intensity: 1.0,
            bloom_strength: 0.45,
            use_custom_hdri_tex: false,
        }
    }
}

impl LookDevEnvConfig {
    /// Packs LookDev parameters into `LightsUniform::light_count.zw`.
    #[must_use]
    pub fn pack_to_light_zw(self) -> [u32; 2] {
        let deg = (self.rotation_deg.rem_euclid(360.0)).round() as u32;
        let hdri_bit = u32::from(self.use_custom_hdri_tex) << 20;
        let z = (deg & 0xFFFF) | ((self.preset.id() & 0xF) << 16) | hdri_bit;
        let bloom = (self.bloom_strength.clamp(0.0, 4.0) * 100.0).round() as u32;
        let inten = (self.intensity.clamp(0.1, 4.0) * 100.0).round() as u32;
        let w = (bloom & 0xFFFF) | ((inten & 0xFFFF) << 16);
        [z, w]
    }
}

/// Creates the `texture_2d_array<f32>` bind group layout for multi-tile UDIM PBR rendering.
#[must_use]
pub fn create_udim_texture_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    let tex_entry = |binding: u32| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            multisampled: false,
            view_dimension: wgpu::TextureViewDimension::D2Array,
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
        },
        count: None,
    };
    let samp_entry = |binding: u32| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
        count: None,
    };

    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("UDIM Texture Array Bind Group Layout"),
        entries: &[
            tex_entry(0),
            samp_entry(1),
            tex_entry(2),
            samp_entry(3),
            tex_entry(4),
            samp_entry(5),
        ],
    })
}

/// Builds the live UDIM `texture_2d_array<f32>` mesh render pipeline.
#[must_use]
pub fn create_udim_mesh_pipeline(
    device: &wgpu::Device,
    surface_format: wgpu::TextureFormat,
    camera_layout: &wgpu::BindGroupLayout,
    model_layout: &wgpu::BindGroupLayout,
    lights_layout: &wgpu::BindGroupLayout,
    udim_texture_layout: &wgpu::BindGroupLayout,
    vertex_layout: &wgpu::VertexBufferLayout,
) -> wgpu::RenderPipeline {
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("UDIM Mesh Pipeline Layout"),
        bind_group_layouts: &[camera_layout, model_layout, lights_layout, udim_texture_layout],
        push_constant_ranges: &[],
    });

    let wgsl = build_udim_mesh_shader();
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("UDIM Mesh Shader Module"),
        source: wgpu::ShaderSource::Wgsl(wgsl.into()),
    });

    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("UDIM Mesh Render Pipeline"),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: "vs_main",
            buffers: std::slice::from_ref(vertex_layout),
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: "fs_main",
            targets: &[Some(wgpu::ColorTargetState {
                format: surface_format,
                blend: Some(wgpu::BlendState::REPLACE),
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
            depth_write_enabled: true,
            depth_compare: wgpu::CompareFunction::LessEqual,
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        }),
        multisample: wgpu::MultisampleState::default(),
        multiview: None,
        cache: None,
    })
}

/// Creates a bind group for multi-tile UDIM `D2Array` PBR textures.
#[must_use]
pub fn create_udim_texture_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    albedo_array: &wgpu::TextureView,
    normal_array: &wgpu::TextureView,
    rm_array: &wgpu::TextureView,
) -> wgpu::BindGroup {
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("UDIM Array Sampler"),
        address_mode_u: wgpu::AddressMode::ClampToEdge,
        address_mode_v: wgpu::AddressMode::ClampToEdge,
        address_mode_w: wgpu::AddressMode::ClampToEdge,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::FilterMode::Nearest,
        ..Default::default()
    });

    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("UDIM PBR Array Bind Group"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(albedo_array),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(&sampler),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::TextureView(normal_array),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::Sampler(&sampler),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: wgpu::BindingResource::TextureView(rm_array),
            },
            wgpu::BindGroupEntry {
                binding: 5,
                resource: wgpu::BindingResource::Sampler(&sampler),
            },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lookdev_env_pack_should_encode_preset_rotation_bloom_and_intensity() {
        let cfg = LookDevEnvConfig {
            preset: StudioHdriPreset::DungeonTorch,
            rotation_deg: 135.0,
            intensity: 1.5,
            bloom_strength: 0.8,
            use_custom_hdri_tex: false,
        };
        let [z, w] = cfg.pack_to_light_zw();
        assert_eq!(z & 0xFFFF, 135);
        assert_eq!((z >> 16) & 0xF, 2);
        assert_eq!(w & 0xFFFF, 80);
        assert_eq!((w >> 16) & 0xFFFF, 150);
    }
}
