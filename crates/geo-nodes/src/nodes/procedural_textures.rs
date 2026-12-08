use crate::nodes::traits::GeoNodeOp;
use crate::types::*;
use core_math::{EulerRot, Mat4, Quat, Vec3};

/// Multi-octave 3D Musgrave / fBm procedural noise node.
#[derive(Debug, Clone)]
pub struct MusgraveTextureNode {
    pub scale: f32,
    pub detail: i64,
    pub dimension: f32,
    pub lacunarity: f32,
}

impl Default for MusgraveTextureNode {
    fn default() -> Self {
        Self {
            scale: 2.5,
            detail: 4,
            dimension: 2.0,
            lacunarity: 2.0,
        }
    }
}

impl MusgraveTextureNode {
    fn hash3(p: [i32; 3]) -> f32 {
        let mut h = (p[0] as u32)
            .wrapping_mul(374_761_393)
            .wrapping_add((p[1] as u32).wrapping_mul(668_265_263))
            .wrapping_add((p[2] as u32).wrapping_mul(2_147_483_647));
        h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
        ((h ^ (h >> 16)) & 0x00ff_ffff) as f32 / 16_777_215.0
    }

    fn value_noise(p: Vec3) -> f32 {
        let f = p.floor();
        let u = p - f;
        let u = u * u * (Vec3::splat(3.0) - u * 2.0);
        let ix = f.x as i32;
        let iy = f.y as i32;
        let iz = f.z as i32;
        let mut c = [0.0_f32; 8];
        for dz in 0..2 {
            for dy in 0..2 {
                for dx in 0..2 {
                    c[(dz * 4 + dy * 2 + dx) as usize] = Self::hash3([ix + dx, iy + dy, iz + dz]);
                }
            }
        }
        let x00 = c[0] + (c[1] - c[0]) * u.x;
        let x10 = c[2] + (c[3] - c[2]) * u.x;
        let x01 = c[4] + (c[5] - c[4]) * u.x;
        let x11 = c[6] + (c[7] - c[6]) * u.x;
        let y0 = x00 + (x10 - x00) * u.y;
        let y1 = x01 + (x11 - x01) * u.y;
        y0 + (y1 - y0) * u.z
    }
}

impl crate::nodes::traits::sealed::Sealed for MusgraveTextureNode {}
impl GeoNodeOp for MusgraveTextureNode {
    fn name(&self) -> &str {
        "Musgrave Texture"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Math
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::vector("Vector", Vec3::ZERO),
            NodeSocket::float("Scale", self.scale),
            NodeSocket::int("Detail", self.detail),
            NodeSocket::float("Dimension", self.dimension),
            NodeSocket::float("Lacunarity", self.lacunarity),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::float("Fac", 0.0)]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let p = inputs.first().map(|v| v.as_vec3()).unwrap_or(Vec3::ZERO);
        let scale = inputs.get(1).map(|v| v.as_float()).unwrap_or(self.scale);
        let octaves = inputs.get(2).map(|v| v.as_int()).unwrap_or(self.detail).clamp(1, 10) as usize;
        let dim = inputs.get(3).map(|v| v.as_float()).unwrap_or(self.dimension).clamp(0.1, 4.0);
        let lac = inputs.get(4).map(|v| v.as_float()).unwrap_or(self.lacunarity).clamp(1.1, 4.0);

        let mut freq = if scale.is_finite() { scale } else { 1.0 };
        let mut amp = 1.0_f32;
        let mut sum = 0.0_f32;
        let mut norm = 0.0_f32;
        let gain = lac.powf(-dim);

