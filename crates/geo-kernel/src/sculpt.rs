use crate::mesh::{Mesh, VertexKey};
use core_math::Vec3;

/// Available sculpt brush types (Blender / Maya / ZBrush style)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SculptBrush {
    /// Displaces vertices outward/inward along the hit surface normal
    Draw,
    /// Displaces vertices outward/inward along each vertex's individual normal
    Inflate,
    /// Laplacian smoothing towards neighboring 1-ring centroid
    Smooth,
    /// Projects vertices towards the local hit tangent plane to create planar flats
    Flatten,
    /// Translates vertices along an arbitrary 3D drag vector
    Grab,
    /// Pulls vertices radially inward toward the brush center (or pushes outward if inverted)
    Pinch,
    /// Carves a sharp groove or ridge by displacing along normal and pinching laterally
    Crease,
    /// Pulls geometry along cursor motion, dynamically extruding forms
    SnakeHook,
    /// Builds up volume clamped to an offset plane like physical clay
    Clay,
    /// Layered clay buildup with sharp rectangular chisel borders
    ClayBuildup,
    /// Aggressively shaves surface peaks toward a cutting angle
    Scrape,
    /// Bilateral surface polish that preserves sharp feature boundaries
    Polish,
    /// Real-time cloth simulation brush creating localized wrinkles and compression folds
    Cloth,
    /// Paints an immutable mask pinning vertices from deformation
    Mask,
    /// Adapts the cutting plane to surface curvature to dynamically trim high peaks
    TrimDynamic,
    /// Strictly clips all geometry above a fixed brush hit-plane to that plane level
    TrimFlat,
    /// Paints a radial gradient mask: full intensity at center, zero at brush edge
    GradientMask,
    /// Uniform mask flood-fill across all vertices within the brush radius
    FloodFillMask,
    /// Organic spherical dome bulge projecting radially from a subsurface center
    Blob,
    /// Volume-preserving elastic grab/move brush (Kelvinlets-inspired)
    ElasticMove,
    /// Directional square-tipped clay strips brush for crisp anatomical forms
    ClayStrips,
    /// Tangential topology relaxation sliding vertices along the surface without volume loss
    SlideRelax,
    /// Rotates vertices around the brush surface normal (spiral/swirl deformation)
    Twist,
    /// Tangentially nudges/slides vertices along the local surface plane
    Nudge,
    /// Builds a uniform bounded-height clay layer without over-accumulating on overlap
    Layer,
    /// Directional smear/smudge brush flattening slightly while dragging tangentially
    Thumb,
    /// Raises concave valleys below the local tangent plane (complement to Scrape)
    Fill,
    /// Dual-plane angled scrape creating crisp stylized bevels and faceted planes
    MultiPlaneScrape,
    /// Razor-sharp crease/panel-line carving with lateral pinch and squared falloff
    DrawSharp,
    /// Procedural 3D spatial noise displacement along vertex normals
    DisplaceNoise,
}

/// Falloff curves for sculpt brushes
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrushFalloff {
    /// Smoothstep cubic curve: (1 - t)^2 * (3 - 2t)
    Smooth,
    /// Spherical dome curve: sqrt(1 - t^2)
    Spherical,
    /// Linear decline: 1 - t
    Linear,
    /// Sharp tip: (1 - t)^3
    Sharp,
    /// Hard flat plateau: 1.0 inside brush radius
    Constant,
    /// Smooth bell-curve airbrush falloff: exp(-4.5 * t^2)
    Gaussian,
    /// Needle-sharp peak with wide soft skirt: 1 - sqrt(t)
    Root,
}

/// Procedural and sampled alpha texture for sculpting brushes (ZBrush Alphas / Stencils)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BrushAlphaTexture {
    #[default]
    None,
    Tile,
    Scales,
    Noise,
    Leather,
    ChippedStone,
    Knurl,
    Pores,
    Bark,
    HexGrid,
}

