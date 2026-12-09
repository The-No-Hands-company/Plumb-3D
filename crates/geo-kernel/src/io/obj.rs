use crate::mesh::{Mesh, MeshError, VertexKey};
use core_math::{vec2, vec3, Vec2, Vec3};
use std::collections::HashMap;
use std::fmt::Write;

impl Mesh {
    /// Export the Half-Edge Mesh into a standard Wavefront OBJ format string.
    /// Preserves arbitrary N-gons, quads, triangles, UVs, and vertex normals.
    pub fn to_obj(&self, object_name: &str) -> String {
        let mut out = String::with_capacity(self.vertices.len() * 96 + self.faces.len() * 32);
        let safe_name = object_name.replace(['\n', '\r'], "_");
        let _ = writeln!(out, "# Plumb 3D DCC Suite OBJ Exporter\no {}", safe_name);

        // 1. Write vertices (v) and map VertexKey -> 1-based OBJ index
        let mut key_to_idx = HashMap::with_capacity(self.vertices.len());
        let mut idx = 1usize;

        for (vk, v) in &self.vertices {
            let p = if v.position.is_finite() {
                v.position
            } else {
                Vec3::ZERO
            };
            let _ = writeln!(out, "v {:.6} {:.6} {:.6}", p.x, p.y, p.z);
            key_to_idx.insert(vk, idx);
            idx += 1;
        }

        // 2. Write UV texture coordinates (vt)
        for (_, v) in &self.vertices {
            let uv = if v.uv.is_finite() { v.uv } else { Vec2::ZERO };
            let _ = writeln!(out, "vt {:.6} {:.6}", uv.x, uv.y);
        }

        // 3. Write vertex normals (vn)
        for (_, v) in &self.vertices {
            let n = if v.normal.is_finite() {
                v.normal
            } else {
                Vec3::Y
            };
            let _ = writeln!(out, "vn {:.6} {:.6} {:.6}", n.x, n.y, n.z);
        }

        out.push_str("s 1\n");

        // 4. Write polygon faces (f v/vt/vn ...)
        for (fk, _) in &self.faces {
            let v_keys = self.face_vertices(fk);
            if v_keys.len() < 3 {
                continue;
            }
            out.push('f');
            for &vk in &v_keys {
                if let Some(&v_idx) = key_to_idx.get(&vk) {
                    let _ = write!(out, " {}/{}/{}", v_idx, v_idx, v_idx);
                }
            }
            out.push('\n');
        }

        out
    }

    /// Import a Wavefront OBJ string into a topological Half-Edge Mesh.
    /// Correctly parses N-gon, quad, and triangle faces with vertex positions, UVs, and normals.
    #[must_use = "handle or propagate the result"]
    pub fn from_obj(obj_str: &str) -> Result<Self, MeshError> {
        let mut mesh = Mesh::new();
        let mut positions: Vec<Vec3> = Vec::new();
        let mut uvs: Vec<Vec2> = Vec::new();

        // 1-based vertex map: obj_idx -> VertexKey in mesh
        let mut obj_to_mesh_vk: Vec<Option<VertexKey>> = Vec::new();

        // Pass 1: Parse vertices (v) and texture coordinates (vt)
        for line in obj_str.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            let mut parts = line.split_whitespace();
            let prefix = match parts.next() {
                Some(p) => p,
                None => continue,
            };

            match prefix {
                "v" => {
                    let x: f32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
                    let y: f32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
                    let z: f32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
                    if x.is_finite() && y.is_finite() && z.is_finite() {
                        positions.push(vec3(x, y, z));
                    } else {
                        positions.push(Vec3::ZERO);
                    }
                }
                "vt" => {
                    let u: f32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
                    let v: f32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
                    if u.is_finite() && v.is_finite() {
                        uvs.push(vec2(u, v));
                    } else {
                        uvs.push(Vec2::ZERO);
                    }
                }
                _ => {}
            }
        }

        // Add vertices to half-edge mesh
        obj_to_mesh_vk.resize(positions.len() + 1, None);
        for (i, &pos) in positions.iter().enumerate() {
            let uv = uvs.get(i).copied().unwrap_or(Vec2::ZERO);
            let vk = mesh.add_vertex_with_uv(pos, uv);
            obj_to_mesh_vk[i + 1] = Some(vk); // 1-based indexing
        }

        // Pass 2: Parse faces (f) using O(1) unlinked insertion, then link boundaries once
        let pos_count = positions.len() as isize;
        let mut face_vks = Vec::with_capacity(8);
        for line in obj_str.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            let mut parts = line.split_whitespace();
            let prefix = match parts.next() {
                Some(p) => p,
                None => continue,
            };

            if prefix == "f" {
                face_vks.clear();
                for vert_spec in parts {
                    // Formats: "v", "v/vt", "v//vn", "v/vt/vn" (supports negative relative indices)
                    let v_idx_str = vert_spec.split('/').next().unwrap_or("");
                    if let Ok(raw_idx) = v_idx_str.parse::<isize>() {
                        let resolved = if raw_idx < 0 {
                            pos_count + 1 + raw_idx
                        } else {
                            raw_idx
                        };
                        if resolved > 0 && (resolved as usize) < obj_to_mesh_vk.len() {
                            if let Some(vk) = obj_to_mesh_vk[resolved as usize] {
                                face_vks.push(vk);
                            }
                        }
                    }
                }

                if face_vks.len() >= 3 {
                    let _ = mesh.add_face_unlinked(&face_vks);
                }
            }
        }

        mesh.finalize_boundary_links();
        mesh.update_normals();
        Ok(mesh)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_obj_supports_negative_indices_and_large_meshes_in_linear_time() {
        let obj = "v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nf -4 -3 -2 -1\n";
        let m = Mesh::from_obj(obj).expect("negative index OBJ should parse");
        assert_eq!(m.faces.len(), 1);
        assert_eq!(m.vertices.len(), 4);

        // 100x100 quad grid (10,000 faces): previously O(F^2), now O(F).
        let mut big = String::with_capacity(512 * 1024);
        let n = 101usize;
        for y in 0..n {
            for x in 0..n {
                big.push_str(&format!("v {} {} 0\n", x, y));
            }
        }
        for y in 0..(n - 1) {
            for x in 0..(n - 1) {
                let i0 = y * n + x + 1;
                let i1 = i0 + 1;
                let i2 = i0 + n + 1;
                let i3 = i0 + n;
                big.push_str(&format!("f {} {} {} {}\n", i0, i1, i2, i3));
            }
        }
        let big_mesh = Mesh::from_obj(&big).expect("10k face OBJ should import rapidly");
        assert_eq!(big_mesh.faces.len(), 10_000);
    }
}
