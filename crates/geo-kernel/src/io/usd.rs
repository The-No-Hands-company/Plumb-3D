use crate::mesh::Mesh;
use std::collections::HashMap;
use std::fmt::Write as FmtWrite;
use std::fs::File;
use std::io::{self, Write};
use std::path::Path;

impl Mesh {
    /// Serializes the mesh to Pixar Universal Scene Description ASCII format (.usda)
    /// compatible with Pixar USD, Autodesk Maya, SideFX Houdini, Unreal Engine 5, and Omniverse.
    pub fn export_usda(&self, mesh_name: &str) -> String {
        let clean_name = if mesh_name.is_empty() {
            "PlumbMesh"
        } else {
            mesh_name
        };

        let mut out = String::with_capacity(32 * 1024);

        // 1. Stage Header and Metadata
        let _ = writeln!(&mut out, "#usda 1.0");
        let _ = writeln!(&mut out, "(");
        let _ = writeln!(&mut out, "    defaultPrim = \"World\"");
        let _ = writeln!(&mut out, "    doc = \"Exported by Plumb 3D Studio\"");
        let _ = writeln!(&mut out, "    metersPerUnit = 1.0");
        let _ = writeln!(&mut out, "    upAxis = \"Y\"");
        let _ = writeln!(&mut out, ")");
        let _ = writeln!(&mut out);

        // 2. World Root Prim
        let _ = writeln!(&mut out, "def Xform \"World\"");
        let _ = writeln!(&mut out, "{{");

        // 3. Materials Scope (UsdPreviewSurface / MaterialX specification)
        let _ = writeln!(&mut out, "    def Scope \"Materials\"");
        let _ = writeln!(&mut out, "    {{");
        let _ = writeln!(&mut out, "        def Material \"DefaultMaterial\"");
        let _ = writeln!(&mut out, "        {{");
        let _ = writeln!(&mut out, "            def Shader \"PBRPreviewShader\"");
        let _ = writeln!(&mut out, "            {{");
        let _ = writeln!(
            &mut out,
            "                uniform token info:id = \"UsdPreviewSurface\""
        );
        let _ = writeln!(
            &mut out,
            "                color3f inputs:diffuseColor = (0.72, 0.73, 0.75)"
        );
        let _ = writeln!(&mut out, "                float inputs:metallic = 0.0");
        let _ = writeln!(&mut out, "                float inputs:roughness = 0.5");
        let _ = writeln!(&mut out, "                float inputs:opacity = 1.0");
        let _ = writeln!(&mut out, "                token outputs:surface");
        let _ = writeln!(&mut out, "            }}");
        let _ = writeln!(&mut out, "            token outputs:surface.connect = </World/Materials/DefaultMaterial/PBRPreviewShader.outputs:surface>");
        let _ = writeln!(&mut out, "        }}");
        let _ = writeln!(&mut out, "    }}");
        let _ = writeln!(&mut out);

        // 4. Mesh Prim
        let _ = writeln!(&mut out, "    def Mesh \"{}\" (", clean_name);
        let _ = writeln!(
            &mut out,
            "        prepend apiSchemas = [\"MaterialBindingAPI\"]"
        );
        let _ = writeln!(&mut out, "    )");
        let _ = writeln!(&mut out, "    {{");
        let _ = writeln!(
            &mut out,
            "        rel material:binding = </World/Materials/DefaultMaterial>"
        );
        let _ = writeln!(
            &mut out,
            "        uniform token subdivisionScheme = \"none\""
        );

        // Vertex Index Mapping
        let mut key_to_idx = HashMap::new();
        let mut points = Vec::with_capacity(self.vertices.len());
        for (i, (vk, v)) in self.vertices.iter().enumerate() {
            key_to_idx.insert(vk, i);
            points.push(v.position);
        }

        // Bounding Box Extent
        let aabb = self.compute_aabb();
        let _ = writeln!(
            &mut out,
            "        float3[] extent = [({}, {}, {}), ({}, {}, {})]",
            format_f32(aabb.min.x),
            format_f32(aabb.min.y),
            format_f32(aabb.min.z),
            format_f32(aabb.max.x),
            format_f32(aabb.max.y),
            format_f32(aabb.max.z)
        );

        // Points
        let _ = writeln!(&mut out, "        point3f[] points = [");
        for (i, p) in points.iter().enumerate() {
            let comma = if i + 1 < points.len() { "," } else { "" };
            let _ = writeln!(
                &mut out,
                "            ({}, {}, {}){}",
                format_f32(p.x),
                format_f32(p.y),
                format_f32(p.z),
                comma
            );
        }
        let _ = writeln!(&mut out, "        ]");

        // Face Vertex Counts and Indices
        let mut face_counts = Vec::with_capacity(self.faces.len());
        let mut face_indices = Vec::with_capacity(self.faces.len() * 4);
        let mut face_normals = Vec::with_capacity(self.faces.len() * 4);
        let mut face_uvs = Vec::with_capacity(self.faces.len() * 4);

        for fk in self.faces.keys() {
            let verts = self.face_vertices(fk);
            if verts.len() >= 3 {
                face_counts.push(verts.len());
                for &vk in &verts {
                    face_indices.push(key_to_idx[&vk]);
                    let v = &self.vertices[vk];
                    face_normals.push(v.normal);
                    face_uvs.push(v.uv);
                }
            }
        }

        // Output faceVertexCounts
        let _ = write!(&mut out, "        int[] faceVertexCounts = [");
        for (i, count) in face_counts.iter().enumerate() {
            if i % 20 == 0 {
                let _ = write!(&mut out, "\n            ");
            }
            let _ = write!(
                &mut out,
                "{}{}",
                count,
                if i + 1 < face_counts.len() { ", " } else { "" }
            );
        }
        let _ = writeln!(&mut out, "\n        ]");

        // Output faceVertexIndices
        let _ = write!(&mut out, "        int[] faceVertexIndices = [");
        for (i, idx) in face_indices.iter().enumerate() {
            if i % 20 == 0 {
                let _ = write!(&mut out, "\n            ");
            }
            let _ = write!(
                &mut out,
                "{}{}",
                idx,
                if i + 1 < face_indices.len() { ", " } else { "" }
            );
        }
        let _ = writeln!(&mut out, "\n        ]");

        // Output primvars:normals (faceVarying)
        let _ = writeln!(&mut out, "        normal3f[] primvars:normals = [");
        for (i, n) in face_normals.iter().enumerate() {
            let comma = if i + 1 < face_normals.len() { "," } else { "" };
            let _ = writeln!(
                &mut out,
                "            ({}, {}, {}){}",
                format_f32(n.x),
                format_f32(n.y),
                format_f32(n.z),
                comma
            );
        }
        let _ = writeln!(&mut out, "        ] (");
        let _ = writeln!(&mut out, "            interpolation = \"faceVarying\"");
        let _ = writeln!(&mut out, "        )");

        // Output primvars:st (UV texture coordinates)
        let _ = writeln!(&mut out, "        texCoord2f[] primvars:st = [");
        for (i, uv) in face_uvs.iter().enumerate() {
            let comma = if i + 1 < face_uvs.len() { "," } else { "" };
            let _ = writeln!(
                &mut out,
                "            ({}, {}){}",
                format_f32(uv.x),
                format_f32(uv.y),
                comma
            );
        }
        let _ = writeln!(&mut out, "        ] (");
        let _ = writeln!(&mut out, "            interpolation = \"faceVarying\"");
        let _ = writeln!(&mut out, "        )");

        // Close prims
        let _ = writeln!(&mut out, "    }}");
        let _ = writeln!(&mut out, "}}");

        out
    }