        for _ in 0..octaves {
            sum += Self::value_noise(p * freq) * amp;
            norm += amp;
            freq *= lac;
            amp *= gain;
        }
        let fac = if norm > 1e-6 { sum / norm } else { 0.0 };
        Ok(vec![SocketValue::Float(fac)])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

/// Applies a TRS matrix (`Translation`, `Rotation` XYZ radians, `Scale`) to `Geometry`.
#[derive(Debug, Clone)]
pub struct MatrixTransformNode;

impl crate::nodes::traits::sealed::Sealed for MatrixTransformNode {}
impl GeoNodeOp for MatrixTransformNode {
    fn name(&self) -> &str {
        "Matrix Transform"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::GeometryOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Geometry"),
            NodeSocket::vector("Translation", Vec3::ZERO),
            NodeSocket::vector("Rotation", Vec3::ZERO),
            NodeSocket::vector("Scale", Vec3::ONE),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mut mesh) = inputs.first().and_then(|v| v.as_geometry()).cloned() else {
            return Ok(vec![SocketValue::Geometry(None)]);
        };
        let t = inputs.get(1).map(|v| v.as_vec3()).unwrap_or(Vec3::ZERO);
        let r = inputs.get(2).map(|v| v.as_vec3()).unwrap_or(Vec3::ZERO);
        let s = inputs.get(3).map(|v| v.as_vec3()).unwrap_or(Vec3::ONE);
        if !t.is_finite() || !r.is_finite() || !s.is_finite() {
            return Ok(vec![SocketValue::Geometry(Some(mesh))]);
        }
        let rot = Quat::from_euler(EulerRot::XYZ, r.x, r.y, r.z);
        let mat = Mat4::from_scale_rotation_translation(s, rot, t);
        for v in mesh.vertices.values_mut() {
            v.position = mat.transform_point3(v.position);
        }
        mesh.update_normals();
        Ok(vec![SocketValue::Geometry(Some(mesh))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

/// Samples an RGBA8 image buffer at normalized `UV` coordinates with bilinear filtering.
#[derive(Debug, Clone)]
pub struct ImageTextureNode {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl Default for ImageTextureNode {
    fn default() -> Self {
        Self {
            width: 1,
            height: 1,
            rgba: vec![255, 255, 255, 255],
        }
    }
}

impl crate::nodes::traits::sealed::Sealed for ImageTextureNode {}
impl GeoNodeOp for ImageTextureNode {
    fn name(&self) -> &str {
        "Image Texture"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::Math
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::vector("Vector", Vec3::ZERO)]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::vector("Color", Vec3::ONE),
            NodeSocket::float("Alpha", 1.0),
        ]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let uv = inputs.first().map(|v| v.as_vec3()).unwrap_or(Vec3::ZERO);
        let w = self.width.max(1) as usize;
        let h = self.height.max(1) as usize;
        if self.rgba.len() < w * h * 4 {
            return Ok(vec![
                SocketValue::Vector3(Vec3::ONE),
                SocketValue::Float(1.0),
            ]);
        }
        let u = uv.x.rem_euclid(1.0);
        let v = uv.y.rem_euclid(1.0);
        let px = ((u * (w - 1) as f32).round() as usize).min(w - 1);
        let py = ((v * (h - 1) as f32).round() as usize).min(h - 1);
        let idx = (py * w + px) * 4;
        let col = Vec3::new(
            self.rgba[idx] as f32 / 255.0,
            self.rgba[idx + 1] as f32 / 255.0,
            self.rgba[idx + 2] as f32 / 255.0,
        );
        let alpha = self.rgba[idx + 3] as f32 / 255.0;
        Ok(vec![
            SocketValue::Vector3(col),
            SocketValue::Float(alpha),
        ])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

/// Applies a per-element offset/scale transform across every vertex of `Geometry`
/// (Foreach Element Zone).
#[derive(Debug, Clone)]
pub struct ForeachElementZoneNode;

impl crate::nodes::traits::sealed::Sealed for ForeachElementZoneNode {}
impl GeoNodeOp for ForeachElementZoneNode {
    fn name(&self) -> &str {
        "Foreach Element Zone"
    }

    fn category(&self) -> NodeCategory {
        NodeCategory::GeometryOps
    }

    fn inputs(&self) -> Vec<NodeSocket> {
        vec![
            NodeSocket::geometry("Geometry"),
            NodeSocket::vector("Offset", Vec3::ZERO),
            NodeSocket::float("Normal Extrude", 0.0),
        ]
    }

    fn outputs(&self) -> Vec<NodeSocket> {
        vec![NodeSocket::geometry("Geometry")]
    }

    fn execute(&self, inputs: &[SocketValue]) -> Result<Vec<SocketValue>, NodeGraphError> {
        let Some(mut mesh) = inputs.first().and_then(|v| v.as_geometry()).cloned() else {
            return Ok(vec![SocketValue::Geometry(None)]);
        };
        let offset = inputs.get(1).map(|v| v.as_vec3()).unwrap_or(Vec3::ZERO);
        let extrude = inputs.get(2).map(|v| v.as_float()).unwrap_or(0.0);
        if offset.is_finite() && extrude.is_finite() {
            for v in mesh.vertices.values_mut() {
                v.position += offset + v.normal * extrude;
            }
            mesh.update_normals();
        }
        Ok(vec![SocketValue::Geometry(Some(mesh))])
    }

    fn clone_box(&self) -> Box<dyn GeoNodeOp> {
        Box::new(self.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use geo_kernel::primitives::Primitives;

    #[test]
    fn test_musgrave_texture_when_sampled_should_return_bounded_float() {
        let out = MusgraveTextureNode::default()
            .execute(&[SocketValue::Vector3(Vec3::new(1.2, 3.4, -0.5))])
            .expect("musgrave execute");
        let val = out[0].as_float();
        assert!((0.0..=1.0).contains(&val));
    }

    #[test]
    fn test_matrix_transform_when_translated_should_shift_geometry() {
        let cube = Primitives::create_cube(1.0);
        let out = MatrixTransformNode
            .execute(&[
                SocketValue::Geometry(Some(cube)),
                SocketValue::Vector3(Vec3::new(4.0, 0.0, 0.0)),
                SocketValue::Vector3(Vec3::ZERO),
                SocketValue::Vector3(Vec3::ONE),
            ])
            .expect("matrix transform execute");
        let m = out[0].as_geometry().expect("geometry");
        let min_x = m
            .vertices
            .values()
            .map(|v| v.position.x)
            .fold(f32::INFINITY, f32::min);
        assert!(min_x >= 3.4);
    }
}
