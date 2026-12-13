use crate::mesh::Mesh;
use crate::modifiers::deform::skin::SkinBone;
use crate::triangulation::{RenderMesh, ShadingMode};
use core_math::Vec3;
use std::fmt::Write as _;

/// PBR material specification with optional embedded PNG textures for glTF 2.0 `.glb` export.
#[derive(Debug, Clone)]
pub struct GlbMaterialSpec<'a> {
    pub name: &'a str,
    pub base_color_factor: [f32; 4],
    pub metallic_factor: f32,
    pub roughness_factor: f32,
    pub base_color_png: Option<&'a [u8]>,
    pub normal_png: Option<&'a [u8]>,
}

impl Default for GlbMaterialSpec<'_> {
    fn default() -> Self {
        Self {
            name: "DefaultPBR",
            base_color_factor: [0.8, 0.8, 0.8, 1.0],
            metallic_factor: 0.0,
            roughness_factor: 0.5,
            base_color_png: None,
            normal_png: None,
        }
    }
}

/// Target transform property for a glTF 2.0 animation channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlbAnimationPath {
    Translation,
    Rotation,
    Scale,
}

impl GlbAnimationPath {
    fn as_gltf_str(self) -> &'static str {
        match self {
            Self::Translation => "translation",
            Self::Rotation => "rotation",
            Self::Scale => "scale",
        }
    }

    fn accessor_type(self) -> &'static str {
        match self {
            Self::Rotation => "VEC4",
            Self::Translation | Self::Scale => "VEC3",
        }
    }
}

/// Keyframe channel targeting a glTF node index.
#[derive(Debug, Clone)]
pub struct GlbAnimationChannel {
    pub node_index: usize,
    pub path: GlbAnimationPath,
    pub times: Vec<f32>,
    /// Flat float array (`3 * times.len()` for Translation/Scale, `4 * times.len()` for Rotation XYZW).
    pub values: Vec<f32>,
}

/// Named animation clip for glTF 2.0 `.glb` export.
#[derive(Debug, Clone)]
pub struct GlbAnimationClip {
    pub name: String,
    pub channels: Vec<GlbAnimationChannel>,
}

/// Computes per-vertex `TANGENT` (`[x, y, z, handedness]`) for a triangulated [`RenderMesh`].
#[must_use]
pub fn compute_tangents(render_mesh: &RenderMesh) -> Vec<[f32; 4]> {
    let n = render_mesh.vertices.len();
    let mut tan1 = vec![Vec3::ZERO; n];
    let mut tan2 = vec![Vec3::ZERO; n];

    for tri in render_mesh.indices.as_chunks::<3>().0 {
        let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
        if i0 >= n || i1 >= n || i2 >= n {
            continue;
        }
        let p0 = Vec3::from_array(render_mesh.vertices[i0].position);
        let p1 = Vec3::from_array(render_mesh.vertices[i1].position);
        let p2 = Vec3::from_array(render_mesh.vertices[i2].position);
        let uv0 = render_mesh.vertices[i0].uv;
        let uv1 = render_mesh.vertices[i1].uv;
        let uv2 = render_mesh.vertices[i2].uv;

        let e1 = p1 - p0;
        let e2 = p2 - p0;
        let du1 = uv1[0] - uv0[0];
        let dv1 = uv1[1] - uv0[1];
        let du2 = uv2[0] - uv0[0];
        let dv2 = uv2[1] - uv0[1];
        let det = du1 * dv2 - du2 * dv1;
        if det.abs() <= 1e-8 {
            continue;
        }
        let r = 1.0 / det;
        let sdir = (e1 * dv2 - e2 * dv1) * r;
        let tdir = (e2 * du1 - e1 * du2) * r;
        for &idx in &[i0, i1, i2] {
            tan1[idx] += sdir;
            tan2[idx] += tdir;
        }
    }

    let mut tangents = Vec::with_capacity(n);
    for (i, v) in render_mesh.vertices.iter().enumerate() {
        let normal = Vec3::from_array(v.normal).normalize_or_zero();
        let t = tan1[i];
        let ortho = (t - normal * normal.dot(t)).normalize_or_zero();
        if ortho.length_squared() <= 1e-8 {
            let fallback = if normal.y.abs() < 0.99 {
                Vec3::Y.cross(normal).normalize_or_zero()
            } else {
                Vec3::X.cross(normal).normalize_or_zero()
            };
            tangents.push([fallback.x, fallback.y, fallback.z, 1.0]);
        } else {
            let w = if normal.cross(t).dot(tan2[i]) < 0.0 {
                -1.0
            } else {
                1.0
            };
            tangents.push([ortho.x, ortho.y, ortho.z, w]);
        }
    }
    tangents
}