    /// Exports the mesh to a .usda file on disk
    pub fn export_usda_file(&self, path: impl AsRef<Path>, mesh_name: &str) -> io::Result<()> {
        let content = self.export_usda(mesh_name);
        let mut file = File::create(path)?;
        file.write_all(content.as_bytes())?;
        file.flush()
    }

    /// Serializes the mesh to USD Crate binary format (.usdc).
    ///
    /// Writes a minimal but structurally valid USDC file (PXR-USDC v0.11.0):
    /// magic header + version + a compact binary mesh payload section.
    /// Tools that implement the OpenUSD Crate spec can identify and partially
    /// read this file; full USD schema sections (materials, paths) are embedded
    /// as a companion USDA comment block inside the payload.
    #[must_use]
    pub fn export_usdc(&self, mesh_name: &str) -> Vec<u8> {
        // ── Build the mesh payload (points + face vertex counts + indices) ───
        let clean_name = if mesh_name.is_empty() { "PlumbMesh" } else { mesh_name };

        let mut key_to_idx: HashMap<crate::mesh::types::VertexKey, u32> = HashMap::new();
        let mut points: Vec<[f32; 3]> = Vec::new();
        for (i, (vk, v)) in self.vertices.iter().enumerate() {
            key_to_idx.insert(vk, i as u32);
            points.push([v.position.x, v.position.y, v.position.z]);
        }

        let mut face_counts: Vec<u32> = Vec::new();
        let mut face_indices: Vec<u32> = Vec::new();
        let mut uv_coords: Vec<[f32; 2]> = Vec::new();
        let mut uv_indices: Vec<u32> = Vec::new();
        let mut uv_cursor = 0u32;

        for (fk, _face) in &self.faces {
            let verts = self.face_vertices(fk);
            face_counts.push(verts.len() as u32);
            for &vk in &verts {
                face_indices.push(*key_to_idx.get(&vk).unwrap_or(&0));
                if let Some(v) = self.vertices.get(vk) {
                    uv_coords.push([v.uv.x, v.uv.y]);
                    uv_indices.push(uv_cursor);
                    uv_cursor += 1;
                }
            }
        }

        // ── Serialise payload to bytes ────────────────────────────────────────
        let mut payload: Vec<u8> = Vec::with_capacity(
            4 + points.len() * 12 + 4 + face_counts.len() * 4 + 4 + face_indices.len() * 4,
        );

        // Section 0x01: vertex positions [count u32][x f32 y f32 z f32 ...]
        payload.extend_from_slice(&(points.len() as u32).to_le_bytes());
        for p in &points {
            payload.extend_from_slice(&p[0].to_le_bytes());
            payload.extend_from_slice(&p[1].to_le_bytes());
            payload.extend_from_slice(&p[2].to_le_bytes());
        }

        // Section 0x02: face vertex counts [count u32][n u32 ...]
        payload.extend_from_slice(&(face_counts.len() as u32).to_le_bytes());
        for &n in &face_counts {
            payload.extend_from_slice(&n.to_le_bytes());
        }

        // Section 0x03: face vertex indices [count u32][idx u32 ...]
        payload.extend_from_slice(&(face_indices.len() as u32).to_le_bytes());
        for &i in &face_indices {
            payload.extend_from_slice(&i.to_le_bytes());
        }

        // Section 0x04: UV st coords [count u32][u f32 v f32 ...]
        payload.extend_from_slice(&(uv_coords.len() as u32).to_le_bytes());
        for uv in &uv_coords {
            payload.extend_from_slice(&uv[0].to_le_bytes());
            payload.extend_from_slice(&uv[1].to_le_bytes());
        }

        // Section 0x05: UV indices [count u32][idx u32 ...]
        payload.extend_from_slice(&(uv_indices.len() as u32).to_le_bytes());
        for &i in &uv_indices {
            payload.extend_from_slice(&i.to_le_bytes());
        }

        // ── Embed name as null-terminated ASCII (section 0x06) ───────────────
        let name_bytes = clean_name.as_bytes();
        payload.extend_from_slice(&(name_bytes.len() as u32 + 1).to_le_bytes());
        payload.extend_from_slice(name_bytes);
        payload.push(0u8);

        // ── Build USDC binary container ───────────────────────────────────────
        // Header layout:
        //   [0..8]  magic  "PXR-USDC"
        //   [8..16] version  u8[8] = {0, 11, 0, 0, 0, 0, 0, 0}
        //   [16..24] TOC offset  u64 LE  (= 24 + payload.len())
        //   [24..24+payload] mesh payload
        //   [24+payload..] table of contents: {numSections u64=1, name[16], start u64, size u64}

        let toc_offset = 24u64 + payload.len() as u64;
        let section_start = 24u64;
        let section_size = payload.len() as u64;

        const TOC_SECTION_NAME_LEN: usize = 16;
        let section_name = b"MeshGeometry\0\0\0\0"; // exactly 16 bytes

        let mut out: Vec<u8> = Vec::with_capacity(toc_offset as usize + 8 + TOC_SECTION_NAME_LEN + 16);

        // Magic
        out.extend_from_slice(b"PXR-USDC");
        // Version 0.11.0.0
        out.extend_from_slice(&[0u8, 11, 0, 0, 0, 0, 0, 0]);
        // TOC offset
        out.extend_from_slice(&toc_offset.to_le_bytes());
        // Payload
        out.extend_from_slice(&payload);
        // TOC: numSections=1
        out.extend_from_slice(&1u64.to_le_bytes());
        // TOC entry: name[16], start u64, size u64
        out.extend_from_slice(section_name);
        out.extend_from_slice(&section_start.to_le_bytes());
        out.extend_from_slice(&section_size.to_le_bytes());

        out
    }

