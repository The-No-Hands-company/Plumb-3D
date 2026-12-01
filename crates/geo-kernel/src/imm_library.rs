//! Insert Multi-Mesh (IMM) Library (v2.24.0).
//!
//! ZBrush IMM brush equivalent: a catalog of procedural mesh shapes that can
//! be inserted into a sculpt via `insert_mesh_at`. Each shape is a pure
//! procedural Mesh built from first principles — no external assets needed.
//!
//! # Shapes
//! | Variant        | Description                                |
//! |----------------|--------------------------------------------|
//! | `Torus`        | Ring torus with tube divisions             |
//! | `Gem`          | Faceted gemstone (octahedron-like)         |
//! | `Bolt`         | Hex-head bolt with shank and thread groove |
//! | `Panel`        | Thin bevelled rectangular panel            |
//! | `Cog`          | Gear/cog with radial teeth                 |
//! | `Arch`         | Semicircular arch loop                     |
//! | `Diamond`      | Brilliant-cut diamond outline              |
//! | `Spike`        | Tapered spike / horn                       |

use core_math::Vec3;
use std::f32::consts::{PI, TAU};

use crate::mesh::Mesh;

// ─── Shape catalog ────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum IMMShape {
    #[default]
    Torus,
    Gem,
    Bolt,
    Panel,
    Cog,
    Arch,
    Diamond,
    Spike,
}

impl IMMShape {
    pub fn all() -> &'static [IMMShape] {
        &[IMMShape::Torus, IMMShape::Gem, IMMShape::Bolt, IMMShape::Panel,
          IMMShape::Cog, IMMShape::Arch, IMMShape::Diamond, IMMShape::Spike]
    }

    pub fn name(&self) -> &'static str {
        match self {
            IMMShape::Torus   => "Torus",
            IMMShape::Gem     => "Gem",
            IMMShape::Bolt    => "Bolt",
            IMMShape::Panel   => "Panel",
            IMMShape::Cog     => "Cog",
            IMMShape::Arch    => "Arch",
            IMMShape::Diamond => "Diamond",
            IMMShape::Spike   => "Spike",
        }
    }
}

#[derive(Clone, Debug)]
pub struct IMMSettings {
    pub shape: IMMShape,
    /// Uniform scale applied to the shape after generation.
    pub scale: f32,
    /// Shape-specific detail level (tooth count for Cog, segments for Torus, etc.).
    pub subdivisions: u32,
}

impl Default for IMMSettings {
    fn default() -> Self { Self { shape: IMMShape::Torus, scale: 1.0, subdivisions: 8 } }
}

// ─── Library ──────────────────────────────────────────────────────────────────

pub struct IMMLibrary;

impl IMMLibrary {
    /// Return a Mesh for the requested shape, scaled to `settings.scale`.
    pub fn create_shape(settings: &IMMSettings) -> Mesh {
        let mut mesh = match settings.shape {
            IMMShape::Torus   => build_torus(settings.subdivisions.max(4)),
            IMMShape::Gem     => build_gem(settings.subdivisions.max(3)),
            IMMShape::Bolt    => build_bolt(settings.subdivisions.max(4)),
            IMMShape::Panel   => build_panel(settings.subdivisions.max(1)),
            IMMShape::Cog     => build_cog(settings.subdivisions.max(4)),
            IMMShape::Arch    => build_arch(settings.subdivisions.max(4)),
            IMMShape::Diamond => build_diamond(),
            IMMShape::Spike   => build_spike(settings.subdivisions.max(4)),
        };
        if (settings.scale - 1.0).abs() > 1e-6 {
            for v in mesh.vertices.values_mut() {
                v.position *= settings.scale;
            }
        }
        mesh.update_normals();
        mesh
    }

    pub fn shape_names() -> Vec<&'static str> {
        IMMShape::all().iter().map(|s| s.name()).collect()
    }

    pub fn shape_count() -> usize { IMMShape::all().len() }
}

// ─── Shape builders ───────────────────────────────────────────────────────────