impl BrushAlphaTexture {
    #[inline]
    pub fn evaluate(&self, u: f32, v: f32) -> f32 {
        match self {
            Self::None => 1.0,
            Self::Tile => {
                let su = (u * 6.0).sin();
                let sv = (v * 6.0).sin();
                (su * sv).abs().clamp(0.15, 1.0)
            }
            Self::Scales => {
                let r = (u * u + v * v).sqrt() * 8.0;
                let angle = v.atan2(u) * 5.0;
                ((r.sin() + angle.cos()) * 0.5 + 0.5).clamp(0.1, 1.0)
            }
            Self::Noise => {
                let n = ((u * 12.34 + v * 56.78).sin() * 43758.547).fract();
                0.25 + 0.75 * n.abs()
            }
            Self::Leather => {
                let cell_u = (u * 10.0).fract() - 0.5;
                let cell_v = (v * 10.0).fract() - 0.5;
                let dist = (cell_u * cell_u + cell_v * cell_v).sqrt();
                (1.0 - (dist * 2.0).clamp(0.0, 1.0)).powf(1.4)
            }
            Self::ChippedStone => {
                let a = ((u * 7.0 + v * 3.0).sin() * 1.5).cos().abs();
                let b = ((u * -3.0 + v * 7.0).cos() * 1.5).sin().abs();
                (a * b).clamp(0.1, 1.0)
            }
            Self::Knurl => {
                let d1 = (u + v) * 14.0;
                let d2 = (u - v) * 14.0;
                (d1.sin() * d2.sin()).abs().clamp(0.05, 1.0)
            }
            Self::Pores => {
                let high_freq = ((u * 34.5 + v * 56.7).sin() * 12345.67).fract();
                let mask = (1.0 - (u * u + v * v).sqrt()).clamp(0.0, 1.0);
                (high_freq.abs().powf(2.0) * mask).clamp(0.0, 1.0)
            }
            Self::Bark => {
                let ridge = ((u * 14.0 + (v * 3.0).sin() * 1.5).sin() * 0.5 + 0.5).powf(1.4);
                let grain = (u * 40.0 + v * 6.0).cos() * 0.5 + 0.5;
                (ridge * 0.75 + grain * 0.25).clamp(0.1, 1.0)
            }
            Self::HexGrid => {
                let q = u * 6.0;
                let r = v * 6.0;
                let hex = ((q * 1.732_05 + r).sin().abs()
                    + (q * 1.732_05 - r).sin().abs()
                    + (2.0 * r).sin().abs())
                    / 3.0;
                hex.clamp(0.15, 1.0)
            }
        }
    }
}

impl BrushFalloff {
    #[inline]
    pub fn evaluate(&self, normalized_dist: f32) -> f32 {
        let t = normalized_dist.clamp(0.0, 1.0);
        match self {
            BrushFalloff::Smooth => {
                let mt = 1.0 - t;
                mt * mt * (3.0 - 2.0 * mt)
            }
            BrushFalloff::Spherical => (1.0 - t * t).max(0.0).sqrt(),
            BrushFalloff::Linear => 1.0 - t,
            BrushFalloff::Sharp => {
                let mt = 1.0 - t;
                mt * mt * mt
            }
            BrushFalloff::Constant => if t < 1.0 { 1.0 } else { 0.0 },
            BrushFalloff::Gaussian => (-4.5 * t * t).exp(),
            BrushFalloff::Root => (1.0 - t.sqrt()).max(0.0),
        }
    }
}

/// Sculpt brush configuration settings
#[derive(Debug, Clone, Copy)]
pub struct SculptSettings {
    pub brush: SculptBrush,
    pub radius: f32,
    pub strength: f32,
    pub falloff: BrushFalloff,
    pub alpha: BrushAlphaTexture,
    /// When true, inverts the stroke (e.g. Draw indents instead of extrudes, Deflate instead of Inflate)
    pub invert: bool,
    /// When true, ignores back-facing surfaces to prevent distorting thin geometry
    pub automask_backface: bool,
    /// When true, damps deformation in high-concavity crevices
    pub automask_cavity: bool,
    /// Post-stroke Laplacian smoothing blend factor (0.0 = off, 1.0 = max)
    pub auto_smooth: f32,
    /// Dab spacing along drag strokes as a fraction of brush radius (0.05..=1.0)
    pub stroke_spacing: f32,
}

