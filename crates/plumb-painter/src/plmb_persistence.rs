//! Native `.plmb` persistence for full non-destructive Painter sessions
//! (`UdimTileSet`, layer masks, `filters`, `anchor_name`, and `BakedMeshMaps`).

use std::collections::BTreeMap;
use std::path::Path;

use geo_kernel::io::plmb::{extract_plmb_chunk, upsert_plmb_chunk};
use geo_kernel::io::write_bytes_atomic;
use geo_kernel::uv::udim::UdimTileId;
use geo_kernel::{Mesh, PaintTexture};
use serde::{Deserialize, Serialize};

use crate::filter_stack::{LayerFilterKind, LayerFilterNode};
use crate::layer_stack::{LayerStack, PainterBlendMode, PainterLayer};
use crate::mesh_maps::BakedMeshMaps;
use crate::painter_state::PainterSession;
use crate::udim_set::UdimTileSet;

/// Four-byte `.plmb` chunk tag reserved for Plumb Painter PBR session state.
pub const PAINTER_PLMB_CHUNK_TAG: [u8; 4] = *b"PBRP";
const PAYLOAD_MAGIC: [u8; 4] = *b"PBR1";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TexBlobRef {
    width: usize,
    height: usize,
    offset: usize,
    len: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct FilterDto {
    enabled: bool,
    kind: FilterKindDto,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum FilterKindDto {
    Invert,
    Levels {
        black: f32,
        white: f32,
        gamma: f32,
    },
    Hsl {
        sat_scale: f32,
        light_offset: f32,
    },
    SoftBlur,
    Sharpen {
        amount: f32,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LayerDto {
    name: String,
    visible: bool,
    opacity: f32,
    blend_mode: u8,
    mask_enabled: bool,
    mask: Option<TexBlobRef>,
    anchor_name: String,
    filters: Vec<FilterDto>,
    albedo: TexBlobRef,
    roughness: TexBlobRef,
    metallic: TexBlobRef,
    height: TexBlobRef,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StackDto {
    width: usize,
    height: usize,
    active_index: usize,
    layers: Vec<LayerDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct BakedMapsDto {
    width: usize,
    height: usize,
    ao: TexBlobRef,
    curvature: TexBlobRef,
    world_normal: TexBlobRef,
    position: TexBlobRef,
    thickness: TexBlobRef,
    material_id: TexBlobRef,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PainterManifest {
    active_tile: u32,
    tiles: BTreeMap<u32, StackDto>,
    baked_maps: Option<BakedMapsDto>,
    #[serde(default)]
    mesh_hash: Option<u64>,
}

/// Computes a fast deterministic topology+position hash for detecting mesh edits from `plumb-modeler`.
#[must_use]
pub fn compute_mesh_topology_hash(mesh: &Mesh) -> u64 {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut h = DefaultHasher::new();
    mesh.vertex_count().hash(&mut h);
    mesh.face_count().hash(&mut h);
    for v in mesh.vertices.values().take(64) {
        v.position.x.to_bits().hash(&mut h);
        v.position.y.to_bits().hash(&mut h);
        v.position.z.to_bits().hash(&mut h);
    }
    h.finish()
}

/// Encodes `session` (synchronizing the active tile into `udim_tiles`) as a `"PBRP"` chunk payload.
pub fn encode_painter_chunk_with_mesh(
    session: &PainterSession,
    mesh_hash: Option<u64>,
) -> Result<Vec<u8>, String> {
    let mut blob = Vec::new();
    let mut tiles_dto = BTreeMap::new();

    for (&tile_id, stack) in &session.udim_tiles.tiles {
        let active_stack = if tile_id == session.udim_tiles.active_tile {
            &session.stack
        } else {
            stack
        };
        let mut layers_dto = Vec::with_capacity(active_stack.layers.len());
        for layer in &active_stack.layers {
            layers_dto.push(LayerDto {
                name: layer.name.clone(),
                visible: layer.visible,
                opacity: layer.opacity,
                blend_mode: encode_blend_mode(layer.blend_mode),
                mask_enabled: layer.mask_enabled,
                mask: layer.mask.as_ref().map(|t| push_tex(&mut blob, t)),
                anchor_name: layer.anchor_name.clone(),
                filters: layer.filters.iter().map(encode_filter).collect(),
                albedo: push_tex(&mut blob, &layer.albedo),
                roughness: push_tex(&mut blob, &layer.roughness),
                metallic: push_tex(&mut blob, &layer.metallic),
                height: push_tex(&mut blob, &layer.height),
            });
        }
        tiles_dto.insert(
            tile_id.raw(),
            StackDto {
                width: active_stack.width,
                height: active_stack.height,
                active_index: active_stack.active_index,
                layers: layers_dto,
            },
        );
    }

    let baked_maps = session.baked_maps.as_ref().map(|b| BakedMapsDto {
        width: b.width,
        height: b.height,
        ao: push_tex(&mut blob, &b.ao),
        curvature: push_tex(&mut blob, &b.curvature),
        world_normal: push_tex(&mut blob, &b.world_normal),
        position: push_tex(&mut blob, &b.position),
        thickness: push_tex(&mut blob, &b.thickness),
        material_id: push_tex(&mut blob, &b.material_id),
    });

    let manifest = PainterManifest {
        active_tile: session.udim_tiles.active_tile.raw(),
        tiles: tiles_dto,
        baked_maps,
        mesh_hash,
    };
    let manifest_bytes =
        serde_json::to_vec(&manifest).map_err(|e| format!("Painter manifest serialize: {e}"))?;

    let mut out = Vec::with_capacity(8 + manifest_bytes.len() + blob.len());
    out.extend_from_slice(&PAYLOAD_MAGIC);
    out.extend_from_slice(&(manifest_bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(&manifest_bytes);
    out.extend_from_slice(&blob);
    Ok(out)
}

/// Decodes a `"PBRP"` chunk payload back into `(UdimTileSet, Option<BakedMeshMaps>, Option<u64>)`.
pub fn decode_painter_chunk(
    bytes: &[u8],
) -> Result<(UdimTileSet, Option<BakedMeshMaps>, Option<u64>), String> {
    if bytes.len() < 8 || bytes[0..4] != PAYLOAD_MAGIC {
        return Err("Invalid PBRP chunk: bad magic or truncated header".into());
    }
    let manifest_len = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) as usize;
    if 8 + manifest_len > bytes.len() {
        return Err("Invalid PBRP chunk: truncated manifest".into());
    }
    let manifest: PainterManifest = serde_json::from_slice(&bytes[8..8 + manifest_len])
        .map_err(|e| format!("Painter manifest deserialize: {e}"))?;
    let blob = &bytes[8 + manifest_len..];

    let mut tiles = BTreeMap::new();
    for (raw_id, s_dto) in manifest.tiles {
        let tile_id =
            UdimTileId::new(raw_id).map_err(|e| format!("Invalid UDIM tile {raw_id}: {e:?}"))?;
        let mut layers = Vec::with_capacity(s_dto.layers.len());
        for l_dto in s_dto.layers {
            layers.push(PainterLayer {
                name: l_dto.name,
                visible: l_dto.visible,
                opacity: l_dto.opacity.clamp(0.0, 1.0),
                blend_mode: decode_blend_mode(l_dto.blend_mode),
                mask_enabled: l_dto.mask_enabled,
                mask: l_dto.mask.as_ref().map(|r| read_tex(blob, r)).transpose()?,
                anchor_name: l_dto.anchor_name,
                filters: l_dto.filters.into_iter().map(decode_filter).collect(),
                albedo: read_tex(blob, &l_dto.albedo)?,
                roughness: read_tex(blob, &l_dto.roughness)?,
                metallic: read_tex(blob, &l_dto.metallic)?,
                height: read_tex(blob, &l_dto.height)?,
            });
        }
        let active_index = if layers.is_empty() {
            0
        } else {
            s_dto.active_index.min(layers.len() - 1)
        };
        tiles.insert(
            tile_id,
            LayerStack {
                width: s_dto.width,
                height: s_dto.height,
                layers,
                active_index,
                revision: 1,
            },
        );
    }
    if tiles.is_empty() {
        return Err("Invalid PBRP chunk: contains zero UDIM tiles".into());
    }
    let active_tile = UdimTileId::new(manifest.active_tile)
        .ok()
        .filter(|id| tiles.contains_key(id))
        .or_else(|| tiles.keys().next().copied())
        .ok_or_else(|| "Invalid PBRP chunk: missing active tile".to_string())?;

    let baked_maps = if let Some(b) = manifest.baked_maps {
        Some(BakedMeshMaps {
            width: b.width,
            height: b.height,
            ao: read_tex(blob, &b.ao)?,
            curvature: read_tex(blob, &b.curvature)?,
            world_normal: read_tex(blob, &b.world_normal)?,
            position: read_tex(blob, &b.position)?,
            thickness: read_tex(blob, &b.thickness)?,
            material_id: read_tex(blob, &b.material_id)?,
        })
    } else {
        None
    };

    Ok((UdimTileSet { active_tile, tiles }, baked_maps, manifest.mesh_hash))
}

/// Saves `mesh` together with the full Painter session natively inside a `.plmb` file.
pub fn save_session_to_plmb(
    mesh: &Mesh,
    model_name: &str,
    session: &PainterSession,
    path: &Path,
) -> Result<(), String> {
    let base_plmb = mesh.to_plmb(model_name);
    let m_hash = compute_mesh_topology_hash(mesh);
    let chunk = encode_painter_chunk_with_mesh(session, Some(m_hash))?;
    let combined = upsert_plmb_chunk(&base_plmb, PAINTER_PLMB_CHUNK_TAG, &chunk)?;
    write_bytes_atomic(path, &combined).map_err(|e| format!("Write .plmb failed: {e}"))
}

/// Loads a `.plmb` file and extracts its embedded Painter session + `mesh_changed` flag.
pub fn load_session_from_plmb(
    path: &Path,
) -> Result<(Mesh, String, Option<(UdimTileSet, Option<BakedMeshMaps>, bool)>), String> {
    let bytes = std::fs::read(path).map_err(|e| format!("Read .plmb failed: {e}"))?;
    let (mesh, meta) = Mesh::from_plmb(&bytes)?;
    let current_hash = compute_mesh_topology_hash(&mesh);
    let painter_data = match extract_plmb_chunk(&bytes, PAINTER_PLMB_CHUNK_TAG) {
        Some(chunk) => {
            let (udims, baked, saved_hash) = decode_painter_chunk(&chunk)?;
            let changed = saved_hash.is_some_and(|h| h != current_hash);
            Some((udims, baked, changed))
        }
        None => None,
    };
    Ok((mesh, meta.model_name, painter_data))
}

fn push_tex(blob: &mut Vec<u8>, tex: &PaintTexture) -> TexBlobRef {
    let offset = blob.len();
    let encoded = rle_encode_rgba(&tex.data);
    let len = encoded.len();
    blob.extend_from_slice(&encoded);
    TexBlobRef {
        width: tex.width,
        height: tex.height,
        offset,
        len,
    }
}

fn read_tex(blob: &[u8], r: &TexBlobRef) -> Result<PaintTexture, String> {
    if r.offset + r.len > blob.len() {
        return Err("Invalid PBRP chunk: texture blob out of bounds".into());
    }
    let expected = r
        .width
        .checked_mul(r.height)
        .ok_or_else(|| "Invalid texture dimensions".to_string())?;
    let data = rle_decode_rgba(&blob[r.offset..r.offset + r.len], expected)?;
    Ok(PaintTexture {
        width: r.width,
        height: r.height,
        data,
    })
}

fn rle_encode_rgba(pixels: &[[u8; 4]]) -> Vec<u8> {
    let mut out = Vec::with_capacity(pixels.len().min(65_536));
    let mut i = 0usize;
    while i < pixels.len() {
        let px = pixels[i];
        let mut run = 1u16;
        while i + (run as usize) < pixels.len()
            && run < u16::MAX
            && pixels[i + (run as usize)] == px
        {
            run += 1;
        }
        out.extend_from_slice(&run.to_le_bytes());
        out.extend_from_slice(&px);
        i += run as usize;
    }
    out
}

fn rle_decode_rgba(bytes: &[u8], expected_pixels: usize) -> Result<Vec<[u8; 4]>, String> {
    if !bytes.len().is_multiple_of(6) {
        return Err("Invalid RLE texture payload length".into());
    }
    let mut out = Vec::with_capacity(expected_pixels);
    for chunk in bytes.as_chunks::<6>().0 {
        let run = u16::from_le_bytes([chunk[0], chunk[1]]) as usize;
        let px = [chunk[2], chunk[3], chunk[4], chunk[5]];
        if out.len() + run > expected_pixels {
            return Err("Invalid RLE texture: exceeds expected pixel count".into());
        }
        out.resize(out.len() + run, px);
    }
    if out.len() != expected_pixels {
        return Err("Invalid RLE texture: pixel count mismatch".into());
    }
    Ok(out)
}

fn encode_blend_mode(mode: PainterBlendMode) -> u8 {
    match mode {
        PainterBlendMode::Normal => 0,
        PainterBlendMode::Multiply => 1,
        PainterBlendMode::Add => 2,
        PainterBlendMode::Screen => 3,
        PainterBlendMode::Overlay => 4,
    }
}

fn decode_blend_mode(code: u8) -> PainterBlendMode {
    match code {
        1 => PainterBlendMode::Multiply,
        2 => PainterBlendMode::Add,
        3 => PainterBlendMode::Screen,
        4 => PainterBlendMode::Overlay,
        _ => PainterBlendMode::Normal,
    }
}

fn encode_filter(node: &LayerFilterNode) -> FilterDto {
    let kind = match node.kind {
        LayerFilterKind::Invert => FilterKindDto::Invert,
        LayerFilterKind::Levels {
            black,
            white,
            gamma,
        } => FilterKindDto::Levels {
            black,
            white,
            gamma,
        },
        LayerFilterKind::Hsl {
            sat_scale,
            light_offset,
        } => FilterKindDto::Hsl {
            sat_scale,
            light_offset,
        },
        LayerFilterKind::SoftBlur => FilterKindDto::SoftBlur,
        LayerFilterKind::Sharpen { amount } => FilterKindDto::Sharpen { amount },
    };
    FilterDto {
        enabled: node.enabled,
        kind,
    }
}

fn decode_filter(dto: FilterDto) -> LayerFilterNode {
    let kind = match dto.kind {
        FilterKindDto::Invert => LayerFilterKind::Invert,
        FilterKindDto::Levels {
            black,
            white,
            gamma,
        } => LayerFilterKind::Levels {
            black,
            white,
            gamma,
        },
        FilterKindDto::Hsl {
            sat_scale,
            light_offset,
        } => LayerFilterKind::Hsl {
            sat_scale,
            light_offset,
        },
        FilterKindDto::SoftBlur => LayerFilterKind::SoftBlur,
        FilterKindDto::Sharpen { amount } => LayerFilterKind::Sharpen { amount },
    };
    LayerFilterNode {
        enabled: dto.enabled,
        kind,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filter_stack::LayerFilterNode;
    use geo_kernel::primitives::create_cube;

    #[test]
    fn test_encode_decode_painter_chunk_should_preserve_layers_filters_and_anchor() {
        let mut session = PainterSession::default();
        session.stack = LayerStack::new(32, 32);
        session.udim_tiles = UdimTileSet::new(32, 32);
        if let Some(layer) = session.stack.active_layer_mut() {
            layer.anchor_name = "rivets".to_string();
            layer.enable_mask(180);
            layer.filters.push(LayerFilterNode {
                enabled: true,
                kind: LayerFilterKind::Invert,
            });
        }
        let cube = create_cube(1.0);
        let base = cube.to_plmb("Crate");
        let encoded = encode_painter_chunk_with_mesh(&session, Some(42));
        assert!(encoded.is_ok());
        let combined = upsert_plmb_chunk(
            &base,
            PAINTER_PLMB_CHUNK_TAG,
            &encoded.unwrap_or_default(),
        );
        assert!(combined.is_ok());
        let extracted = extract_plmb_chunk(&combined.unwrap_or_default(), PAINTER_PLMB_CHUNK_TAG);
        assert!(extracted.is_some());
        let decoded = decode_painter_chunk(&extracted.unwrap_or_default());
        assert!(decoded.is_ok());
        let (udims, _, mhash) = decoded.unwrap_or_else(|_| (UdimTileSet::new(1, 1), None, None));
        assert_eq!(mhash, Some(42));
        let stack = udims.tiles.get(&udims.active_tile);
        let layer = stack.and_then(|s| s.layers.first());
        assert_eq!(layer.map(|l| l.anchor_name.as_str()), Some("rivets"));
        assert!(layer.and_then(|l| l.mask.as_ref()).is_some());
        assert_eq!(layer.map(|l| l.filters.len()), Some(1));
    }
}
