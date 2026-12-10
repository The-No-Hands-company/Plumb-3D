use crate::mesh::{Mesh, VertexKey};
use std::collections::HashMap;

/// Plumb 3D native binary file magic identifier ("PLMB").
pub const PLMB_MAGIC: [u8; 4] = *b"PLMB";

/// Current Plumb 3D file format semantic version (1.0.0).
pub const PLMB_VERSION_MAJOR: u16 = 1;
pub const PLMB_VERSION_MINOR: u16 = 0;
pub const PLMB_VERSION_PATCH: u16 = 0;

/// Semantic version embedded in every .plmb file container.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlmbVersion {
    pub major: u16,
    pub minor: u16,
    pub patch: u16,
}

impl PlmbVersion {
    pub const CURRENT: Self = Self {
        major: PLMB_VERSION_MAJOR,
        minor: PLMB_VERSION_MINOR,
        patch: PLMB_VERSION_PATCH,
    };

    pub fn is_compatible_with(&self, target: &PlmbVersion) -> bool {
        // Semantic versioning: same major version guarantees backward compatibility
        self.major == target.major && self.minor <= target.minor
    }
}

impl std::fmt::Display for PlmbVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// Metadata stored in the .plmb project file container.
#[derive(Debug, Clone, PartialEq)]
pub struct PlmbMetadata {
    pub version: PlmbVersion,
    pub model_name: String,
    pub generator: String,
    pub units: String,
    pub vertex_count: u32,
    pub face_count: u32,
}

impl Default for PlmbMetadata {
    fn default() -> Self {
        Self {
            version: PlmbVersion::CURRENT,
            model_name: "PlumbModel".into(),
            generator: "Plumb 3D (Clean-Room Rust DCC)".into(),
            units: "meters".into(),
            vertex_count: 0,
            face_count: 0,
        }
    }
}

