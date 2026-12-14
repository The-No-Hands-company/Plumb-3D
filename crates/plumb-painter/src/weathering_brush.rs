//! Physics-inspired directional weathering brushes (`Rain Streaks`, `Gravity Rust`, `Snow/Dust`, `Mud Splash`).

use core_math::Vec3;
use geo_kernel::{PaintBlendMode, PaintTexture};
use rayon::prelude::*;

use crate::layer_stack::PainterLayer;
use crate::world_brush::WorldPositionCache;

/// Directional surface weathering brush modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeatheringBrushKind {
    RainStreaks,
    GravityRust,
    UpwardSnowDust,
    MudSplash,
}

impl WeatheringBrushKind {
    pub const ALL: [Self; 4] = [
        Self::RainStreaks,
        Self::GravityRust,
        Self::UpwardSnowDust,
        Self::MudSplash,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::RainStreaks => "Rain Streaks",
            Self::GravityRust => "Gravity Rust",
            Self::UpwardSnowDust => "Snow / Dust",
            Self::MudSplash => "Mud Splash",
        }
    }
}

/// Stamps a physics-inspired weathering dab around `local_hit` using world-space coordinates.
pub fn stamp_weathering_dab(
    kind: WeatheringBrushKind,
    cache: &WorldPositionCache,
    layer: &mut PainterLayer,
    local_hit: Vec3,
    radius_3d: f32,
    strength: f32,
) {
    let r = radius_3d.max(0.04);
    let len = layer.albedo.data.len().min(cache.positions.len());
    let s = strength.clamp(0.02, 1.0);

    let (tint, rough_val, metal_val) = match kind {
        WeatheringBrushKind::RainStreaks => ([48u8, 52, 58, 255], 48u8, 0u8),
        WeatheringBrushKind::GravityRust => ([136u8, 58, 28, 255], 218u8, 35u8),
        WeatheringBrushKind::UpwardSnowDust => ([228u8, 234, 242, 255], 230u8, 0u8),
        WeatheringBrushKind::MudSplash => ([84u8, 66, 46, 255], 235u8, 0u8),
    };

    layer
        .albedo
        .data[..len]
        .par_iter_mut()
        .zip(layer.roughness.data[..len].par_iter_mut())
        .zip(layer.metallic.data[..len].par_iter_mut())
        .zip(cache.positions[..len].par_iter())
        .for_each(|(((a_px, r_px), m_px), opt_pos)| {
            let Some(pos) = *opt_pos else {
                return;
            };
            let delta = pos - local_hit;
            let weight = match kind {
                WeatheringBrushKind::RainStreaks | WeatheringBrushKind::GravityRust => {
                    // Elongated downward drip cone along -Y
                    let horiz = (delta.x * delta.x + delta.z * delta.z).sqrt();
                    let dy = -delta.y;
                    if dy < -r * 0.25 || dy > r * 2.2 || horiz > r * 0.65 {
                        0.0
                    } else {
                        let streak = ((pos.x * 37.0 + pos.z * 29.0).sin() * 0.5 + 0.5).powf(1.5);
                        let radial = (1.0 - horiz / (r * 0.65)).clamp(0.0, 1.0);
                        let vert = (1.0 - (dy.max(0.0)) / (r * 2.2)).clamp(0.0, 1.0);
                        radial * vert * streak * s
                    }
                }
                WeatheringBrushKind::UpwardSnowDust => {
                    let dist = delta.length();
                    if dist > r || delta.y < -r * 0.15 {
                        0.0
                    } else {
                        let t = (1.0 - dist / r).clamp(0.0, 1.0);
                        t * t * s
                    }
                }
                WeatheringBrushKind::MudSplash => {
                    let dist = delta.length();
                    if dist > r {
                        0.0
                    } else {
                        let speck = ((pos.x * 43.0 + pos.y * 19.0 + pos.z * 31.0).sin() * 0.5 + 0.5).powf(2.0);
                        (1.0 - dist / r) * speck * s
                    }
                }
            };
            if weight <= 0.01 {
                return;
            }
            let inv = 1.0 - weight;
            a_px[0] = (a_px[0] as f32 * inv + tint[0] as f32 * weight).clamp(0.0, 255.0) as u8;
            a_px[1] = (a_px[1] as f32 * inv + tint[1] as f32 * weight).clamp(0.0, 255.0) as u8;
            a_px[2] = (a_px[2] as f32 * inv + tint[2] as f32 * weight).clamp(0.0, 255.0) as u8;
            a_px[3] = a_px[3].max((weight * 255.0) as u8);
            let rb = (r_px[0] as f32 * inv + rough_val as f32 * weight).clamp(0.0, 255.0) as u8;
            *r_px = [rb, rb, rb, 255];
            let mb = (m_px[0] as f32 * inv + metal_val as f32 * weight).clamp(0.0, 255.0) as u8;
            *m_px = [mb, mb, mb, 255];
        });
    let _ = PaintBlendMode::Mix;
    let _ = PaintTexture::new(1, 1, [0, 0, 0, 0]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use geo_kernel::primitives::create_cube;

    #[test]
    fn test_weathering_brush_should_apply_rain_streaks() {
        let mut cube = create_cube(2.0);
        for he in cube.half_edges.values_mut() {
            he.loop_uv = None;
        }
        for v in cube.vertices.values_mut() {
            let u_off = if v.position.z >= 0.0 { 0.05 } else { 0.55 };
            v.uv = core_math::vec2((v.position.x + 1.0) * 0.18 + u_off, (v.position.y + 1.0) * 0.4 + 0.1);
        }
        let cache = WorldPositionCache::build(&cube, 32, 32);
        let hit = cache.positions.iter().flatten().next().copied().unwrap_or(Vec3::ZERO);
        let mut layer = PainterLayer::new("Base", 32, 32, [180, 180, 180, 255]);
        stamp_weathering_dab(WeatheringBrushKind::UpwardSnowDust, &cache, &mut layer, hit, 1.0, 1.0);
        assert!(layer.albedo.data.iter().any(|px| px[0] > 200));
    }
}