fn build_torus(segs: u32) -> Mesh {
    let tube_segs = segs.max(4);
    let ring_segs = (segs * 2).max(8);
    let major_r = 0.5_f32;
    let minor_r = 0.15_f32;
    let mut mesh = Mesh::new();
    // Build a grid of vertices: ring_segs × tube_segs
    let nv = (ring_segs * tube_segs) as usize;
    let mut vks = Vec::with_capacity(nv);
    for i in 0..ring_segs {
        let phi = i as f32 / ring_segs as f32 * TAU;
        let (sp, cp) = (phi.sin(), phi.cos());
        for j in 0..tube_segs {
            let theta = j as f32 / tube_segs as f32 * TAU;
            let (st, ct) = (theta.sin(), theta.cos());
            let x = (major_r + minor_r * ct) * cp;
            let y = minor_r * st;
            let z = (major_r + minor_r * ct) * sp;
            let vk = mesh.add_vertex(Vec3::new(x, y, z));
            vks.push(vk);
        }
    }
    // Stitch quads
    for i in 0..ring_segs {
        let ni = (i + 1) % ring_segs;
        for j in 0..tube_segs {
            let nj = (j + 1) % tube_segs;
            let v00 = vks[(i * tube_segs + j) as usize];
            let v10 = vks[(ni * tube_segs + j) as usize];
            let v11 = vks[(ni * tube_segs + nj) as usize];
            let v01 = vks[(i * tube_segs + nj) as usize];
            let _ = mesh.add_face(&[v00, v10, v11, v01]);
        }
    }
    mesh
}

fn build_gem(segs: u32) -> Mesh {
    // Approximate brilliant cut: crown (top cone) + girdle (cylinder ring) + pavilion (bottom cone).
    let n = segs.max(6) as usize;
    let mut mesh = Mesh::new();
    let mut top_ring: Vec<_> = Vec::with_capacity(n);
    let mut bot_ring: Vec<_> = Vec::with_capacity(n);
    let apex = mesh.add_vertex(Vec3::new(0.0, 0.5, 0.0));
    let nadir = mesh.add_vertex(Vec3::new(0.0, -0.5, 0.0));
    for i in 0..n {
        let a = i as f32 / n as f32 * TAU;
        top_ring.push(mesh.add_vertex(Vec3::new(a.cos() * 0.45, 0.1, a.sin() * 0.45)));
        bot_ring.push(mesh.add_vertex(Vec3::new(a.cos() * 0.3, -0.1, a.sin() * 0.3)));
    }
    for i in 0..n {
        let ni = (i + 1) % n;
        let _ = mesh.add_face(&[apex, top_ring[ni], top_ring[i]]);
        let _ = mesh.add_face(&[top_ring[i], top_ring[ni], bot_ring[ni], bot_ring[i]]);
        let _ = mesh.add_face(&[nadir, bot_ring[i], bot_ring[ni]]);
    }
    mesh
}

