//! 2D SVG & DXF Vector Importer for CAD Constraint Sketches.

use core_math::vec2;

use super::entities::{Sketch, SketchCircle, SketchEntity};

fn parse_attr(tag: &str, attr: &str) -> Option<String> {
    let needle = format!("{}=\"", attr);
    let start = tag.find(&needle)? + needle.len();
    let rest = &tag[start..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn parse_f32_attr(tag: &str, attr: &str) -> Option<f32> {
    parse_attr(tag, attr)?
        .trim_end_matches("px")
        .trim_end_matches("mm")
        .parse::<f32>()
        .ok()
}

fn parse_points_list(pts_str: &str, scale: f32) -> Vec<core_math::Vec2> {
    let nums: Vec<f32> = pts_str
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|s| !s.is_empty())
        .filter_map(|s| s.parse::<f32>().ok())
        .collect();
    nums.as_chunks::<2>()
        .0
        .iter()
        .map(|p| vec2(p[0] * scale, -p[1] * scale))
        .collect()
}

/// Imports `<line>`, `<rect>`, `<circle>`, `<polyline>`, and `<polygon>` primitives from SVG into `sketch`.
pub fn import_svg_into_sketch(sketch: &mut Sketch, svg_text: &str, scale: f32) -> usize {
    if !scale.is_finite() || scale <= 0.0 {
        return 0;
    }
    let mut count = 0usize;
    let mut cursor = 0usize;
    while let Some(open) = svg_text[cursor..].find('<') {
        let abs_open = cursor + open;
        let Some(close) = svg_text[abs_open..].find('>') else {
            break;
        };
        let tag = &svg_text[abs_open + 1..abs_open + close];
        cursor = abs_open + close + 1;

        let tag_trim = tag.trim_start();
        if tag_trim.starts_with("line") {
            if let (Some(x1), Some(y1), Some(x2), Some(y2)) = (
                parse_f32_attr(tag_trim, "x1"),
                parse_f32_attr(tag_trim, "y1"),
                parse_f32_attr(tag_trim, "x2"),
                parse_f32_attr(tag_trim, "y2"),
            ) {
                let a = vec2(x1 * scale, -y1 * scale);
                let b = vec2(x2 * scale, -y2 * scale);
                if a.is_finite() && b.is_finite() && (b - a).length_squared() > 1e-10 {
                    let p1 = sketch.add_point(a);
                    let p2 = sketch.add_point(b);
                    sketch.add_line(p1, p2);
                    count += 1;
                }
            }
        } else if tag_trim.starts_with("rect") {
            let x = parse_f32_attr(tag_trim, "x").unwrap_or(0.0) * scale;
            let y = parse_f32_attr(tag_trim, "y").unwrap_or(0.0) * scale;
            if let (Some(w), Some(h)) = (
                parse_f32_attr(tag_trim, "width"),
                parse_f32_attr(tag_trim, "height"),
            ) {
                sketch.add_rectangle(vec2(x, -y - h * scale), vec2(x + w * scale, -y));
                count += 4;
            }
        } else if tag_trim.starts_with("circle") {
            let cx = parse_f32_attr(tag_trim, "cx").unwrap_or(0.0) * scale;
            let cy = parse_f32_attr(tag_trim, "cy").unwrap_or(0.0) * scale;
            if let Some(r) = parse_f32_attr(tag_trim, "r") {
                let pc = sketch.add_point(vec2(cx, -cy));
                sketch.entities.push(SketchEntity::Circle(SketchCircle {
                    center: pc,
                    radius: (r * scale).abs(),
                    is_construction: false,
                }));
                count += 1;
            }
        } else if tag_trim.starts_with("polygon") || tag_trim.starts_with("polyline") {
            let closed = tag_trim.starts_with("polygon");
            if let Some(pts_str) = parse_attr(tag_trim, "points") {
                let pts = parse_points_list(&pts_str, scale);
                if pts.len() >= 2 {
                    let ids: Vec<_> = pts.iter().map(|&p| sketch.add_point(p)).collect();
                    for w in ids.windows(2) {
                        sketch.add_line(w[0], w[1]);
                        count += 1;
                    }
                    if closed && ids.len() >= 3 {
                        sketch.add_line(ids[ids.len() - 1], ids[0]);
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

/// Imports ASCII DXF `LINE`, `CIRCLE`, and `LWPOLYLINE` entities into `sketch`.
pub fn import_dxf_into_sketch(sketch: &mut Sketch, dxf_text: &str, scale: f32) -> usize {
    if !scale.is_finite() || scale <= 0.0 {
        return 0;
    }
    let lines: Vec<&str> = dxf_text.lines().map(|l| l.trim()).collect();
    let mut count = 0usize;
    let mut i = 0usize;
    let mut current_entity: Option<&str> = None;
    let mut x1 = 0.0_f32;
    let mut y1 = 0.0_f32;
    let mut x2 = 0.0_f32;
    let mut y2 = 0.0_f32;
    let mut rad = 0.0_f32;
    let mut poly_pts: Vec<core_math::Vec2> = Vec::new();
    let mut poly_closed: Option<bool> = None;
    let mut cur_px: Option<f32> = None;

    let flush_entity = |sketch: &mut Sketch,
                        ent: Option<&str>,
                        x1: f32,
                        y1: f32,
                        x2: f32,
                        y2: f32,
                        rad: f32,
                        poly_pts: &mut Vec<core_math::Vec2>,
                        poly_closed: Option<bool>|
     -> usize {
        let mut added = 0;
        match ent {
            Some("LINE") => {
                let p0 = vec2(x1 * scale, y1 * scale);
                let p1 = vec2(x2 * scale, y2 * scale);
                if p0.is_finite() && p1.is_finite() && (p1 - p0).length_squared() > 1e-10 {
                    let a = sketch.add_point(p0);
                    let b = sketch.add_point(p1);
                    sketch.add_line(a, b);
                    added += 1;
                }
            }
            Some("CIRCLE")
                if x1.is_finite() && y1.is_finite() && rad.is_finite() && rad > 1e-4 =>
            {
                let c = sketch.add_point(vec2(x1 * scale, y1 * scale));
                sketch.entities.push(SketchEntity::Circle(SketchCircle {
                    center: c,
                    radius: rad * scale,
                    is_construction: false,
                }));
                added += 1;
            }
            Some("LWPOLYLINE") => {
                let mut clean_pts: Vec<core_math::Vec2> = Vec::with_capacity(poly_pts.len());
                for &p in poly_pts.iter() {
                    let sp = p * scale;
                    if sp.is_finite()
                        && clean_pts
                            .last()
                            .is_none_or(|prev| (sp - *prev).length_squared() > 1e-10)
                    {
                        clean_pts.push(sp);
                    }
                }
                if clean_pts.len() >= 2 {
                    let ids: Vec<_> = clean_pts.iter().map(|&p| sketch.add_point(p)).collect();
                    for w in ids.windows(2) {
                        sketch.add_line(w[0], w[1]);
                        added += 1;
                    }
                    if poly_closed.unwrap_or(true) && ids.len() >= 3 {
                        sketch.add_line(ids[ids.len() - 1], ids[0]);
                        added += 1;
                    }
                }
            }
            _ => {}
        }
        poly_pts.clear();
        added
    };

    while i + 1 < lines.len() {
        let code = lines[i];
        let val = lines[i + 1];
        i += 2;
        if code == "0" {
            count += flush_entity(
                sketch,
                current_entity,
                x1,
                y1,
                x2,
                y2,
                rad,
                &mut poly_pts,
                poly_closed,
            );
            current_entity = match val {
                "LINE" | "CIRCLE" | "LWPOLYLINE" => Some(val),
                _ => None,
            };
            x1 = 0.0;
            y1 = 0.0;
            x2 = 0.0;
            y2 = 0.0;
            rad = 0.0;
            poly_closed = None;
            cur_px = None;
            continue;
        }
        if let Some(ent) = current_entity {
            if ent == "LWPOLYLINE" && code == "70" {
                if let Ok(flags) = val.parse::<i32>() {
                    poly_closed = Some((flags & 1) != 0);
                }
            } else if let Ok(num) = val.parse::<f32>() {
                match (ent, code) {
                    ("LWPOLYLINE", "10") => cur_px = Some(num),
                    ("LWPOLYLINE", "20") => {
                        if let Some(px) = cur_px.take() {
                            poly_pts.push(vec2(px, num));
                        }
                    }
                    (_, "10") => x1 = num,
                    (_, "20") => y1 = num,
                    (_, "11") => x2 = num,
                    (_, "21") => y2 = num,
                    (_, "40") => rad = num,
                    _ => {}
                }
            }
        }
    }
    count += flush_entity(
        sketch,
        current_entity,
        x1,
        y1,
        x2,
        y2,
        rad,
        &mut poly_pts,
        poly_closed,
    );
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sketch::workplane::Workplane;

    #[test]
    fn test_svg_and_dxf_sketch_import() {
        let mut sk = Sketch::new("VectorImport", Workplane::xy());
        let svg = r#"<svg><rect x="0" y="0" width="20" height="10"/><circle cx="10" cy="5" r="3"/><polygon points="0,0 10,0 5,8"/></svg>"#;
        assert_eq!(import_svg_into_sketch(&mut sk, svg, 0.1), 8);

        let dxf = "0\nLINE\n10\n0.0\n20\n0.0\n11\n10.0\n21\n0.0\n0\nCIRCLE\n10\n5.0\n20\n5.0\n40\n2.0\n0\nEOF\n";
        assert_eq!(import_dxf_into_sketch(&mut sk, dxf, 1.0), 2);
    }

    #[test]
    fn test_dxf_import_hardening_and_polyline_flag() {
        let mut sk = Sketch::new("DxfHardening", Workplane::xy());
        // Invalid scale rejected
        assert_eq!(import_dxf_into_sketch(&mut sk, "0\nLINE\n10\n0\n20\n0\n11\n1\n21\n0\n", -1.0), 0);
        // Zero-length line and NaN circle rejected
        let bad = "0\nLINE\n10\n1\n20\n1\n11\n1\n21\n1\n0\nCIRCLE\n10\n0\n20\n0\n40\nNaN\n0\nEOF\n";
        assert_eq!(import_dxf_into_sketch(&mut sk, bad, 1.0), 0);
        // Open LWPOLYLINE (70 = 0) with 3 points should add 2 segments, not 3
        let open_poly = "0\nLWPOLYLINE\n70\n0\n10\n0\n20\n0\n10\n1\n20\n0\n10\n1\n20\n1\n0\nEOF\n";
        assert_eq!(import_dxf_into_sketch(&mut sk, open_poly, 1.0), 2);
    }
}
