//! Cryptomatte ID Matte AOV Buffer (Psyop / OpenEXR Cryptomatte specification).
//!
//! Encodes arbitrary object and material names via deterministic MurmurHash3-32 into
//! IEEE-754 `f32` IDs (exponent-clamped to prevent NaN/Inf) and stores per-pixel
//! `(id_hash_f32, coverage)` ranks for anti-aliased compositing matte extraction.

use std::collections::HashMap;

/// Computes the standard Cryptomatte MurmurHash3-32 -> IEEE-754 `f32` ID hash for `name`.
#[must_use]
pub fn cryptomatte_id_hash(name: &str) -> f32 {
    let mut hash = murmur3_32(name.as_bytes(), 0);
    // Avoid NaN / Inf / subnormal exponents (0x00 and 0xff) by clamping exponent into [1..254].
    let mut exp = (hash >> 23) & 0xff;
    if exp == 0 || exp == 0xff {
        exp = if exp == 0 { 1 } else { 0xfe };
        hash = (hash & 0x807f_ffff) | (exp << 23);
    }
    f32::from_bits(hash)
}

fn murmur3_32(data: &[u8], seed: u32) -> u32 {
    let mut h = seed;
    let c1: u32 = 0xcc9e_2d51;
    let c2: u32 = 0x1b87_3593;
    let (chunks, rem) = data.as_chunks::<4>();
    for &chunk in chunks {
        let mut k = u32::from_le_bytes(chunk);
        k = k.wrapping_mul(c1).rotate_left(15).wrapping_mul(c2);
        h ^= k;
        h = h.rotate_left(13).wrapping_mul(5).wrapping_add(0xe654_6b64);
    }
    let mut k = 0u32;
    for (i, &b) in rem.iter().enumerate() {
        k |= u32::from(b) << (i * 8);
    }
    if !rem.is_empty() {
        k = k.wrapping_mul(c1).rotate_left(15).wrapping_mul(c2);
        h ^= k;
    }
    h ^= data.len() as u32;
    h ^= h >> 16;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2_ae35);
    h ^= h >> 16;
    h
}

/// Multi-rank Cryptomatte AOV buffer storing `(id_hash_f32, coverage)` pairs per pixel.
#[derive(Debug, Clone)]
pub struct CryptomatteBuffer {
    pub width: u32,
    pub height: u32,
    pub max_ranks: usize,
    pixels: Vec<Vec<(u32, f32)>>,
    pub manifest: HashMap<String, f32>,
}

impl CryptomatteBuffer {
    /// Allocates a Cryptomatte AOV buffer for `width x height` pixels retaining `max_ranks` IDs/pixel.
    #[must_use]
    pub fn new(width: u32, height: u32, max_ranks: usize) -> Self {
        let count = (width as usize).saturating_mul(height as usize);
        Self {
            width,
            height,
            max_ranks: max_ranks.clamp(1, 8),
            pixels: vec![Vec::new(); count],
            manifest: HashMap::new(),
        }
    }

    /// Accumulates a sample hit for `name` with normalized coverage `weight` at `(x, y)`.
    pub fn add_sample(&mut self, x: u32, y: u32, name: &str, weight: f32) {
        if x >= self.width || y >= self.height || !weight.is_finite() || weight <= 0.0 {
            return;
        }
        let id_f32 = *self
            .manifest
            .entry(name.to_string())
            .or_insert_with(|| cryptomatte_id_hash(name));
        let id_bits = id_f32.to_bits();
        let idx = y as usize * self.width as usize + x as usize;
        let bucket = &mut self.pixels[idx];
        if let Some(entry) = bucket.iter_mut().find(|(bits, _)| *bits == id_bits) {
            entry.1 += weight;
        } else {
            bucket.push((id_bits, weight));
        }
    }

    /// Extracts a normalized `[0.0, 1.0]` anti-aliased alpha matte for `target_name`.
    #[must_use]
    pub fn extract_matte(&self, target_name: &str) -> Vec<f32> {
        let target_bits = cryptomatte_id_hash(target_name).to_bits();
        self.pixels
            .iter()
            .map(|bucket| {
                let total: f32 = bucket.iter().map(|(_, w)| *w).sum();
                if total <= 1e-8 {
                    return 0.0;
                }
                let hit: f32 = bucket
                    .iter()
                    .filter(|(bits, _)| *bits == target_bits)
                    .map(|(_, w)| *w)
                    .sum();
                (hit / total).clamp(0.0, 1.0)
            })
            .collect()
    }

    /// Serializes the Cryptomatte `manifest` metadata mapping object names to hex hashes.
    #[must_use]
    pub fn manifest_json(&self) -> String {
        let mut entries: Vec<(&String, &f32)> = self.manifest.iter().collect();
        entries.sort_by(|a, b| a.0.cmp(b.0));
        let mut out = String::from("{");
        for (i, (name, id_f)) in entries.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            let escaped = name.replace('"', "\\\"");
            out.push_str(&format!("\"{}\":\"{:08x}\"", escaped, id_f.to_bits()));
        }
        out.push('}');
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cryptomatte_when_anti_aliased_edge_should_extract_fractional_matte() {
        let mut buf = CryptomatteBuffer::new(2, 2, 4);
        buf.add_sample(0, 0, "HeroMesh", 0.75);
        buf.add_sample(0, 0, "GroundPlane", 0.25);
        buf.add_sample(1, 0, "GroundPlane", 1.0);

        let hero_matte = buf.extract_matte("HeroMesh");
        assert!((hero_matte[0] - 0.75).abs() < 1e-5);
        assert!((hero_matte[1] - 0.0).abs() < 1e-5);
        assert!(buf.manifest_json().contains("HeroMesh"));
    }
}
