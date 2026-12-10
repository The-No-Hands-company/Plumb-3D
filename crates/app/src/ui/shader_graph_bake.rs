//! Bakes a procedural `ShaderNodeGraph` into PNG textures consumed by the viewport and path tracer.

use graph_engine::ShaderNodeGraph;
use std::cell::RefCell;
use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;

/// Resolution of baked shader maps.
const BAKE_SIZE: u32 = 512;

/// File locations of the maps written by [`bake_shader_graph_to_files`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShaderBakePaths {
    pub albedo: PathBuf,
    /// `None` when the graph has no Bump / NormalMap detail.
    pub normal: Option<PathBuf>,
}

/// Errors produced while baking and saving shader maps.
#[derive(Debug, thiserror::Error)]
pub enum ShaderBakeError {
    #[error("shader graph bake produced no data")]
    EmptyBake,
    #[error("failed to create bake directory: {0}")]
    CreateDir(#[from] std::io::Error),
    #[error("failed to write baked texture: {0}")]
    WriteImage(#[from] image::ImageError),
}

fn get_bake_directory() -> PathBuf {
    let base = std::env::var_os("HOME")
        .map(|h| PathBuf::from(h).join(".local/share/plumb3d"))
        .unwrap_or_else(std::env::temp_dir);
    base.join("shader_bakes")
}

/// Stable cache key for `graph` (name, nodes and links).
#[must_use]
pub fn compute_graph_cache_key(graph: &ShaderNodeGraph) -> u64 {
    let mut hasher = DefaultHasher::new();
    format!("{:?}|{:?}|{:?}", graph.nodes, graph.links, graph.output_node).hash(&mut hasher);
    hasher.finish()
}

fn load_linear_image(path: &str) -> Option<image::RgbaImage> {
    image::open(path).ok().map(|i| i.to_rgba8())
}

fn srgb_byte_to_linear(b: u8) -> f32 {
    let c = f32::from(b) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Bakes `graph` over UV space and writes `<hash>_albedo.png` (+ `<hash>_normal.png`).
///
/// Files already present for the same graph are reused.
pub fn bake_shader_graph_to_files(
    graph: &ShaderNodeGraph,
) -> Result<ShaderBakePaths, ShaderBakeError> {
    let dir = get_bake_directory();
    std::fs::create_dir_all(&dir)?;
    let key = compute_graph_cache_key(graph);
    let albedo_path = dir.join(format!("{key:016x}_albedo.png"));
    let normal_path = dir.join(format!("{key:016x}_normal.png"));
    let has_normal_file = normal_path.exists();
    if albedo_path.exists() && (has_normal_file || !graph.is_procedural()) {
        return Ok(ShaderBakePaths {
            albedo: albedo_path,
            normal: has_normal_file.then_some(normal_path),
        });
    }

    let cache: RefCell<HashMap<String, Option<image::RgbaImage>>> = RefCell::new(HashMap::new());
    let sampler = |path: &str, uv: [f32; 2]| -> [f32; 4] {
        let mut cache = cache.borrow_mut();
        let Some(img) = cache
            .entry(path.to_string())
            .or_insert_with(|| load_linear_image(path))
            .as_ref()
        else {
            return [1.0, 0.0, 1.0, 1.0];
        };
        let u = uv[0].rem_euclid(1.0);
        let v = 1.0 - uv[1].rem_euclid(1.0);
        let x = ((u * (img.width() as f32 - 1.0)).round() as u32).min(img.width() - 1);
        let y = ((v * (img.height() as f32 - 1.0)).round() as u32).min(img.height() - 1);
        let p = img.get_pixel(x, y).0;
        [
            srgb_byte_to_linear(p[0]),
            srgb_byte_to_linear(p[1]),
            srgb_byte_to_linear(p[2]),
            f32::from(p[3]) / 255.0,
        ]
    };

    let bake = graph
        .bake_uv_maps(BAKE_SIZE, &sampler)
        .ok_or(ShaderBakeError::EmptyBake)?;
    image::save_buffer(
        &albedo_path,
        &bake.albedo_rgba,
        bake.size,
        bake.size,
        image::ColorType::Rgba8,
    )?;
    let normal = if bake.has_normal_detail {
        image::save_buffer(
            &normal_path,
            &bake.normal_rgba,
            bake.size,
            bake.size,
            image::ColorType::Rgba8,
        )?;
        Some(normal_path)
    } else {
        None
    };
    Ok(ShaderBakePaths {
        albedo: albedo_path,
        normal,
    })
}