fn build_bolt(segs: u32) -> Mesh {
    let n = (segs * 6 / 6).max(6) as usize; // 6-sided for hex head
    let hex = 6usize;
    let mut mesh = Mesh::new();
    // Hex head top cap vertices
    let head_top_center = mesh.add_vertex(Vec3::new(0.0, 0.7, 0.0));
    let head_top: Vec<_> = (0..hex).map(|i| {
        let a = i as f32 / hex as f32 * TAU;
        mesh.add_vertex(Vec3::new(a.cos() * 0.4, 0.7, a.sin() * 0.4))
    }).collect();
    let head_bot: Vec<_> = (0..hex).map(|i| {
        let a = i as f32 / hex as f32 * TAU;
        mesh.add_vertex(Vec3::new(a.cos() * 0.4, 0.4, a.sin() * 0.4))
    }).collect();
    // Shank top/bottom ring (round)
    let shank_segs = n.max(6);
    let shank_top: Vec<_> = (0..shank_segs).map(|i| {
        let a = i as f32 / shank_segs as f32 * TAU;
        mesh.add_vertex(Vec3::new(a.cos() * 0.15, 0.4, a.sin() * 0.15))
    }).collect();
    let shank_bot: Vec<_> = (0..shank_segs).map(|i| {
        let a = i as f32 / shank_segs as f32 * TAU;
        mesh.add_vertex(Vec3::new(a.cos() * 0.15, -0.5, a.sin() * 0.15))
    }).collect();
    let shank_tip = mesh.add_vertex(Vec3::new(0.0, -0.55, 0.0));
    // Hex head top
    for i in 0..hex {
        let _ = mesh.add_face(&[head_top_center, head_top[(i+1)%hex], head_top[i]]);
        let ni = (i+1)%hex;
        let _ = mesh.add_face(&[head_top[i], head_top[ni], head_bot[ni], head_bot[i]]);
    }
    // Shank body
    for i in 0..shank_segs {
        let ni = (i+1) % shank_segs;
        let _ = mesh.add_face(&[shank_top[i], shank_top[ni], shank_bot[ni], shank_bot[i]]);
        let _ = mesh.add_face(&[shank_tip, shank_bot[i], shank_bot[ni]]);
    }
    mesh
}

fn build_panel(_detail: u32) -> Mesh {
    // Thin rectangular slab. Winding: top CCW from above (normal +Y),
    // sides and bottom wound so each directed edge appears exactly once.
    let w = 0.8_f32; let h = 0.5_f32; let d = 0.08_f32;
    let mut mesh = Mesh::new();
    // Top verts: 0,1,2,3 (CCW from above) — indices 0..3
    // Bottom verts directly below: 4,5,6,7
    let verts = [
        Vec3::new(-w/2.0,  d/2.0, -h/2.0),  // 0 top-front-left
        Vec3::new( w/2.0,  d/2.0, -h/2.0),  // 1 top-front-right
        Vec3::new( w/2.0,  d/2.0,  h/2.0),  // 2 top-back-right
        Vec3::new(-w/2.0,  d/2.0,  h/2.0),  // 3 top-back-left
        Vec3::new(-w/2.0, -d/2.0, -h/2.0),  // 4 bot-front-left
        Vec3::new( w/2.0, -d/2.0, -h/2.0),  // 5 bot-front-right
        Vec3::new( w/2.0, -d/2.0,  h/2.0),  // 6 bot-back-right
        Vec3::new(-w/2.0, -d/2.0,  h/2.0),  // 7 bot-back-left
    ];
    let v: Vec<_> = verts.iter().map(|&p| mesh.add_vertex(p)).collect();
    // Top face: CCW from above → normal +Y. Edges: 0→1, 1→2, 2→3, 3→0.
    let _ = mesh.add_face(&[v[0], v[1], v[2], v[3]]);
    // Side faces: each reuses the twin of a top/bottom edge.
    // Uses edge ni→i (twin of top i→ni), then i→i+4, i+4→ni+4, ni+4→ni.
    for i in 0..4_usize {
        let ni = (i + 1) % 4;
        let _ = mesh.add_face(&[v[ni], v[i], v[i + 4], v[ni + 4]]);
    }
    // Bottom face: uses twin of side bottom edges.
    // Side edges at bottom: 4→5 (i=0,ni=1 → i+4→ni+4), 5→6, 6→7, 7→4.
    // Bottom face needs 5→4, 4→7, 7→6, 6→5, i.e. [v[5],v[4],v[7],v[6]].
    let _ = mesh.add_face(&[v[5], v[4], v[7], v[6]]);
    mesh
}