/// Standard IEEE 802.3 CRC32 checksum calculator for binary corruption protection.
pub fn calculate_crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFF_u32;
    for &byte in bytes {
        crc ^= byte as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

impl Mesh {
    /// Serializes this mesh and its attributes into the Plumb 3D `.plmb` chunked binary format.
    pub fn to_plmb(&self, model_name: &str) -> Vec<u8> {
        let mut chunks: Vec<([u8; 4], Vec<u8>)> = Vec::new();

        // ---------------------------------------------------------
        // Chunk 1: b"META" (JSON-like metadata header)
        // ---------------------------------------------------------
        let mut meta_bytes = Vec::new();
        let name_bytes = model_name.as_bytes();
        meta_bytes.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        meta_bytes.extend_from_slice(name_bytes);
        chunks.push((*b"META", meta_bytes));

        // ---------------------------------------------------------
        // Chunk 2: b"GEOM" (Geometry - Vertices, UVs, and Faces)
        // ---------------------------------------------------------
        let mut geom_bytes = Vec::new();
        let mut vert_map: HashMap<VertexKey, u32> = HashMap::new();
        let v_count = self.vertices.len() as u32;
        geom_bytes.extend_from_slice(&v_count.to_le_bytes());

        let mut idx = 0u32;
        for (vk, v) in &self.vertices {
            vert_map.insert(vk, idx);
            geom_bytes.extend_from_slice(&v.position.x.to_le_bytes());
            geom_bytes.extend_from_slice(&v.position.y.to_le_bytes());
            geom_bytes.extend_from_slice(&v.position.z.to_le_bytes());
            geom_bytes.extend_from_slice(&v.normal.x.to_le_bytes());
            geom_bytes.extend_from_slice(&v.normal.y.to_le_bytes());
            geom_bytes.extend_from_slice(&v.normal.z.to_le_bytes());
            geom_bytes.extend_from_slice(&v.uv.x.to_le_bytes());
            geom_bytes.extend_from_slice(&v.uv.y.to_le_bytes());
            idx += 1;
        }

        let f_count = self.faces.len() as u32;
        geom_bytes.extend_from_slice(&f_count.to_le_bytes());

        for (fk, face) in &self.faces {
            let v_keys = self.face_vertices(fk);
            geom_bytes.extend_from_slice(&(v_keys.len() as u32).to_le_bytes());
            for vk in v_keys {
                let v_idx = vert_map[&vk];
                geom_bytes.extend_from_slice(&v_idx.to_le_bytes());
            }
            geom_bytes.extend_from_slice(&face.material_id.to_le_bytes());
        }
        chunks.push((*b"GEOM", geom_bytes));

        // ---------------------------------------------------------
        // Chunk 3: b"SEAM" (UV Seam Edges)
        // ---------------------------------------------------------
        let seam_edges: Vec<_> = self.edges.values().filter(|e| e.is_seam).collect();
        if !seam_edges.is_empty() {
            let mut seam_bytes = Vec::new();
            seam_bytes.extend_from_slice(&(seam_edges.len() as u32).to_le_bytes());
            for edge in seam_edges {
                let he = &self.half_edges[edge.half_edge];
                let idx0 = vert_map[&he.origin];
                let idx1 = vert_map[&he.target];
                seam_bytes.extend_from_slice(&idx0.to_le_bytes());
                seam_bytes.extend_from_slice(&idx1.to_le_bytes());
            }
            chunks.push((*b"SEAM", seam_bytes));
        }

        // ---------------------------------------------------------
        // Chunk 4: b"CREA" (Creased & Sharp Edges)
        // ---------------------------------------------------------
        let creased_edges: Vec<_> = self
            .edges
            .values()
            .filter(|e| e.crease_weight > 0.0 || e.is_sharp)
            .collect();
        if !creased_edges.is_empty() {
            let mut crea_bytes = Vec::new();
            crea_bytes.extend_from_slice(&(creased_edges.len() as u32).to_le_bytes());
            for edge in creased_edges {
                let he = &self.half_edges[edge.half_edge];
                let idx0 = vert_map[&he.origin];
                let idx1 = vert_map[&he.target];
                crea_bytes.extend_from_slice(&idx0.to_le_bytes());
                crea_bytes.extend_from_slice(&idx1.to_le_bytes());
                crea_bytes.extend_from_slice(&edge.crease_weight.to_le_bytes());
                crea_bytes.push(if edge.is_sharp { 1 } else { 0 });
            }
            chunks.push((*b"CREA", crea_bytes));
        }

        // ---------------------------------------------------------
        // Chunk 5: b"VGRP" (Vertex Weight Groups)
        // ---------------------------------------------------------
        if !self.vertex_groups.is_empty() {
            let mut vgrp_bytes = Vec::new();
            vgrp_bytes.extend_from_slice(&(self.vertex_groups.len() as u32).to_le_bytes());
            for vg in &self.vertex_groups {
                let g_name = vg.name.as_bytes();
                vgrp_bytes.extend_from_slice(&(g_name.len() as u16).to_le_bytes());
                vgrp_bytes.extend_from_slice(g_name);

                let weights: Vec<_> = vg
                    .weights
                    .iter()
                    .filter_map(|(&vk, &w)| vert_map.get(&vk).map(|&i| (i, w)))
                    .collect();

                vgrp_bytes.extend_from_slice(&(weights.len() as u32).to_le_bytes());
                for (v_idx, w) in weights {
                    vgrp_bytes.extend_from_slice(&v_idx.to_le_bytes());
                    vgrp_bytes.extend_from_slice(&w.to_le_bytes());
                }
            }
            chunks.push((*b"VGRP", vgrp_bytes));
        }

        // ---------------------------------------------------------
        // Container Assembly & CRC32 Checksum
        // ---------------------------------------------------------
        let mut payload = Vec::new();
        payload.extend_from_slice(&(chunks.len() as u32).to_le_bytes());

        for (tag, data) in &chunks {
            payload.extend_from_slice(tag);
            payload.extend_from_slice(&(data.len() as u32).to_le_bytes());
            payload.extend_from_slice(data);
        }

        let checksum = calculate_crc32(&payload);

        let mut out = Vec::with_capacity(20 + payload.len());
        out.extend_from_slice(&PLMB_MAGIC);
        out.extend_from_slice(&PLMB_VERSION_MAJOR.to_le_bytes());
        out.extend_from_slice(&PLMB_VERSION_MINOR.to_le_bytes());
        out.extend_from_slice(&PLMB_VERSION_PATCH.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // flags (reserved for zstd compression)
        out.extend_from_slice(&checksum.to_le_bytes());
        out.extend_from_slice(&payload);

        out
    }
}