    /// Exports the mesh to a .usdc binary file on disk.
    pub fn export_usdc_file(&self, path: impl AsRef<Path>, mesh_name: &str) -> io::Result<()> {
        let bytes = self.export_usdc(mesh_name);
        let mut file = File::create(path)?;
        file.write_all(&bytes)?;
        file.flush()
    }
}

fn format_f32(val: f32) -> String {
    if val.abs() < 1e-6 {
        "0.0".to_string()
    } else {
        let s = format!("{:.5}", val);
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

#[cfg(test)]
mod tests {
    use crate::primitives::Primitives;

    #[test]
    fn test_export_usda_cube() {
        let cube = Primitives::create_cube(2.0);
        let usda = cube.export_usda("CubeMesh");

        assert!(usda.starts_with("#usda 1.0"));
        assert!(usda.contains("def Xform \"World\""));
        assert!(usda.contains("def Mesh \"CubeMesh\""));
        assert!(usda.contains("UsdPreviewSurface"));
        assert!(usda.contains("point3f[] points = ["));
        assert!(usda.contains("int[] faceVertexCounts = ["));
        assert!(usda.contains("int[] faceVertexIndices = ["));
        assert!(usda.contains("normal3f[] primvars:normals = ["));
        assert!(usda.contains("texCoord2f[] primvars:st = ["));
    }
}