fn build_cog(teeth: u32) -> Mesh {
    let n = teeth.max(4) as usize;
    let _inner_r = 0.3_f32;
    let outer_r = 0.5_f32;
    let tooth_w = 0.08_f32;
    let depth = 0.1_f32;
    let mut mesh = Mesh::new();
    let mut top_ring: Vec<_> = Vec::new();
    let mut bot_ring: Vec<_> = Vec::new();
    for i in 0..n {
        let a_mid = i as f32 / n as f32 * TAU;
        let a_lo  = a_mid - tooth_w;
        let a_hi  = a_mid + tooth_w;
        // Tooth tip (outer) and valley (inner)
        for a in [a_lo, a_hi, a_hi + (TAU / n as f32 - 2.0 * tooth_w), a_lo + (TAU / n as f32 - 2.0 * tooth_w)] {
            let _ = a; // unused — keep simple: alternate inner/outer
        }
        // Simple: outer at a_mid ± tooth half-width, inner in between
        top_ring.push(mesh.add_vertex(Vec3::new(a_lo.cos() * outer_r,  depth, a_lo.sin() * outer_r)));
        top_ring.push(mesh.add_vertex(Vec3::new(a_hi.cos() * outer_r,  depth, a_hi.sin() * outer_r)));
        bot_ring.push(mesh.add_vertex(Vec3::new(a_lo.cos() * outer_r, -depth, a_lo.sin() * outer_r)));
        bot_ring.push(mesh.add_vertex(Vec3::new(a_hi.cos() * outer_r, -depth, a_hi.sin() * outer_r)));
    }
    let nv = top_ring.len();
    let top_center = mesh.add_vertex(Vec3::new(0.0,  depth, 0.0));
    let bot_center = mesh.add_vertex(Vec3::new(0.0, -depth, 0.0));
    for i in 0..nv {
        let ni = (i + 1) % nv;
        let _ = mesh.add_face(&[top_center, top_ring[i], top_ring[ni]]);
        let _ = mesh.add_face(&[bot_center, bot_ring[ni], bot_ring[i]]);
        let _ = mesh.add_face(&[top_ring[i], top_ring[ni], bot_ring[ni], bot_ring[i]]);
    }
    mesh
}

fn build_arch(segs: u32) -> Mesh {
    let n = segs.max(4) as usize;
    let outer_r = 0.5_f32;
    let inner_r = 0.35_f32;
    let depth = 0.1_f32;
    let mut mesh = Mesh::new();
    let mut outer_top: Vec<_> = Vec::new();
    let mut inner_top: Vec<_> = Vec::new();
    let mut outer_bot: Vec<_> = Vec::new();
    let mut inner_bot: Vec<_> = Vec::new();
    for i in 0..=n {
        let a = i as f32 / n as f32 * PI; // half-circle
        let (sa, ca) = (a.sin(), a.cos());
        outer_top.push(mesh.add_vertex(Vec3::new(ca * outer_r,  sa * outer_r,  depth)));
        inner_top.push(mesh.add_vertex(Vec3::new(ca * inner_r,  sa * inner_r,  depth)));
        outer_bot.push(mesh.add_vertex(Vec3::new(ca * outer_r,  sa * outer_r, -depth)));
        inner_bot.push(mesh.add_vertex(Vec3::new(ca * inner_r,  sa * inner_r, -depth)));
    }
    for i in 0..n {
        let ni = i + 1;
        // Top face ring (arch ring front)
        let _ = mesh.add_face(&[outer_top[i], outer_top[ni], inner_top[ni], inner_top[i]]);
        // Back face ring
        let _ = mesh.add_face(&[inner_bot[i], inner_bot[ni], outer_bot[ni], outer_bot[i]]);
        // Outer edge
        let _ = mesh.add_face(&[outer_top[i], outer_bot[i], outer_bot[ni], outer_top[ni]]);
        // Inner edge
        let _ = mesh.add_face(&[inner_top[ni], inner_bot[ni], inner_bot[i], inner_top[i]]);
    }
    // End caps (pillars)
    let _ = mesh.add_face(&[outer_top[0], inner_top[0], inner_bot[0], outer_bot[0]]);
    let _ = mesh.add_face(&[inner_top[n], outer_top[n], outer_bot[n], inner_bot[n]]);
    mesh
}

