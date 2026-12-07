use core_math::{vec3, Vec3};

/// Geometric primitives with exact signed distance fields f(p) <= 0
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SdfPrimitive {
    Sphere {
        radius: f32,
    },
    BoxExact {
        half_extents: Vec3,
    },
    Cylinder {
        radius: f32,
        half_height: f32,
    },
    Torus {
        major_radius: f32,
        minor_radius: f32,
    },
    Capsule {
        a: Vec3,
        b: Vec3,
        radius: f32,
    },
    Plane {
        normal: Vec3,
        offset: f32,
    },
    Mandelbulb {
        power: f32,
        iterations: u32,
        bailout: f32,
        radius: f32,
        color: [f32; 3],
    },
}

impl Default for SdfPrimitive {
    fn default() -> Self {
        Self::Sphere { radius: 1.0 }
    }
}

impl SdfPrimitive {
    /// Evaluates exact signed distance from point p to the primitive surface.
    /// Negative values are inside the solid, positive outside, zero on the boundary.
    pub fn distance(&self, p: Vec3) -> f32 {
        match *self {
            Self::Sphere { radius } => p.length() - radius,

            Self::BoxExact { half_extents } => {
                let q = vec3(p.x.abs(), p.y.abs(), p.z.abs()) - half_extents;
                let outside = vec3(q.x.max(0.0), q.y.max(0.0), q.z.max(0.0)).length();
                let inside = q.x.max(q.y).max(q.z).min(0.0);
                outside + inside
            }

            Self::Cylinder {
                radius,
                half_height,
            } => {
                let d_r = vec3(p.x, 0.0, p.z).length() - radius;
                let d_y = p.y.abs() - half_height;
                let outside = vec3(d_r.max(0.0), d_y.max(0.0), 0.0).length();
                let inside = d_r.max(d_y).min(0.0);
                outside + inside
            }

            Self::Torus {
                major_radius,
                minor_radius,
            } => {
                let q_x = vec3(p.x, 0.0, p.z).length() - major_radius;
                let q_y = p.y;
                (q_x * q_x + q_y * q_y).sqrt() - minor_radius
            }

            Self::Capsule { a, b, radius } => {
                let pa = p - a;
                let ba = b - a;
                let h = (pa.dot(ba) / ba.length_squared()).clamp(0.0, 1.0);
                (pa - ba * h).length() - radius
            }

            Self::Plane { normal, offset } => {
                let n = normal.normalize_or_zero();
                p.dot(n) + offset
            }

            Self::Mandelbulb {
                power,
                iterations,
                bailout,
                radius,
                ..
            } => {
                let params = crate::mandelbulb::MandelbulbParams {
                    power,
                    iterations,
                    bailout,
                    scale: radius,
                    resolution: 32,
                };
                crate::mandelbulb::evaluate_mandelbulb(p, &params).distance
            }
        }
    }
}
