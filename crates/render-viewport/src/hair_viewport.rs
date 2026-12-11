/// User-visible settings for hair/fur viewport rendering.
#[derive(Debug, Clone)]
pub struct HairViewportSettings {
    pub enabled: bool,
    /// Strand density: how many strands are generated per guide curve.
    pub strands_per_guide: usize,
    /// Maximum strand length in world-space units.
    pub strand_length: f32,
    /// Number of segments per strand (resolution).
    pub segments: usize,
    /// Root colour (linear sRGB).
    pub root_color: [f32; 3],
    /// Tip colour (linear sRGB). Gradient is blended root→tip.
    pub tip_color: [f32; 3],
    /// Specular highlight exponent for Kajiya-Kay BSDF.
    pub specular_exp: f32,
    /// Curl radius in world-space units (0 = straight).
    pub curl_radius: f32,
}

impl Default for HairViewportSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            strands_per_guide: 8,
            strand_length: 0.15,
            segments: 6,
            root_color: [0.22, 0.14, 0.08],
            tip_color: [0.65, 0.48, 0.28],
            specular_exp: 80.0,
            curl_radius: 0.02,
        }
    }
}

/// Lightweight handle returned from `upload_hair_strands()`.
///
/// The vertex and index data live in ordinary wgpu buffers and are drawn with
/// the standard mesh pipeline — `GroomSystem::to_ribbon_mesh()` produces a
/// regular `Mesh` whose `RenderMesh` triangles are identical to any other
/// scene mesh.
pub struct GpuHairStrands {
    pub vertex_buffer: wgpu::Buffer,
    pub index_buffer: wgpu::Buffer,
    pub index_count: u32,
}

/// Converts a [`geo_kernel::GroomSystem`] ribbon mesh into GPU buffers.
///
/// The ribbon mesh is triangulated via `Mesh::to_render_mesh(ShadingMode::Smooth)`
/// so the existing pipeline vertex layout (`GpuVertex`) is used without a
/// dedicated hair vertex format.
///
/// Returns `None` when no strands were generated.
pub fn upload_hair_strands(
    device: &wgpu::Device,
    _queue: &wgpu::Queue,
    groom: &geo_kernel::GroomSystem,
    settings: &HairViewportSettings,
) -> Option<GpuHairStrands> {
    use geo_kernel::{GpuVertex, GroomSettings, ShadingMode};
    use wgpu::util::DeviceExt;

    let groom_settings = GroomSettings {
        strands_per_guide: settings.strands_per_guide,
        strand_segments: settings.segments,
        curl_radius: settings.curl_radius,
        base_thickness: 0.004,
        tip_taper: 0.1,
        ..Default::default()
    };
    let ribbon = groom.to_ribbon_mesh(&groom_settings);
    let render_mesh = ribbon.to_render_mesh(ShadingMode::Smooth);

    if render_mesh.vertices.is_empty() || render_mesh.indices.is_empty() {
        return None;
    }

    let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("hair_vertex"),
        contents: bytemuck::cast_slice::<GpuVertex, u8>(&render_mesh.vertices),
        usage: wgpu::BufferUsages::VERTEX,
    });
    let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("hair_index"),
        contents: bytemuck::cast_slice::<u32, u8>(&render_mesh.indices),
        usage: wgpu::BufferUsages::INDEX,
    });

    Some(GpuHairStrands {
        vertex_buffer,
        index_buffer,
        index_count: render_mesh.indices.len() as u32,
    })
}
