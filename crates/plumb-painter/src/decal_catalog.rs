//! Procedural 120-item RGBA Decal / Stencil library (`Runes`, `SciFi`, `Heraldry`, `Damage`, `Rivets`, `Signage`).

use geo_kernel::PaintTexture;

use crate::stencil::StencilDecal;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DecalCategory {
    Runes,
    SciFi,
    Heraldry,
    Damage,
    Rivets,
    Signage,
}

impl DecalCategory {
    pub const ALL: [Self; 6] = [
        Self::Runes,
        Self::SciFi,
        Self::Heraldry,
        Self::Damage,
        Self::Rivets,
        Self::Signage,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Runes => "Runes",
            Self::SciFi => "Sci-Fi",
            Self::Heraldry => "Heraldry",
            Self::Damage => "Damage",
            Self::Rivets => "Rivets",
            Self::Signage => "Signage",
        }
    }
}

#[derive(Debug, Clone)]
pub struct CatalogDecal {
    pub id: usize,
    pub name: String,
    pub category: DecalCategory,
    pub primary_rgba: [u8; 4],
    pub accent_rgba: [u8; 4],
    pub variant: usize,
}

/// Builds a deterministic 120-item procedural decal catalog (20 per category).
#[must_use]
pub fn build_decal_catalog() -> Vec<CatalogDecal> {
    let defs: [(DecalCategory, [&str; 5], [[u8; 4]; 4]); 6] = [
        (
            DecalCategory::Runes,
            ["Arcane Sigil", "Frost Rune", "Ember Ward", "Eldritch Seal", "Solar Glyph"],
            [
                [90, 215, 255, 255],
                [255, 130, 45, 255],
                [175, 110, 255, 255],
                [245, 210, 95, 255],
            ],
        ),
        (
            DecalCategory::SciFi,
            ["Tech Vent", "Hull Panel", "Hazard Stripe", "Access Hatch", "Circuit Port"],
            [
                [220, 175, 45, 255],
                [85, 195, 230, 255],
                [215, 70, 55, 255],
                [190, 200, 210, 255],
            ],
        ),
        (
            DecalCategory::Heraldry,
            ["Royal Crest", "Guild Shield", "Iron Crown", "Wolf Emblem", "Oak Banner"],
            [
                [220, 185, 75, 255],
                [175, 45, 45, 255],
                [55, 105, 185, 255],
                [225, 225, 230, 255],
            ],
        ),
        (
            DecalCategory::Damage,
            ["Impact Crater", "Rust Streak", "Scorch Mark", "Sword Slash", "Moss Stain"],
            [
                [65, 50, 42, 255],
                [145, 68, 32, 255],
                [32, 30, 30, 255],
                [72, 105, 48, 255],
            ],
        ),
        (
            DecalCategory::Rivets,
            ["Hex Bolt", "Iron Rivet", "Brass Stud", "Weld Seam", "Corner Bracket"],
            [
                [165, 170, 178, 255],
                [195, 155, 72, 255],
                [95, 98, 104, 255],
                [135, 115, 95, 255],
            ],
        ),
        (
            DecalCategory::Signage,
            ["Warning Sign", "Arrow Stencil", "Crate Stamp", "Sector Mark", "Target Ring"],
            [
                [235, 195, 48, 255],
                [230, 230, 225, 255],
                [210, 62, 48, 255],
                [42, 42, 46, 255],
            ],
        ),
    ];
    let styles = ["Gold", "Cyan", "Crimson", "Steel"];

    let mut out = Vec::with_capacity(120);
    let mut id = 0usize;
    for (cat, names, palettes) in defs {
        for (ni, base) in names.iter().enumerate() {
            for (pi, pal) in palettes.iter().enumerate() {
                out.push(CatalogDecal {
                    id,
                    name: format!("{base} {}", styles[pi]),
                    category: cat,
                    primary_rgba: *pal,
                    accent_rgba: [28, 28, 34, 255],
                    variant: ni * 4 + pi,
                });
                id += 1;
            }
        }
    }
    out
}