impl Default for SculptSettings {
    fn default() -> Self {
        Self {
            brush: SculptBrush::Draw,
            radius: 0.5,
            strength: 0.35,
            falloff: BrushFalloff::Smooth,
            alpha: BrushAlphaTexture::None,
            invert: false,
            automask_backface: false,
            automask_cavity: false,
            auto_smooth: 0.0,
            stroke_spacing: 0.28,
        }
    }
}

/// Lazy-mouse stroke damping stabilizer (ZBrush / Blender LazyMouse)
#[derive(Debug, Clone, Copy)]
pub struct LazyMouse {
    pub enabled: bool,
    /// Distance of the trailing rope in world units
    pub radius: f32,
    /// Damping interpolation factor (0.01 = heavy damping, 1.0 = instant tracking)
    pub elasticity: f32,
    /// Current stabilized brush anchor point
    pub current_pos: Option<Vec3>,
}

impl Default for LazyMouse {
    fn default() -> Self {
        Self {
            enabled: false,
            radius: 0.2,
            elasticity: 0.15,
            current_pos: None,
        }
    }
}

impl LazyMouse {
    /// Updates the lazy mouse position given a raw cursor coordinate.
    /// Returns the stabilized point and the trailing direction vector.
    pub fn update(&mut self, target_pos: Vec3) -> (Vec3, Vec3) {
        if !self.enabled {
            self.current_pos = Some(target_pos);
            return (target_pos, Vec3::ZERO);
        }

        let cur = match self.current_pos {
            Some(p) => p,
            None => {
                self.current_pos = Some(target_pos);
                return (target_pos, Vec3::ZERO);
            }
        };

        let delta = target_pos - cur;
        let dist = delta.length();

        if dist > self.radius {
            let dir = delta / dist;
            let excess = dist - self.radius;
            let step = dir * (excess * self.elasticity.clamp(0.01, 1.0));
            let new_pos = cur + step;
            self.current_pos = Some(new_pos);
            (new_pos, dir)
        } else {
            (cur, Vec3::ZERO)
        }
    }

    /// Resets the lazy mouse stroke tracker at stroke start or mouse release.
    pub fn reset(&mut self) {
        self.current_pos = None;
    }
}