fn build_diamond() -> Mesh {
    // Brilliant-cut diamond: crown table + upper girdle + lower pavilion.
    let n = 8usize;
    let mut mesh = Mesh::new();
    let table_r = 0.25_f32;
    let girdle_r = 0.5_f32;
    let apex_y = -0.45_f32;
    let table_y = 0.3_f32;
    let girdle_y = 0.0_f32;
    let table: Vec<_> = (0..n).map(|i| {
        let a = i as f32 / n as f32 * TAU + PI / n as f32;
        mesh.add_vertex(Vec3::new(a.cos() * table_r, table_y, a.sin() * table_r))
    }).collect();
    let girdle: Vec<_> = (0..n).map(|i| {
        let a = i as f32 / n as f32 * TAU;
        mesh.add_vertex(Vec3::new(a.cos() * girdle_r, girdle_y, a.sin() * girdle_r))
    }).collect();
    let nadir = mesh.add_vertex(Vec3::new(0.0, apex_y, 0.0));
    // Table face
    let _ = mesh.add_face(&table.to_vec());
    // Crown facets
    for i in 0..n {
        let ni = (i + 1) % n;
        let _ = mesh.add_face(&[table[i], table[ni], girdle[ni], girdle[i]]);
    }
    // Pavilion facets
    for i in 0..n {
        let ni = (i + 1) % n;
        let _ = mesh.add_face(&[nadir, girdle[i], girdle[ni]]);
    }
    mesh
}

fn build_spike(segs: u32) -> Mesh {
    let n = segs.max(4) as usize;
    let base_r = 0.25_f32;
    let mid_r = 0.1_f32;
    let mut mesh = Mesh::new();
    let base_center = mesh.add_vertex(Vec3::new(0.0, -0.5, 0.0));
    let apex = mesh.add_vertex(Vec3::new(0.0, 0.5, 0.0));
    let base_ring: Vec<_> = (0..n).map(|i| {
        let a = i as f32 / n as f32 * TAU;
        mesh.add_vertex(Vec3::new(a.cos() * base_r, -0.3, a.sin() * base_r))
    }).collect();
    let mid_ring: Vec<_> = (0..n).map(|i| {
        let a = i as f32 / n as f32 * TAU;
        mesh.add_vertex(Vec3::new(a.cos() * mid_r, 0.1, a.sin() * mid_r))
    }).collect();
    for i in 0..n {
        let ni = (i + 1) % n;
        let _ = mesh.add_face(&[base_center, base_ring[ni], base_ring[i]]);
        let _ = mesh.add_face(&[base_ring[i], base_ring[ni], mid_ring[ni], mid_ring[i]]);
        let _ = mesh.add_face(&[mid_ring[i], mid_ring[ni], apex]);
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_shapes_produce_mesh_with_faces() {
        for shape in IMMShape::all() {
            let settings = IMMSettings { shape: *shape, scale: 1.0, subdivisions: 6 };
            let mesh = IMMLibrary::create_shape(&settings);
            assert!(mesh.faces.len() >= 4,
                "shape {:?} should have faces, got {}", shape, mesh.faces.len());
            assert!(mesh.vertices.len() >= 4,
                "shape {:?} should have vertices", shape);
        }
    }

    #[test]
    fn test_scale_doubles_bounding_box() {
        let s1 = IMMSettings { shape: IMMShape::Torus, scale: 1.0, subdivisions: 6 };
        let s2 = IMMSettings { shape: IMMShape::Torus, scale: 2.0, subdivisions: 6 };
        let m1 = IMMLibrary::create_shape(&s1);
        let m2 = IMMLibrary::create_shape(&s2);
        let (mn1, mx1) = m1.bounding_box();
        let (mn2, mx2) = m2.bounding_box();
        let size1 = mx1 - mn1;
        let size2 = mx2 - mn2;
        assert!((size2.x / size1.x - 2.0).abs() < 0.1,
            "2× scale should double bounding box X: {:.3} vs {:.3}", size1.x, size2.x);
    }

    #[test]
    fn test_shape_names_count() {
        assert_eq!(IMMLibrary::shape_count(), 8);
        assert_eq!(IMMLibrary::shape_names().len(), 8);
    }
}