/// Generates a `size x size` [`StencilDecal`] ready for viewport projection & stamping.
#[must_use]
pub fn generate_decal_stencil(item: &CatalogDecal, size: usize) -> StencilDecal {
    let s = size.max(32);
    let mut data = Vec::with_capacity(s * s);
    for y in 0..s {
        let ny = (y as f32 / (s - 1) as f32) * 2.0 - 1.0;
        for x in 0..s {
            let nx = (x as f32 / (s - 1) as f32) * 2.0 - 1.0;
            data.push(eval_decal_pixel(item, nx, ny));
        }
    }
    StencilDecal {
        label: item.name.clone(),
        image: PaintTexture {
            width: s,
            height: s,
            data,
        },
        offset_u: 0.5,
        offset_v: 0.5,
        scale: 0.45,
        rotation_rad: 0.0,
        opacity: 1.0,
    }
}

/// Renders an RGBA8 thumbnail of `item` over a dark backing for the Asset Shelf.
#[must_use]
pub fn render_decal_thumbnail(item: &CatalogDecal, size: usize) -> Vec<u8> {
    let decal = generate_decal_stencil(item, size);
    let mut out = Vec::with_capacity(decal.image.data.len() * 4);
    for px in decal.image.data {
        let a = px[3] as f32 / 255.0;
        let bg = 34.0_f32;
        out.push((bg * (1.0 - a) + px[0] as f32 * a) as u8);
        out.push((bg * (1.0 - a) + px[1] as f32 * a) as u8);
        out.push((bg * (1.0 - a) + px[2] as f32 * a) as u8);
        out.push(255);
    }
    out
}

fn eval_decal_pixel(item: &CatalogDecal, nx: f32, ny: f32) -> [u8; 4] {
    let r = (nx * nx + ny * ny).sqrt();
    let ang = ny.atan2(nx);
    let sides = 3.0 + (item.variant % 5) as f32;
    let p = item.primary_rgba;
    let a = item.accent_rgba;

    let (alpha, use_accent) = match item.category {
        DecalCategory::Runes => {
            let ring = (r - 0.72).abs() < 0.07 || (r - 0.36).abs() < 0.05;
            let spokes = (ang * sides).cos().abs() > 0.92 && r < 0.78;
            let core = r < 0.14;
            (if ring || spokes || core { 240 } else { 0 }, false)
        }
        DecalCategory::SciFi => {
            let frame = nx.abs() < 0.85 && ny.abs() < 0.85 && (nx.abs() > 0.72 || ny.abs() > 0.72);
            let louvers = nx.abs() < 0.62 && ny.abs() < 0.62 && ((ny * 10.0).sin() > 0.35);
            (if frame || louvers { 245 } else { 0 }, louvers)
        }
        DecalCategory::Heraldry => {
            let shield = nx.abs() < (0.72 - ny.max(0.0) * 0.45) && ny > -0.78 && ny < 0.82;
            let cross = nx.abs() < 0.14 || ny.abs() < 0.14;
            (if shield { 245 } else { 0 }, cross)
        }
        DecalCategory::Damage => {
            let edge = 0.68 - ((ang * (sides + 2.0)).sin() * 0.18 + (ang * 11.0).cos() * 0.08);
            if r < edge {
                let fade = ((1.0 - r / edge) * 255.0).clamp(60.0, 235.0) as u8;
                (fade, r < edge * 0.45)
            } else {
                (0, false)
            }
        }
        DecalCategory::Rivets => {
            let head = r < 0.65;
            let slot = ny.abs() < 0.11 && nx.abs() < 0.42;
            (if head { 250 } else { 0 }, slot || r > 0.56)
        }
        DecalCategory::Signage => {
            let border = (nx.abs() + ny.abs()) < 0.92 && (nx.abs() + ny.abs()) > 0.76;
            let stripe = ((nx + ny) * 8.0).sin() > 0.25 && nx.abs() < 0.6 && ny.abs() < 0.6;
            (if border || stripe { 245 } else { 0 }, stripe)
        }
    };

    if alpha == 0 {
        return [0, 0, 0, 0];
    }
    let col = if use_accent { a } else { p };
    [col[0], col[1], col[2], alpha]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decal_catalog_should_contain_120_decals_with_alpha_mask() {
        let cat = build_decal_catalog();
        assert_eq!(cat.len(), 120);
        let st = generate_decal_stencil(&cat[0], 32);
        assert!(st.image.data.iter().any(|px| px[3] > 0));
        assert!(st.image.data.iter().any(|px| px[3] == 0));
    }
}
