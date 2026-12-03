//! 3D Manufacturing Format (.3mf) Exporter with multi-body & color support.
//!
//! Packages `[Content_Types].xml`, `_rels/.rels`, and `3D/3dmodel.model`
//! into a standard uncompressed (STORED) ZIP container with IEEE CRC-32 checksums.

use std::collections::HashMap;
use std::fmt::Write as _;

use crate::mesh::{Mesh, VertexKey};

fn crc32_ieee(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

fn write_zip_stored(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central_dir = Vec::new();
    let mut count = 0u16;

    for &(name, data) in entries {
        let name_bytes = name.as_bytes();
        let crc = crc32_ieee(data);
        let size = data.len() as u32;
        let offset = out.len() as u32;

        // Local file header (30 bytes + name)
        out.extend_from_slice(&0x0403_4B50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes()); // version needed
        out.extend_from_slice(&0u16.to_le_bytes()); // flags
        out.extend_from_slice(&0u16.to_le_bytes()); // method: 0 (STORED)
        out.extend_from_slice(&0u16.to_le_bytes()); // mod time
        out.extend_from_slice(&0u16.to_le_bytes()); // mod date
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // extra len
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(data);

        // Central directory header (46 bytes + name)
        central_dir.extend_from_slice(&0x0201_4B50u32.to_le_bytes());
        central_dir.extend_from_slice(&20u16.to_le_bytes());
        central_dir.extend_from_slice(&20u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&crc.to_le_bytes());
        central_dir.extend_from_slice(&size.to_le_bytes());
        central_dir.extend_from_slice(&size.to_le_bytes());
        central_dir.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u32.to_le_bytes());
        central_dir.extend_from_slice(&offset.to_le_bytes());
        central_dir.extend_from_slice(name_bytes);
        count += 1;
    }

    let cd_offset = out.len() as u32;
    let cd_size = central_dir.len() as u32;
    out.extend_from_slice(&central_dir);

    // End of central directory (22 bytes)
    out.extend_from_slice(&0x0605_4B50u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

fn color_to_hex(c: [f32; 4]) -> String {
    let r = (c[0].clamp(0.0, 1.0) * 255.0).round() as u8;
    let g = (c[1].clamp(0.0, 1.0) * 255.0).round() as u8;
    let b = (c[2].clamp(0.0, 1.0) * 255.0).round() as u8;
    let a = (c[3].clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02X}{:02X}{:02X}{:02X}", r, g, b, a)
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Exports multiple named meshes and colors into a multi-body `.3mf` archive (millimeter units).
pub fn export_scene_meshes_to_3mf(bodies: &[(String, Mesh, [f32; 4])]) -> Vec<u8> {
    let refs: Vec<(&str, &Mesh, [f32; 4])> = bodies
        .iter()
        .map(|(name, mesh, color)| (name.as_str(), mesh, *color))
        .collect();
    export_scene_mesh_refs_to_3mf(&refs)
}

fn export_scene_mesh_refs_to_3mf(bodies: &[(&str, &Mesh, [f32; 4])]) -> Vec<u8> {
    let content_types = r#"<?xml version="1.0" encoding="UTF-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="model" ContentType="application/vnd.ms-package.3dmanufacturing-3dmodel+xml"/>
</Types>"#;

    let rels = r#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Target="/3D/3dmodel.model" Id="rel0" Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"/>
</Relationships>"#;

    let mut model = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<model unit=\"millimeter\" xml:lang=\"en-US\" xmlns=\"http://schemas.microsoft.com/3dmanufacturing/core/2015/02\">\n  <resources>\n    <basematerials id=\"1\">\n",
    );

    for (name, _, color) in bodies {
        let _ = writeln!(
            model,
            "      <base name=\"{}\" displaycolor=\"{}\"/>",
            escape_xml(name),
            color_to_hex(*color)
        );
    }
    model.push_str("    </basematerials>\n");

    let mut build_items = String::new();
    for (body_idx, (name, mesh, _)) in bodies.iter().enumerate() {
        let obj_id = body_idx + 2;
        let _ = writeln!(
            model,
            "    <object id=\"{}\" name=\"{}\" type=\"model\" pid=\"1\" pindex=\"{}\">\n      <mesh>\n        <vertices>",
            obj_id,
            escape_xml(name),
            body_idx
        );
        let mut vk_map: HashMap<VertexKey, usize> = HashMap::with_capacity(mesh.vertices.len());
        for (vi, (vk, v)) in mesh.vertices.iter().enumerate() {
            vk_map.insert(vk, vi);
            let p = if v.position.is_finite() {
                v.position
            } else {
                core_math::Vec3::ZERO
            };
            let _ = writeln!(
                model,
                "          <vertex x=\"{:.5}\" y=\"{:.5}\" z=\"{:.5}\"/>",
                p.x, p.y, p.z
            );
        }
        model.push_str("        </vertices>\n        <triangles>\n");
        for (fk, _) in &mesh.faces {
            let fverts = mesh.face_vertices(fk);
            if fverts.len() < 3 {
                continue;
            }
            let Some(&i0) = vk_map.get(&fverts[0]) else {
                continue;
            };
            for w in fverts[1..].windows(2) {
                if let (Some(&i1), Some(&i2)) = (vk_map.get(&w[0]), vk_map.get(&w[1])) {
                    let _ = writeln!(
                        model,
                        "          <triangle v1=\"{}\" v2=\"{}\" v3=\"{}\"/>",
                        i0, i1, i2
                    );
                }
            }
        }
        model.push_str("        </triangles>\n      </mesh>\n    </object>\n");
        let _ = writeln!(build_items, "    <item objectid=\"{}\"/>", obj_id);
    }

    model.push_str("  </resources>\n  <build>\n");
    model.push_str(&build_items);
    model.push_str("  </build>\n</model>\n");

    write_zip_stored(&[
        ("[Content_Types].xml", content_types.as_bytes()),
        ("_rels/.rels", rels.as_bytes()),
        ("3D/3dmodel.model", model.as_bytes()),
    ])
}

impl Mesh {
    /// Exports this mesh as a `.3mf` package byte buffer (millimeter units).
    pub fn to_3mf_bytes(&self, name: &str) -> Vec<u8> {
        export_scene_mesh_refs_to_3mf(&[(name, self, [0.8, 0.82, 0.85, 1.0])])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_3mf_export_multi_body_zip_package() {
        let cube = Primitives::create_cube(10.0);
        let sphere = Primitives::create_uv_sphere(5.0, 8, 8);
        let bytes = export_scene_meshes_to_3mf(&[
            ("BodyA".into(), cube.clone(), [0.9, 0.2, 0.2, 1.0]),
            ("BodyB".into(), sphere, [0.2, 0.6, 0.9, 1.0]),
        ]);
        assert!(bytes.starts_with(b"PK\x03\x04"));
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.contains("3D/3dmodel.model"));
        assert!(text.contains("unit=\"millimeter\""));
        assert!(text.contains("BodyA") && text.contains("BodyB"));
        assert!(!cube.to_3mf_bytes("SingleCube").is_empty());
    }
}