impl Mesh {
    /// Apply a single brush step at `hit_point` with surface `hit_normal`.
    /// `motion_delta` is used by the `Grab` brush to translate vertices along the cursor stroke.
    pub fn apply_sculpt_brush(
        &mut self,
        hit_point: Vec3,
        hit_normal: Vec3,
        settings: &SculptSettings,
        motion_delta: Option<Vec3>,
    ) -> usize {
        // Delegate advanced brush variants to sculpt_advanced.rs
        let is_advanced = matches!(
            settings.brush,
            SculptBrush::TrimDynamic
                | SculptBrush::TrimFlat
                | SculptBrush::GradientMask
                | SculptBrush::FloodFillMask
                | SculptBrush::Blob
                | SculptBrush::ElasticMove
                | SculptBrush::ClayStrips
                | SculptBrush::SlideRelax
                | SculptBrush::Twist
                | SculptBrush::Nudge
                | SculptBrush::Layer
                | SculptBrush::Thumb
                | SculptBrush::Fill
                | SculptBrush::MultiPlaneScrape
                | SculptBrush::DrawSharp
                | SculptBrush::DisplaceNoise
        );
        if is_advanced {
            let count = self.apply_advanced_brush_step(hit_point, hit_normal, settings, motion_delta);
            if count > 0 && settings.auto_smooth > 1e-4 && !matches!(
                settings.brush,
                SculptBrush::SlideRelax | SculptBrush::GradientMask | SculptBrush::FloodFillMask
            ) {
                let smooth_affected = self.gather_sculpt_affected(hit_point, hit_normal, settings);
                self.smooth_affected_region(&smooth_affected, (settings.auto_smooth * settings.strength).clamp(0.0, 1.0));
                self.update_normals_region(hit_point, settings.radius.max(1e-4) * 1.5);
            }
            return count;
        }

        let r = settings.radius.max(1e-4);
        let sign = if settings.invert { -1.0 } else { 1.0 };
        let str_mag = settings.strength;
        let affected = self.gather_sculpt_affected(hit_point, hit_normal, settings);

        if affected.is_empty() {
            return 0;
        }

        let count = affected.len();

        match settings.brush {
            SculptBrush::Draw => {
                let disp = hit_normal * (str_mag * sign * 0.1);
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        v.position += disp * weight;
                    }
                }
            }
            SculptBrush::Inflate => {
                for &(vk, _, weight) in &affected {
                    let v_norm = self.vertices[vk].normal;
                    let disp = v_norm * (str_mag * sign * 0.1 * weight);
                    if let Some(v) = self.vertices.get_mut(vk) {
                        v.position += disp;
                    }
                }
            }
            SculptBrush::Smooth => {
                self.smooth_affected_region(&affected, str_mag);
            }
            SculptBrush::Flatten => {
                // Project vertices towards the tangent plane passing through hit_point with hit_normal
                let plane_point = hit_point;
                let plane_normal = hit_normal;

                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let dist_to_plane = (v.position - plane_point).dot(plane_normal);
                        let alpha = (str_mag * weight).clamp(0.0, 1.0);
                        v.position -= plane_normal * (dist_to_plane * alpha);
                    }
                }
            }
            SculptBrush::Grab => {
                let drag = motion_delta.unwrap_or(Vec3::ZERO) * sign;
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        v.position += drag * weight;
                    }
                }
            }
            SculptBrush::Pinch => {
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let to_center = hit_point - v.position;
                        let disp = to_center * (str_mag * sign * 0.2 * weight);
                        v.position += disp;
                    }
                }
            }
            SculptBrush::Crease => {
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let norm_disp = -hit_normal * (str_mag * sign * 0.12 * weight);
                        let to_center = hit_point - v.position;
                        let lateral = to_center - hit_normal * to_center.dot(hit_normal);
                        let lateral_disp = lateral * (str_mag * 0.2 * weight * sign);
                        v.position += norm_disp + lateral_disp;
                    }
                }
            }
            SculptBrush::SnakeHook => {
                let drag = motion_delta.unwrap_or(Vec3::ZERO) * sign;
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let factor = weight * weight * (3.0 - 2.0 * weight);
                        v.position += drag * factor * (1.0 + str_mag * 0.5);
                    }
                }
            }
            SculptBrush::Clay => {
                let clay_offset = hit_normal * (str_mag * sign * 0.15);
                let plane_point = hit_point + clay_offset;
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let dist_to_plane = (plane_point - v.position).dot(hit_normal);
                        if (sign >= 0.0 && dist_to_plane > 0.0)
                            || (sign < 0.0 && dist_to_plane < 0.0)
                        {
                            let alpha = (str_mag * weight).clamp(0.0, 1.0);
                            v.position += hit_normal * (dist_to_plane * alpha);
                        }
                    }
                }
            }
            SculptBrush::ClayBuildup => {
                let clay_offset = hit_normal * (str_mag * sign * 0.18);
                let plane_point = hit_point + clay_offset;
                for &(vk, dist, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let dist_to_plane = (plane_point - v.position).dot(hit_normal);
                        if (sign >= 0.0 && dist_to_plane > 0.0)
                            || (sign < 0.0 && dist_to_plane < 0.0)
                        {
                            let profile = if dist / r < 0.65 {
                                1.0
                            } else {
                                (1.0 - (dist / r - 0.65) / 0.35).max(0.0)
                            };
                            let alpha = (str_mag * weight * profile).clamp(0.0, 1.0);
                            v.position += hit_normal * (dist_to_plane * alpha);
                        }
                    }
                }
            }
            SculptBrush::Scrape => {
                let plane_point = hit_point;
                let plane_normal = hit_normal;
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let dist_to_plane = (v.position - plane_point).dot(plane_normal);
                        if dist_to_plane > 0.0 {
                            let alpha = (str_mag * weight).clamp(0.0, 1.0);
                            v.position -= plane_normal * (dist_to_plane * alpha);
                        }
                    }
                }
            }
            SculptBrush::Polish => {
                let mut target_positions: Vec<(VertexKey, Vec3)> = Vec::with_capacity(count);
                for &(vk, _, weight) in &affected {
                    let v = &self.vertices[vk];
                    let alignment = v.normal.dot(hit_normal).max(0.0);
                    let mut neighbor_sum = Vec3::ZERO;
                    let mut neighbor_count = 0;
                    for &he_key in &v.half_edges {
                        if let Some(he) = self.half_edges.get(he_key) {
                            if let Some(nv) = self.vertices.get(he.target) {
                                neighbor_sum += nv.position;
                                neighbor_count += 1;
                            }
                        }
                    }
                    if neighbor_count > 0 {
                        let avg_pos = neighbor_sum / neighbor_count as f32;
                        let alpha = (str_mag * weight * alignment).clamp(0.0, 1.0);
                        let smoothed = v.position * (1.0 - alpha) + avg_pos * alpha;
                        target_positions.push((vk, smoothed));
                    }
                }
                for (vk, smoothed) in target_positions {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        v.position = smoothed;
                    }
                }
            }
            SculptBrush::Cloth => {
                let drag = motion_delta.unwrap_or(hit_normal * 0.1);
                let drag_dir = if drag.length_squared() > 1e-6 {
                    drag.normalize()
                } else {
                    Vec3::X
                };
                let ripple_axis = hit_normal.cross(drag_dir).normalize();
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        let phase = (v.position - hit_point).dot(drag_dir)
                            * (std::f32::consts::PI * 4.0 / r);
                        let wrinkle = hit_normal * (phase.sin() * str_mag * sign * 0.08 * weight);
                        let pinch = -ripple_axis * (phase.cos() * str_mag * 0.04 * weight);
                        v.position += wrinkle + pinch;
                    }
                }
            }
            SculptBrush::Mask => {
                let mask_delta = str_mag * sign;
                for &(vk, _, weight) in &affected {
                    if let Some(v) = self.vertices.get_mut(vk) {
                        v.sculpt_mask = (v.sculpt_mask + mask_delta * weight).clamp(0.0, 1.0);
                    }
                }
            }
            // Advanced variants are handled by the early-return delegation above.
            SculptBrush::TrimDynamic
            | SculptBrush::TrimFlat
            | SculptBrush::GradientMask
            | SculptBrush::FloodFillMask
            | SculptBrush::Blob
            | SculptBrush::ElasticMove
            | SculptBrush::ClayStrips
            | SculptBrush::SlideRelax
            | SculptBrush::Twist
            | SculptBrush::Nudge
            | SculptBrush::Layer
            | SculptBrush::Thumb
            | SculptBrush::Fill
            | SculptBrush::MultiPlaneScrape
            | SculptBrush::DrawSharp
            | SculptBrush::DisplaceNoise => unreachable!(),
        }

        if settings.auto_smooth > 1e-4 && !matches!(settings.brush, SculptBrush::Smooth | SculptBrush::Mask) {
            self.smooth_affected_region(&affected, (settings.auto_smooth * str_mag).clamp(0.0, 1.0));
        }
        self.update_normals_region(hit_point, r * 1.5);
        count
    }

    /// Inverts the sculpt mask across all vertices (Blender Ctrl+I in Sculpt Mode).
    pub fn invert_sculpt_mask(&mut self) {
        for v in self.vertices.values_mut() {
            v.sculpt_mask = (1.0 - v.sculpt_mask).clamp(0.0, 1.0);
        }
    }

    /// Clears the sculpt mask across all vertices (Blender Alt+M in Sculpt Mode).
    pub fn clear_sculpt_mask(&mut self) {
        for v in self.vertices.values_mut() {
            v.sculpt_mask = 0.0;
        }
    }

    /// Smooths the sculpt mask across 1-ring neighbors for soft feathered boundaries.
    pub fn smooth_sculpt_mask(&mut self, factor: f32) {
        let f = factor.clamp(0.0, 1.0);
        let mut smoothed_masks: Vec<(VertexKey, f32)> = Vec::with_capacity(self.vertices.len());
        for (vk, v) in &self.vertices {
            let mut neighbor_sum = 0.0;
            let mut count = 0;
            for &he_key in &v.half_edges {
                if let Some(he) = self.half_edges.get(he_key) {
                    if let Some(nv) = self.vertices.get(he.target) {
                        neighbor_sum += nv.sculpt_mask;
                        count += 1;
                    }
                }
            }
            if count > 0 {
                let avg = neighbor_sum / count as f32;
                smoothed_masks.push((vk, v.sculpt_mask * (1.0 - f) + avg * f));
            }
        }
        for (vk, mask) in smoothed_masks {
            if let Some(v) = self.vertices.get_mut(vk) {
                v.sculpt_mask = mask.clamp(0.0, 1.0);
            }
        }
    }

    /// Sets an individual vertex's sculpt mask weight.
    pub fn set_vertex_sculpt_mask(&mut self, vk: VertexKey, mask: f32) {
        if let Some(v) = self.vertices.get_mut(vk) {
            v.sculpt_mask = mask.clamp(0.0, 1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_brush_alpha_textures() {
        assert_eq!(BrushAlphaTexture::None.evaluate(0.5, 0.5), 1.0);
        assert!((0.1..=1.0).contains(&BrushAlphaTexture::Tile.evaluate(0.2, 0.3)));
        assert!((0.05..=1.0).contains(&BrushAlphaTexture::Scales.evaluate(0.1, 0.2)));
        assert!((0.25..=1.0).contains(&BrushAlphaTexture::Noise.evaluate(0.4, 0.7)));
        assert!((0.1..=1.0).contains(&BrushAlphaTexture::Bark.evaluate(0.3, 0.2)));
        assert!((0.15..=1.0).contains(&BrushAlphaTexture::HexGrid.evaluate(0.3, 0.2)));
    }

    #[test]
    fn test_lazy_mouse_stabilizer() {
        let mut lazy = LazyMouse { enabled: true, radius: 0.5, elasticity: 0.5, current_pos: None };
        let p0 = Vec3::ZERO;
        let (pos0, dir0) = lazy.update(p0);
        assert_eq!((pos0, dir0), (p0, Vec3::ZERO));
        let (pos_inside, dir_inside) = lazy.update(core_math::vec3(0.2, 0.0, 0.0));
        assert_eq!((pos_inside, dir_inside), (p0, Vec3::ZERO));
        let (pos_drag, dir_drag) = lazy.update(core_math::vec3(1.5, 0.0, 0.0));
        assert!(pos_drag.x > 0.0);
        assert!((dir_drag.x - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_brush_falloff_curves() {
        for f in [BrushFalloff::Smooth, BrushFalloff::Spherical, BrushFalloff::Linear, BrushFalloff::Sharp, BrushFalloff::Constant, BrushFalloff::Gaussian, BrushFalloff::Root] {
            assert!((f.evaluate(0.0) - 1.0).abs() < 1e-5 && (0.0..=1.0).contains(&f.evaluate(0.5)));
        }
        assert_eq!(BrushFalloff::Constant.evaluate(0.99), 1.0);
        assert!((BrushFalloff::Root.evaluate(0.25) - 0.5).abs() < 1e-5);
    }

    #[test]
    fn test_auto_smooth_and_stroke_spacing_defaults() {
        let mut s = SculptSettings::default();
        assert_eq!(s.auto_smooth, 0.0);
        assert!((s.stroke_spacing - 0.28).abs() < 1e-5);
        s.auto_smooth = 0.5;
        let mut sphere = crate::primitives::Primitives::create_uv_sphere(1.0, 10, 10);
        assert!(sphere.apply_sculpt_brush(Vec3::Y, Vec3::Y, &s, None) > 0);
    }
}
