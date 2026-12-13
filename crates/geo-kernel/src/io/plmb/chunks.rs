//! Extension chunk helpers for embedding app-specific data inside `.plmb` containers.

use super::encode::{calculate_crc32, PLMB_MAGIC};

/// Appends or replaces a 4-byte tagged chunk inside a valid `.plmb` byte buffer,
/// updating the container chunk count and IEEE CRC32 checksum.
pub fn upsert_plmb_chunk(plmb_bytes: &[u8], tag: [u8; 4], data: &[u8]) -> Result<Vec<u8>, String> {
    if plmb_bytes.len() < 20 {
        return Err("Invalid .plmb buffer: too short".into());
    }
    if plmb_bytes[0..4] != PLMB_MAGIC {
        return Err("Invalid .plmb buffer: missing PLMB magic".into());
    }
    let payload = &plmb_bytes[16..];
    if payload.len() < 4 {
        return Err("Invalid .plmb buffer: missing chunk count".into());
    }
    let chunk_count =
        u32::from_le_bytes([payload[0], payload[1], payload[2], payload[3]]) as usize;
    let mut cursor = 4usize;
    let mut kept_chunks: Vec<([u8; 4], &[u8])> = Vec::with_capacity(chunk_count + 1);

    for _ in 0..chunk_count {
        if cursor + 8 > payload.len() {
            return Err("Corrupted .plmb chunk header".into());
        }
        let ctag = [
            payload[cursor],
            payload[cursor + 1],
            payload[cursor + 2],
            payload[cursor + 3],
        ];
        let clen = u32::from_le_bytes([
            payload[cursor + 4],
            payload[cursor + 5],
            payload[cursor + 6],
            payload[cursor + 7],
        ]) as usize;
        cursor += 8;
        if cursor + clen > payload.len() {
            return Err("Corrupted .plmb chunk payload".into());
        }
        if ctag != tag {
            kept_chunks.push((ctag, &payload[cursor..cursor + clen]));
        }
        cursor += clen;
    }
    kept_chunks.push((tag, data));

    let mut new_payload = Vec::with_capacity(payload.len() + 8 + data.len());
    new_payload.extend_from_slice(&(kept_chunks.len() as u32).to_le_bytes());
    for (ctag, cdata) in kept_chunks {
        new_payload.extend_from_slice(&ctag);
        new_payload.extend_from_slice(&(cdata.len() as u32).to_le_bytes());
        new_payload.extend_from_slice(cdata);
    }

    let crc = calculate_crc32(&new_payload);
    let mut out = Vec::with_capacity(16 + new_payload.len());
    out.extend_from_slice(&plmb_bytes[0..12]);
    out.extend_from_slice(&crc.to_le_bytes());
    out.extend_from_slice(&new_payload);
    Ok(out)
}

/// Extracts the payload bytes of the first matching 4-byte tagged chunk from a `.plmb` buffer.
#[must_use]
pub fn extract_plmb_chunk(plmb_bytes: &[u8], tag: [u8; 4]) -> Option<Vec<u8>> {
    if plmb_bytes.len() < 20 || plmb_bytes[0..4] != PLMB_MAGIC {
        return None;
    }
    let payload = &plmb_bytes[16..];
    let chunk_count =
        u32::from_le_bytes([payload[0], payload[1], payload[2], payload[3]]) as usize;
    let mut cursor = 4usize;
    for _ in 0..chunk_count {
        if cursor + 8 > payload.len() {
            return None;
        }
        let ctag = [
            payload[cursor],
            payload[cursor + 1],
            payload[cursor + 2],
            payload[cursor + 3],
        ];
        let clen = u32::from_le_bytes([
            payload[cursor + 4],
            payload[cursor + 5],
            payload[cursor + 6],
            payload[cursor + 7],
        ]) as usize;
        cursor += 8;
        if cursor + clen > payload.len() {
            return None;
        }
        if ctag == tag {
            return Some(payload[cursor..cursor + clen].to_vec());
        }
        cursor += clen;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::Mesh;
    use crate::primitives::Primitives;

    #[test]
    fn test_upsert_and_extract_plmb_chunk_should_preserve_mesh_and_round_trip() {
        let cube = Primitives::create_cube(1.0);
        let base = cube.to_plmb("ChunkTest");
        let with_chunk = upsert_plmb_chunk(&base, *b"PBRP", b"hello_painter");
        assert!(with_chunk.is_ok());
        let bytes = with_chunk.unwrap_or_default();
        assert_eq!(
            extract_plmb_chunk(&bytes, *b"PBRP").as_deref(),
            Some(b"hello_painter".as_slice())
        );
        let decoded = Mesh::from_plmb(&bytes);
        assert!(decoded.is_ok());
        // Replacing an existing chunk keeps count stable
        let replaced = upsert_plmb_chunk(&bytes, *b"PBRP", b"v2").unwrap_or_default();
        assert_eq!(
            extract_plmb_chunk(&replaced, *b"PBRP").as_deref(),
            Some(b"v2".as_slice())
        );
    }
}