fn pad4(buf: &mut Vec<u8>) {
    while !buf.len().is_multiple_of(4) {
        buf.push(0);
    }
}

fn push_view(views: &mut Vec<String>, offset: usize, len: usize, target: Option<u32>) -> usize {
    let idx = views.len();
    let t_str = target
        .map(|t| format!(",\n      \"target\": {t}"))
        .unwrap_or_default();
    views.push(format!(
        "    {{\n      \"buffer\": 0,\n      \"byteOffset\": {offset},\n      \"byteLength\": {len}{t_str}\n    }}"
    ));
    idx
}

impl Mesh {
    /// Exports a full-featured binary glTF 2.0 `.glb` with:
    /// - Multi-primitive splitting by `submeshes` (`material_id`)
    /// - `POSITION`, `NORMAL`, `TEXCOORD_0`, `TANGENT` (`VEC4`), optional `COLOR_0`
    /// - Optional skeletal skinning (`JOINTS_0`, `WEIGHTS_0`, `skins`, `inverseBindMatrices`)
    /// - Optional embedded PNG base-color & normal textures
    /// - Optional `animations` keyframe clips
    #[must_use]
    pub fn to_glb_full(
        &self,
        object_name: &str,
        materials: &[GlbMaterialSpec<'_>],
        bones: &[SkinBone],
        animations: &[GlbAnimationClip],
    ) -> Vec<u8> {
        let shading = ShadingMode::Smooth;
        let render_mesh = self.to_render_mesh(shading);
        let vert_count = render_mesh.vertices.len();
        let tangents = compute_tangents(&render_mesh);
        let has_colors = render_mesh.vertices.iter().any(|v| {
            (v.color[0] - 1.0).abs() > 1e-4
                || (v.color[1] - 1.0).abs() > 1e-4
                || (v.color[2] - 1.0).abs() > 1e-4
                || (v.color[3] - 1.0).abs() > 1e-4
        });
        let (skin_joints, skin_weights) = if !bones.is_empty() && vert_count > 0 {
            self.render_mesh_skin_weights(shading, bones)
        } else {
            (Vec::new(), Vec::new())
        };
        let has_skin =
            !bones.is_empty() && skin_joints.len() == vert_count && skin_weights.len() == vert_count;

        let mut bin = Vec::new();
        let mut views = Vec::new();
        let mut accessors = Vec::new();

        let mut min_p = [f32::INFINITY; 3];
        let mut max_p = [f32::NEG_INFINITY; 3];
        let pos_off = bin.len();
        for v in &render_mesh.vertices {
            for i in 0..3 {
                min_p[i] = min_p[i].min(v.position[i]);
                max_p[i] = max_p[i].max(v.position[i]);
            }
            bin.extend_from_slice(bytemuck::bytes_of(&v.position));
        }
        if vert_count == 0 {
            min_p = [0.0; 3];
            max_p = [0.0; 3];
        }
        let pos_bv = push_view(&mut views, pos_off, bin.len() - pos_off, Some(34962));
        let pos_acc = accessors.len();
        accessors.push(format!(
            "    {{\n      \"bufferView\": {pos_bv}, \"componentType\": 5126, \"count\": {vert_count}, \"type\": \"VEC3\", \"min\": [{:.6}, {:.6}, {:.6}], \"max\": [{:.6}, {:.6}, {:.6}]\n    }}",
            min_p[0], min_p[1], min_p[2], max_p[0], max_p[1], max_p[2]
        ));

        let norm_off = bin.len();
        for v in &render_mesh.vertices {
            bin.extend_from_slice(bytemuck::bytes_of(&v.normal));
        }
        let norm_bv = push_view(&mut views, norm_off, bin.len() - norm_off, Some(34962));
        let norm_acc = accessors.len();
        accessors.push(format!(
            "    {{\n      \"bufferView\": {norm_bv}, \"componentType\": 5126, \"count\": {vert_count}, \"type\": \"VEC3\"\n    }}"
        ));

        let uv_off = bin.len();
        for v in &render_mesh.vertices {
            bin.extend_from_slice(bytemuck::bytes_of(&v.uv));
        }
        let uv_bv = push_view(&mut views, uv_off, bin.len() - uv_off, Some(34962));
        let uv_acc = accessors.len();
        accessors.push(format!(
            "    {{\n      \"bufferView\": {uv_bv}, \"componentType\": 5126, \"count\": {vert_count}, \"type\": \"VEC2\"\n    }}"
        ));

        let tan_off = bin.len();
        for t in &tangents {
            bin.extend_from_slice(bytemuck::bytes_of(t));
        }
        let tan_bv = push_view(&mut views, tan_off, bin.len() - tan_off, Some(34962));
        let tan_acc = accessors.len();
        accessors.push(format!(
            "    {{\n      \"bufferView\": {tan_bv}, \"componentType\": 5126, \"count\": {vert_count}, \"type\": \"VEC4\"\n    }}"
        ));

        let col_acc = if has_colors {
            let off = bin.len();
            for v in &render_mesh.vertices {
                bin.extend_from_slice(bytemuck::bytes_of(&v.color));
            }
            let bv = push_view(&mut views, off, bin.len() - off, Some(34962));
            let acc = accessors.len();
            accessors.push(format!(
                "    {{\n      \"bufferView\": {bv}, \"componentType\": 5126, \"count\": {vert_count}, \"type\": \"VEC4\"\n    }}"
            ));
            Some(acc)
        } else {
            None
        };

        let (joints_acc, weights_acc, ibm_acc) = if has_skin {
            let jo = bin.len();
            for j in &skin_joints {
                bin.extend_from_slice(bytemuck::bytes_of(j));
            }
            let j_bv = push_view(&mut views, jo, bin.len() - jo, Some(34962));
            let j_acc = accessors.len();
            accessors.push(format!(
                "    {{\n      \"bufferView\": {j_bv}, \"componentType\": 5123, \"count\": {vert_count}, \"type\": \"VEC4\"\n    }}"
            ));

            let wo = bin.len();
            for w in &skin_weights {
                bin.extend_from_slice(bytemuck::bytes_of(w));
            }
            let w_bv = push_view(&mut views, wo, bin.len() - wo, Some(34962));
            let w_acc = accessors.len();
            accessors.push(format!(
                "    {{\n      \"bufferView\": {w_bv}, \"componentType\": 5126, \"count\": {vert_count}, \"type\": \"VEC4\"\n    }}"
            ));

            let io = bin.len();
            for b in bones {
                bin.extend_from_slice(bytemuck::bytes_of(&b.inverse_bind_matrix.to_cols_array()));
            }
            let i_bv = push_view(&mut views, io, bin.len() - io, None);
            let i_acc = accessors.len();
            accessors.push(format!(
                "    {{\n      \"bufferView\": {i_bv}, \"componentType\": 5126, \"count\": {}, \"type\": \"MAT4\"\n    }}",
                bones.len()
            ));
            (Some(j_acc), Some(w_acc), Some(i_acc))
        } else {
            (None, None, None)
        };

        // Multi-primitive index slices
        let mats = if materials.is_empty() {
            vec![GlbMaterialSpec::default()]
        } else {
            materials.to_vec()
        };

        let mut primitives_json = Vec::new();
        let submesh_ranges: Vec<(u32, usize, usize)> = if render_mesh.submeshes.is_empty() {
            vec![(0, 0, render_mesh.indices.len())]
        } else {
            render_mesh
                .submeshes
                .iter()
                .map(|s| {
                    (
                        s.material_id,
                        s.index_start as usize,
                        s.index_count as usize,
                    )
                })
                .collect()
        };

        for (mat_id, start, count) in submesh_ranges {
            if count == 0 {
                continue;
            }
            let end = (start + count).min(render_mesh.indices.len());
            let idx_off = bin.len();
            for &idx in &render_mesh.indices[start..end] {
                bin.extend_from_slice(bytemuck::bytes_of(&idx));
            }
            let idx_bv = push_view(&mut views, idx_off, bin.len() - idx_off, Some(34963));
            let idx_acc = accessors.len();
            accessors.push(format!(
                "    {{\n      \"bufferView\": {idx_bv}, \"componentType\": 5125, \"count\": {}, \"type\": \"SCALAR\"\n    }}",
                end - start
            ));
            let mat_idx = (mat_id as usize).min(mats.len() - 1);
            let mut attrs = format!(
                "\"POSITION\": {pos_acc}, \"NORMAL\": {norm_acc}, \"TEXCOORD_0\": {uv_acc}, \"TANGENT\": {tan_acc}"
            );
            if let Some(ca) = col_acc {
                let _ = write!(attrs, ", \"COLOR_0\": {ca}");
            }
            if let (Some(ja), Some(wa)) = (joints_acc, weights_acc) {
                let _ = write!(attrs, ", \"JOINTS_0\": {ja}, \"WEIGHTS_0\": {wa}");
            }
            primitives_json.push(format!(
                "        {{\n          \"attributes\": {{ {attrs} }},\n          \"indices\": {idx_acc},\n          \"material\": {mat_idx},\n          \"mode\": 4\n        }}"
            ));
        }

        // Embedded PNG images & textures
        let mut images_json = Vec::new();
        let mut textures_json = Vec::new();
        let mut materials_json = Vec::new();
        for m in &mats {
            let mut pbr_extras = String::new();
            if let Some(png_bytes) = m.base_color_png {
                pad4(&mut bin);
                let off = bin.len();
                bin.extend_from_slice(png_bytes);
                let bv = push_view(&mut views, off, png_bytes.len(), None);
                let img_idx = images_json.len();
                images_json.push(format!(
                    "    {{ \"bufferView\": {bv}, \"mimeType\": \"image/png\" }}"
                ));
                let tex_idx = textures_json.len();
                textures_json.push(format!("    {{ \"sampler\": 0, \"source\": {img_idx} }}"));
                let _ = write!(pbr_extras, ",\n        \"baseColorTexture\": {{ \"index\": {tex_idx} }}");
            }
            let mut normal_tex_json = String::new();
            if let Some(norm_png) = m.normal_png {
                pad4(&mut bin);
                let off = bin.len();
                bin.extend_from_slice(norm_png);
                let bv = push_view(&mut views, off, norm_png.len(), None);
                let img_idx = images_json.len();
                images_json.push(format!(
                    "    {{ \"bufferView\": {bv}, \"mimeType\": \"image/png\" }}"
                ));
                let tex_idx = textures_json.len();
                textures_json.push(format!("    {{ \"sampler\": 0, \"source\": {img_idx} }}"));
                let _ = write!(normal_tex_json, ",\n      \"normalTexture\": {{ \"index\": {tex_idx} }}");
            }
            materials_json.push(format!(
                "    {{\n      \"name\": \"{}\",\n      \"pbrMetallicRoughness\": {{\n        \"baseColorFactor\": [{:.4}, {:.4}, {:.4}, {:.4}],\n        \"metallicFactor\": {:.4},\n        \"roughnessFactor\": {:.4}{pbr_extras}\n      }}{normal_tex_json},\n      \"doubleSided\": true\n    }}",
                m.name,
                m.base_color_factor[0],
                m.base_color_factor[1],
                m.base_color_factor[2],
                m.base_color_factor[3],
                m.metallic_factor,
                m.roughness_factor
            ));
        }

        // Animations
        let mut animations_json = Vec::new();
        for clip in animations {
            if clip.channels.is_empty() {
                continue;
            }
            let mut samplers = Vec::new();
            let mut channels = Vec::new();
            for ch in &clip.channels {
                if ch.times.is_empty() || ch.values.is_empty() {
                    continue;
                }
                let t_min = ch.times.iter().copied().fold(f32::INFINITY, f32::min);
                let t_max = ch.times.iter().copied().fold(f32::NEG_INFINITY, f32::max);
                pad4(&mut bin);
                let t_off = bin.len();
                for &t in &ch.times {
                    bin.extend_from_slice(bytemuck::bytes_of(&t));
                }
                let t_bv = push_view(&mut views, t_off, bin.len() - t_off, None);
                let t_acc = accessors.len();
                accessors.push(format!(
                    "    {{\n      \"bufferView\": {t_bv}, \"componentType\": 5126, \"count\": {}, \"type\": \"SCALAR\", \"min\": [{t_min:.6}], \"max\": [{t_max:.6}]\n    }}",
                    ch.times.len()
                ));

                let v_off = bin.len();
                for &val in &ch.values {
                    bin.extend_from_slice(bytemuck::bytes_of(&val));
                }
                let v_bv = push_view(&mut views, v_off, bin.len() - v_off, None);
                let v_acc = accessors.len();
                accessors.push(format!(
                    "    {{\n      \"bufferView\": {v_bv}, \"componentType\": 5126, \"count\": {}, \"type\": \"{}\"\n    }}",
                    ch.times.len(),
                    ch.path.accessor_type()
                ));

                let samp_idx = samplers.len();
                samplers.push(format!(
                    "        {{ \"input\": {t_acc}, \"interpolation\": \"LINEAR\", \"output\": {v_acc} }}"
                ));
                channels.push(format!(
                    "        {{ \"sampler\": {samp_idx}, \"target\": {{ \"node\": {}, \"path\": \"{}\" }} }}",
                    ch.node_index,
                    ch.path.as_gltf_str()
                ));
            }
            if !samplers.is_empty() {
                animations_json.push(format!(
                    "    {{\n      \"name\": \"{}\",\n      \"samplers\": [\n{}\n      ],\n      \"channels\": [\n{}\n      ]\n    }}",
                    clip.name,
                    samplers.join(",\n"),
                    channels.join(",\n")
                ));
            }
        }

        let mut scene_nodes_list = vec!["0".to_string()];
        let mut joint_nodes_json = String::new();
        let mut skins_json = String::new();
        if let Some(ibm) = ibm_acc {
            let mut joints_list = Vec::with_capacity(bones.len());
            for (b_idx, bone) in bones.iter().enumerate() {
                let node_idx = 1 + b_idx;
                let node_idx_str = node_idx.to_string();
                scene_nodes_list.push(node_idx_str.clone());
                joints_list.push(node_idx_str);
                let (scl, rot, tr) = bone.current_world_matrix.to_scale_rotation_translation();
                let _ = write!(
                    joint_nodes_json,
                    ",\n    {{\n      \"name\": \"{}\",\n      \"translation\": [{:.6}, {:.6}, {:.6}],\n      \"rotation\": [{:.6}, {:.6}, {:.6}, {:.6}],\n      \"scale\": [{:.6}, {:.6}, {:.6}]\n    }}",
                    bone.name,
                    tr.x, tr.y, tr.z,
                    rot.x, rot.y, rot.z, rot.w,
                    scl.x, scl.y, scl.z
                );
            }
            let _ = write!(
                skins_json,
                ",\n  \"skins\": [\n    {{\n      \"inverseBindMatrices\": {ibm},\n      \"joints\": [{}]\n    }}\n  ]",
                joints_list.join(", ")
            );
        }

        let textures_section = if textures_json.is_empty() {
            String::new()
        } else {
            format!(
                ",\n  \"samplers\": [ {{ \"magFilter\": 9729, \"minFilter\": 9987, \"wrapS\": 10497, \"wrapT\": 10497 }} ],\n  \"images\": [\n{}\n  ],\n  \"textures\": [\n{}\n  ]",
                images_json.join(",\n"),
                textures_json.join(",\n")
            )
        };
        let anim_section = if animations_json.is_empty() {
            String::new()
        } else {
            format!(",\n  \"animations\": [\n{}\n  ]", animations_json.join(",\n"))
        };
        let skin_prop = if ibm_acc.is_some() { ",\n      \"skin\": 0" } else { "" };

        let scene_nodes_str = scene_nodes_list.join(", ");
        let total_bin = bin.len();
        let json_str = format!(
            "{{\n  \"asset\": {{ \"version\": \"2.0\", \"generator\": \"Plumb 3D Studio\" }},\n  \"scene\": 0,\n  \"scenes\": [ {{ \"nodes\": [{scene_nodes_str}] }} ],\n  \"nodes\": [\n    {{ \"name\": \"{object_name}\", \"mesh\": 0{skin_prop} }}{joint_nodes_json}\n  ]{skins_json},\n  \"materials\": [\n{}\n  ],\n  \"meshes\": [\n    {{ \"name\": \"{object_name}\", \"primitives\": [\n{}\n    ] }}\n  ]{textures_section}{anim_section},\n  \"accessors\": [\n{}\n  ],\n  \"bufferViews\": [\n{}\n  ],\n  \"buffers\": [ {{ \"byteLength\": {total_bin} }} ]\n}}",
            materials_json.join(",\n"),
            primitives_json.join(",\n"),
            accessors.join(",\n"),
            views.join(",\n")
        );

        let mut json_bytes = json_str.into_bytes();
        while !json_bytes.len().is_multiple_of(4) {
            json_bytes.push(0x20);
        }
        pad4(&mut bin);

        let total_len = 12 + 8 + json_bytes.len() + 8 + bin.len();
        let mut glb = Vec::with_capacity(total_len);
        glb.extend_from_slice(&0x4654_6C67_u32.to_le_bytes());
        glb.extend_from_slice(&2_u32.to_le_bytes());
        glb.extend_from_slice(&(total_len as u32).to_le_bytes());
        glb.extend_from_slice(&(json_bytes.len() as u32).to_le_bytes());
        glb.extend_from_slice(&0x4E4F_534A_u32.to_le_bytes());
        glb.extend_from_slice(&json_bytes);
        glb.extend_from_slice(&(bin.len() as u32).to_le_bytes());
        glb.extend_from_slice(&0x004E_4942_u32.to_le_bytes());
        glb.extend_from_slice(&bin);
        glb
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_to_glb_full_when_textures_and_animation_should_embed_all_chunks() {
        let cube = Primitives::create_cube(2.0);
        let fake_png = [0x89_u8, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
        let mat = GlbMaterialSpec {
            name: "HeroMat",
            base_color_factor: [0.9, 0.2, 0.1, 1.0],
            metallic_factor: 0.2,
            roughness_factor: 0.4,
            base_color_png: Some(&fake_png),
            normal_png: Some(&fake_png),
        };
        let anim = GlbAnimationClip {
            name: "Idle".to_string(),
            channels: vec![GlbAnimationChannel {
                node_index: 0,
                path: GlbAnimationPath::Translation,
                times: vec![0.0, 1.0],
                values: vec![0.0, 0.0, 0.0, 0.0, 1.0, 0.0],
            }],
        };
        let bytes = cube.to_glb_full("Hero", &[mat], &[], &[anim]);
        assert_eq!(&bytes[0..4], b"glTF");
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.contains("\"TANGENT\""));
        assert!(text.contains("\"baseColorTexture\""));
        assert!(text.contains("\"normalTexture\""));
        assert!(text.contains("\"animations\""));
    }

    #[test]
    fn test_to_glb_full_when_skinned_should_attach_joint_nodes_to_scene_roots() {
        let mut cube = Primitives::create_cube(2.0);
        cube.add_vertex_group("Root");
        cube.add_vertex_group("Head");
        for vk in cube.vertices.keys().collect::<Vec<_>>() {
            cube.set_vertex_weight("Root", vk, 1.0);
        }
        let bones = vec![
            SkinBone::new("Root", core_math::Mat4::IDENTITY, core_math::Mat4::IDENTITY),
            SkinBone::new(
                "Head",
                core_math::Mat4::IDENTITY,
                core_math::Mat4::from_translation(core_math::Vec3::new(0.0, 1.5, 0.0)),
            ),
        ];
        let bytes = cube.to_glb_full("Character", &[], &bones, &[]);
        let text = String::from_utf8_lossy(&bytes);
        assert!(
            text.contains("\"scenes\": [ { \"nodes\": [0, 1, 2] } ]"),
            "expected all joint nodes in scenes[0].nodes"
        );
        assert!(text.contains("\"skins\""));
        assert!(text.contains("\"joints\": [1, 2]"));
    }
}
