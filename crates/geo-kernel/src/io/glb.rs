use crate::io::gltf::parse_gltf_payload;
use crate::mesh::{Mesh, MeshError};

fn escape_json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

impl Mesh {
    /// Export the Half-Edge Mesh into standard binary glTF 2.0 format (.glb)
    pub fn to_glb(&self, object_name: &str) -> Vec<u8> {
        self.to_glb_with_material(object_name, [0.8, 0.8, 0.8, 1.0], 0.0, 0.5)
    }

    /// Export the Half-Edge Mesh into standard binary glTF 2.0 format (.glb)
    /// with embedded PBR metallic-roughness material parameters and optional `COLOR_0` vertex colors.
    pub fn to_glb_with_material(
        &self,
        object_name: &str,
        base_color: [f32; 4],
        metallic: f32,
        roughness: f32,
    ) -> Vec<u8> {
        self.to_glb_with_skin(object_name, base_color, metallic, roughness, &[])
    }

    /// Export the Half-Edge Mesh into standard binary glTF 2.0 format (.glb)
    /// with embedded PBR material parameters, optional `COLOR_0` vertex colors,
    /// and optional skeletal skinning (`JOINTS_0`, `WEIGHTS_0`, `skins`, `inverseBindMatrices`).
    pub fn to_glb_with_skin(
        &self,
        object_name: &str,
        base_color: [f32; 4],
        metallic: f32,
        roughness: f32,
        bones: &[crate::modifiers::deform::skin::SkinBone],
    ) -> Vec<u8> {
        let shading = crate::triangulation::ShadingMode::Smooth;
        let render_mesh = self.to_render_mesh(shading);
        let vert_count = render_mesh.vertices.len();
        let index_count = render_mesh.indices.len();
        let has_skin = !bones.is_empty() && vert_count > 0;
        let (skin_joints, skin_weights) = if has_skin {
            self.render_mesh_skin_weights(shading, bones)
        } else {
            (Vec::new(), Vec::new())
        };
        let has_skin = has_skin && skin_joints.len() == vert_count && skin_weights.len() == vert_count;
        let has_vertex_colors = render_mesh.vertices.iter().any(|v| {
            (v.color[0] - 1.0).abs() > 1e-4
                || (v.color[1] - 1.0).abs() > 1e-4
                || (v.color[2] - 1.0).abs() > 1e-4
                || (v.color[3] - 1.0).abs() > 1e-4
        });

        let mut min_pos = [f32::INFINITY; 3];
        let mut max_pos = [f32::NEG_INFINITY; 3];

        let mut pos_bytes = Vec::with_capacity(vert_count * 12);
        let mut norm_bytes = Vec::with_capacity(vert_count * 12);
        let mut uv_bytes = Vec::with_capacity(vert_count * 8);
        let mut col_bytes = if has_vertex_colors {
            Vec::with_capacity(vert_count * 16)
        } else {
            Vec::new()
        };

        for v in &render_mesh.vertices {
            let pos = if v.position.iter().all(|x| x.is_finite()) {
                v.position
            } else {
                [0.0, 0.0, 0.0]
            };
            let norm = if v.normal.iter().all(|x| x.is_finite()) {
                v.normal
            } else {
                [0.0, 1.0, 0.0]
            };
            let uv = if v.uv.iter().all(|x| x.is_finite()) {
                v.uv
            } else {
                [0.0, 0.0]
            };
            for i in 0..3 {
                min_pos[i] = min_pos[i].min(pos[i]);
                max_pos[i] = max_pos[i].max(pos[i]);
            }
            pos_bytes.extend_from_slice(bytemuck::bytes_of(&pos));
            norm_bytes.extend_from_slice(bytemuck::bytes_of(&norm));
            uv_bytes.extend_from_slice(bytemuck::bytes_of(&uv));
            if has_vertex_colors {
                let col = [
                    if v.color[0].is_finite() { v.color[0].clamp(0.0, 1.0) } else { 1.0 },
                    if v.color[1].is_finite() { v.color[1].clamp(0.0, 1.0) } else { 1.0 },
                    if v.color[2].is_finite() { v.color[2].clamp(0.0, 1.0) } else { 1.0 },
                    if v.color[3].is_finite() { v.color[3].clamp(0.0, 1.0) } else { 1.0 },
                ];
                col_bytes.extend_from_slice(bytemuck::bytes_of(&col));
            }
        }

        if vert_count == 0 {
            min_pos = [0.0; 3];
            max_pos = [0.0; 3];
        }

        let mut index_bytes = Vec::with_capacity(index_count * 4);
        for &idx in &render_mesh.indices {
            index_bytes.extend_from_slice(bytemuck::bytes_of(&idx));
        }

        // Combine binary buffers (all 4-byte aligned)
        let mut bin_bytes = Vec::new();

        let pos_offset = 0;
        let pos_len = pos_bytes.len();
        bin_bytes.extend_from_slice(&pos_bytes);

        let norm_offset = bin_bytes.len();
        let norm_len = norm_bytes.len();
        bin_bytes.extend_from_slice(&norm_bytes);

        let uv_offset = bin_bytes.len();
        let uv_len = uv_bytes.len();
        bin_bytes.extend_from_slice(&uv_bytes);

        let (col_offset, col_len) = if has_vertex_colors {
            let off = bin_bytes.len();
            let len = col_bytes.len();
            bin_bytes.extend_from_slice(&col_bytes);
            (off, len)
        } else {
            (0, 0)
        };

        let (joints_offset, joints_len, weights_offset, weights_len, ibm_offset, ibm_len) =
            if has_skin {
                let jo = bin_bytes.len();
                for j in &skin_joints {
                    bin_bytes.extend_from_slice(bytemuck::bytes_of(j));
                }
                let jl = bin_bytes.len() - jo;

                let wo = bin_bytes.len();
                for w in &skin_weights {
                    bin_bytes.extend_from_slice(bytemuck::bytes_of(w));
                }
                let wl = bin_bytes.len() - wo;

                let io = bin_bytes.len();
                for b in bones {
                    let cols = b.inverse_bind_matrix.to_cols_array();
                    bin_bytes.extend_from_slice(bytemuck::bytes_of(&cols));
                }
                let il = bin_bytes.len() - io;
                (jo, jl, wo, wl, io, il)
            } else {
                (0, 0, 0, 0, 0, 0)
            };

        let index_offset = bin_bytes.len();
        let index_len = index_bytes.len();
        bin_bytes.extend_from_slice(&index_bytes);

        let total_bin_bytes = bin_bytes.len();
        let safe_name = escape_json_str(object_name);

        let mut next_acc = 4usize;
        let mut extra_attrs = String::new();
        let mut extra_accessors = String::new();
        let mut extra_views = String::new();

        if has_vertex_colors {
            let idx = next_acc;
            next_acc += 1;
            extra_attrs.push_str(&format!(",\n            \"COLOR_0\": {idx}"));
            extra_accessors.push_str(&format!(
                ",\n    {{\n      \"bufferView\": {idx},\n      \"byteOffset\": 0,\n      \"componentType\": 5126,\n      \"count\": {vert_count},\n      \"type\": \"VEC4\"\n    }}"
            ));
            extra_views.push_str(&format!(
                ",\n    {{\n      \"buffer\": 0,\n      \"byteOffset\": {col_offset},\n      \"byteLength\": {col_len},\n      \"target\": 34962\n    }}"
            ));
        }

        let mut scene_nodes = vec!["0".to_string()];
        let mut joint_nodes_json = String::new();
        let mut skins_json = String::new();
        let mesh_skin_prop = if has_skin { ",\n      \"skin\": 0" } else { "" };

        if has_skin {
            let j_idx = next_acc;
            let w_idx = next_acc + 1;
            let ibm_idx = next_acc + 2;

            extra_attrs.push_str(&format!(
                ",\n            \"JOINTS_0\": {j_idx},\n            \"WEIGHTS_0\": {w_idx}"
            ));
            extra_accessors.push_str(&format!(
                ",\n    {{\n      \"bufferView\": {j_idx},\n      \"byteOffset\": 0,\n      \"componentType\": 5123,\n      \"count\": {vert_count},\n      \"type\": \"VEC4\"\n    }},\n    {{\n      \"bufferView\": {w_idx},\n      \"byteOffset\": 0,\n      \"componentType\": 5126,\n      \"count\": {vert_count},\n      \"type\": \"VEC4\"\n    }},\n    {{\n      \"bufferView\": {ibm_idx},\n      \"byteOffset\": 0,\n      \"componentType\": 5126,\n      \"count\": {},\n      \"type\": \"MAT4\"\n    }}",
                bones.len()
            ));
            extra_views.push_str(&format!(
                ",\n    {{\n      \"buffer\": 0,\n      \"byteOffset\": {joints_offset},\n      \"byteLength\": {joints_len},\n      \"target\": 34962\n    }},\n    {{\n      \"buffer\": 0,\n      \"byteOffset\": {weights_offset},\n      \"byteLength\": {weights_len},\n      \"target\": 34962\n    }},\n    {{\n      \"buffer\": 0,\n      \"byteOffset\": {ibm_offset},\n      \"byteLength\": {ibm_len}\n    }}"
            ));

            let mut joint_node_ids = Vec::with_capacity(bones.len());
            for (bi, bone) in bones.iter().enumerate() {
                let nid = bi + 1;
                scene_nodes.push(nid.to_string());
                joint_node_ids.push(nid.to_string());
                let m = bone.current_world_matrix.to_cols_array();
                let bname = escape_json_str(&bone.name);
                joint_nodes_json.push_str(&format!(
                    ",\n    {{\n      \"name\": \"{bname}\",\n      \"matrix\": [{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6}]\n    }}",
                    m[0], m[1], m[2], m[3], m[4], m[5], m[6], m[7],
                    m[8], m[9], m[10], m[11], m[12], m[13], m[14], m[15]
                ));
            }
            skins_json = format!(
                ",\n  \"skins\": [\n    {{\n      \"inverseBindMatrices\": {ibm_idx},\n      \"joints\": [{}]\n    }}\n  ]",
                joint_node_ids.join(", ")
            );
        }

        let scene_nodes_str = scene_nodes.join(", ");

        let json_str = format!(
            r#"{{
  "asset": {{
    "version": "2.0",
    "generator": "Plumb 3D DCC Suite"
  }},
  "scene": 0,
  "scenes": [
    {{
      "nodes": [{scene_nodes_str}]
    }}
  ],
  "nodes": [
    {{
      "name": "{name}",
      "mesh": 0{mesh_skin_prop}
    }}{joint_nodes_json}
  ]{skins_json},
  "materials": [
    {{
      "name": "{name}_PBR",
      "pbrMetallicRoughness": {{
        "baseColorFactor": [{bc0:.4}, {bc1:.4}, {bc2:.4}, {bc3:.4}],
        "metallicFactor": {metallic:.4},
        "roughnessFactor": {roughness:.4}
      }},
      "doubleSided": true
    }}
  ],
  "meshes": [
    {{
      "name": "{name}",
      "primitives": [
        {{
          "attributes": {{
            "POSITION": 0,
            "NORMAL": 1,
            "TEXCOORD_0": 2{extra_attrs}
          }},
          "indices": 3,
          "material": 0,
          "mode": 4
        }}
      ]
    }}
  ],
  "accessors": [
    {{
      "bufferView": 0,
      "byteOffset": 0,
      "componentType": 5126,
      "count": {vert_count},
      "type": "VEC3",
      "min": [{min_x:.6}, {min_y:.6}, {min_z:.6}],
      "max": [{max_x:.6}, {max_y:.6}, {max_z:.6}]
    }},
    {{
      "bufferView": 1,
      "byteOffset": 0,
      "componentType": 5126,
      "count": {vert_count},
      "type": "VEC3"
    }},
    {{
      "bufferView": 2,
      "byteOffset": 0,
      "componentType": 5126,
      "count": {vert_count},
      "type": "VEC2"
    }},
    {{
      "bufferView": 3,
      "byteOffset": 0,
      "componentType": 5125,
      "count": {index_count},
      "type": "SCALAR"
    }}{extra_accessors}
  ],
  "bufferViews": [
    {{
      "buffer": 0,
      "byteOffset": {pos_offset},
      "byteLength": {pos_len},
      "target": 34962
    }},
    {{
      "buffer": 0,
      "byteOffset": {norm_offset},
      "byteLength": {norm_len},
      "target": 34962
    }},
    {{
      "buffer": 0,
      "byteOffset": {uv_offset},
      "byteLength": {uv_len},
      "target": 34962
    }},
    {{
      "buffer": 0,
      "byteOffset": {index_offset},
      "byteLength": {index_len},
      "target": 34963
    }}{extra_views}
  ],
  "buffers": [
    {{
      "byteLength": {total_bin_bytes}
    }}
  ]
}}"#,
            name = safe_name,
            scene_nodes_str = scene_nodes_str,
            mesh_skin_prop = mesh_skin_prop,
            joint_nodes_json = joint_nodes_json,
            skins_json = skins_json,
            extra_attrs = extra_attrs,
            extra_accessors = extra_accessors,
            extra_views = extra_views,
            bc0 = base_color[0],
            bc1 = base_color[1],
            bc2 = base_color[2],
            bc3 = base_color[3],
            metallic = metallic.clamp(0.0, 1.0),
            roughness = roughness.clamp(0.0, 1.0),
            vert_count = vert_count,
            index_count = index_count,
            min_x = min_pos[0],
            min_y = min_pos[1],
            min_z = min_pos[2],
            max_x = max_pos[0],
            max_y = max_pos[1],
            max_z = max_pos[2],
            pos_offset = pos_offset,
            pos_len = pos_len,
            norm_offset = norm_offset,
            norm_len = norm_len,
            uv_offset = uv_offset,
            uv_len = uv_len,
            index_offset = index_offset,
            index_len = index_len,
            total_bin_bytes = total_bin_bytes,
        );

        // Pad JSON chunk to 4-byte boundary with ASCII space 0x20
        let json_bytes = json_str.as_bytes();
        let json_pad = (4 - (json_bytes.len() % 4)) % 4;
        let mut json_chunk = Vec::with_capacity(json_bytes.len() + json_pad);
        json_chunk.extend_from_slice(json_bytes);
        json_chunk.resize(json_bytes.len() + json_pad, b' ');

        // Pad BIN chunk to 4-byte boundary with 0x00
        let bin_pad = (4 - (bin_bytes.len() % 4)) % 4;
        let mut bin_chunk = Vec::with_capacity(bin_bytes.len() + bin_pad);
        bin_chunk.extend_from_slice(&bin_bytes);
        bin_chunk.resize(bin_bytes.len() + bin_pad, 0x00);

        // Total GLB file size: 12 (header) + 8 + json_chunk.len() + 8 + bin_chunk.len()
        let total_file_size = 12 + 8 + json_chunk.len() + 8 + bin_chunk.len();
        let mut out = Vec::with_capacity(total_file_size);

        // 1. Header (12 bytes)
        out.extend_from_slice(b"glTF");
        out.extend_from_slice(&2u32.to_le_bytes());
        out.extend_from_slice(&(total_file_size as u32).to_le_bytes());

        // 2. Chunk 0: JSON (8 bytes header + data)
        out.extend_from_slice(&(json_chunk.len() as u32).to_le_bytes());
        out.extend_from_slice(b"JSON");
        out.extend_from_slice(&json_chunk);

        // 3. Chunk 1: BIN (8 bytes header + data)
        out.extend_from_slice(&(bin_chunk.len() as u32).to_le_bytes());
        out.extend_from_slice(b"BIN\0");
        out.extend_from_slice(&bin_chunk);

        out
    }

    /// Import a binary glTF 2.0 (.glb) container into a 2-manifold Half-Edge Mesh.
    pub fn from_glb(glb_bytes: &[u8]) -> Result<Self, MeshError> {
        if glb_bytes.len() < 12 {
            return Err(MeshError::InvariantFailed(
                "GLB binary buffer too short for header".into(),
            ));
        }

        let magic = u32::from_le_bytes(glb_bytes[0..4].try_into().unwrap());
        if magic != 0x4654_6C67 {
            return Err(MeshError::InvariantFailed(
                "Invalid glTF 2.0 magic number in GLB header".into(),
            ));
        }

        let version = u32::from_le_bytes(glb_bytes[4..8].try_into().unwrap());
        if version != 2 {
            return Err(MeshError::InvariantFailed(format!(
                "Unsupported glTF version: {}",
                version
            )));
        }

        let total_length = u32::from_le_bytes(glb_bytes[8..12].try_into().unwrap()) as usize;
        if glb_bytes.len() < total_length {
            return Err(MeshError::InvariantFailed(
                "Truncated glTF 2.0 binary file".into(),
            ));
        }

        // Chunk 0: JSON Chunk
        if glb_bytes.len() < 20 {
            return Err(MeshError::InvariantFailed(
                "Missing JSON chunk header in GLB".into(),
            ));
        }

        let json_chunk_len = u32::from_le_bytes(glb_bytes[12..16].try_into().unwrap()) as usize;
        let json_chunk_type = u32::from_le_bytes(glb_bytes[16..20].try_into().unwrap());
        if json_chunk_type != 0x4E4F_534A {
            return Err(MeshError::InvariantFailed(
                "First chunk in GLB container must be JSON".into(),
            ));
        }

        let json_end = 20 + json_chunk_len;
        if glb_bytes.len() < json_end {
            return Err(MeshError::InvariantFailed(
                "Truncated JSON chunk in GLB".into(),
            ));
        }

        let json_str = std::str::from_utf8(&glb_bytes[20..json_end]).map_err(|e| {
            MeshError::InvariantFailed(format!("Invalid UTF-8 in glTF JSON chunk: {}", e))
        })?;
        let root: serde_json::Value = serde_json::from_str(json_str)
            .map_err(|e| MeshError::InvariantFailed(format!("Invalid glTF JSON: {}", e)))?;

        // Chunk 1: BIN Chunk (optional per glTF spec, but required for mesh geometry)
        let bin_bytes = if glb_bytes.len() >= json_end + 8 {
            let bin_chunk_len =
                u32::from_le_bytes(glb_bytes[json_end..json_end + 4].try_into().unwrap()) as usize;
            let bin_chunk_type =
                u32::from_le_bytes(glb_bytes[json_end + 4..json_end + 8].try_into().unwrap());
            if bin_chunk_type == 0x004E_4942 {
                let bin_start = json_end + 8;
                let bin_end = (bin_start + bin_chunk_len).min(glb_bytes.len());
                &glb_bytes[bin_start..bin_end]
            } else {
                &[]
            }
        } else {
            &[]
        };

        parse_gltf_payload(&root, bin_bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_glb_cube_export_and_import_roundtrip() {
        let cube = crate::primitives::Primitives::create_cube(2.0);
        let orig_verts = cube.vertices.len();
        let orig_faces = cube.faces.len();

        let glb_bytes = cube.to_glb_with_material("HeroCube", [0.9, 0.1, 0.1, 1.0], 0.8, 0.2);

        // Verify GLB magic header
        assert_eq!(&glb_bytes[0..4], b"glTF");
        let version = u32::from_le_bytes(glb_bytes[4..8].try_into().unwrap());
        assert_eq!(version, 2);
        let total_len = u32::from_le_bytes(glb_bytes[8..12].try_into().unwrap()) as usize;
        assert_eq!(total_len, glb_bytes.len());

        // Import back
        let imported = Mesh::from_glb(&glb_bytes).expect("Failed to import GLB");
        assert_eq!(imported.vertices.len(), orig_verts);
        assert_eq!(imported.faces.len(), orig_faces * 2); // triangulated faces
    }

    #[test]
    fn test_glb_malformed_buffer_error_handling() {
        let empty_bytes = vec![0u8; 8];
        assert!(Mesh::from_glb(&empty_bytes).is_err());

        let invalid_magic = vec![0u8; 32];
        assert!(Mesh::from_glb(&invalid_magic).is_err());
    }

    #[test]
    fn test_glb_exports_vertex_colors_and_escapes_name() {
        let mut cube = crate::primitives::Primitives::create_cube(1.0);
        for (_, v) in &mut cube.vertices {
            v.color = [0.25, 0.5, 0.75, 1.0];
        }
        let glb = cube.to_glb_with_material("Stone\"Arch", [1.0, 1.0, 1.0, 1.0], 0.0, 0.8);
        let json_len = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
        let json_str = std::str::from_utf8(&glb[20..20 + json_len]).unwrap();
        assert!(json_str.contains("\"COLOR_0\": 4"));
        assert!(json_str.contains("Stone\\\"Arch"));
        assert!(Mesh::from_glb(&glb).is_ok());
    }

    #[test]
    fn test_glb_exports_skin_joints_weights_and_ibm() {
        let mut cube = crate::primitives::Primitives::create_cube(1.0);
        cube.add_vertex_group("RootBone");
        cube.add_vertex_group("TipBone");
        for (vk, _) in &cube.vertices.clone() {
            cube.set_vertex_weight("RootBone", vk, 0.75);
            cube.set_vertex_weight("TipBone", vk, 0.25);
        }
        let bones = vec![
            crate::modifiers::deform::skin::SkinBone::new(
                "RootBone",
                core_math::Mat4::IDENTITY,
                core_math::Mat4::IDENTITY,
            ),
            crate::modifiers::deform::skin::SkinBone::new(
                "TipBone",
                core_math::Mat4::from_translation(core_math::Vec3::new(0.0, -1.0, 0.0)),
                core_math::Mat4::from_translation(core_math::Vec3::new(0.0, 1.0, 0.0)),
            ),
        ];
        let glb = cube.to_glb_with_skin("SkinnedHero", [1.0, 1.0, 1.0, 1.0], 0.0, 0.5, &bones);
        let json_len = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
        let json_str = std::str::from_utf8(&glb[20..20 + json_len]).unwrap();
        assert!(json_str.contains("\"JOINTS_0\""));
        assert!(json_str.contains("\"WEIGHTS_0\""));
        assert!(json_str.contains("\"skins\""));
        assert!(json_str.contains("\"inverseBindMatrices\""));
        assert!(json_str.contains("\"RootBone\""));
        assert!(json_str.contains("\"TipBone\""));
        assert!(Mesh::from_glb(&glb).is_ok());
    }
}
