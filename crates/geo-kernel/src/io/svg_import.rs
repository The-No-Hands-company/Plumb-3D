use crate::spline::{BezierPoint, Spline};
use core_math::Vec3;

/// Parses `<path d="...">` elements from an SVG string into 3D `Spline` curves on the `XZ` plane.
///
/// Supports `M/m`, `L/l`, `H/h`, `V/v`, `C/c` (cubic Bezier), `Q/q` (quadratic Bezier), and `Z/z`.
#[must_use]
pub fn import_svg_paths(svg_text: &str, scale: f32) -> Vec<Spline> {
    let s = if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        0.01
    };
    let mut splines = Vec::new();
    let mut rest = svg_text;

    while let Some(d_pos) = rest.find(" d=\"") {
        let after = &rest[d_pos + 4..];
        let Some(end_q) = after.find('"') else {
            break;
        };
        let path_data = &after[..end_q];
        parse_single_path_data(path_data, s, &mut splines);
        rest = &after[end_q + 1..];
    }

    splines
}

fn tokenize_svg_path(d: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut cur = String::new();
    for ch in d.chars() {
        if ch.is_ascii_alphabetic() {
            if !cur.is_empty() {
                tokens.push(std::mem::take(&mut cur));
            }
            tokens.push(ch.to_string());
        } else if ch == ',' || ch.is_ascii_whitespace() {
            if !cur.is_empty() {
                tokens.push(std::mem::take(&mut cur));
            }
        } else if ch == '-' && !cur.is_empty() && !cur.ends_with(['e', 'E']) {
            tokens.push(std::mem::take(&mut cur));
            cur.push(ch);
        } else {
            cur.push(ch);
        }
    }
    if !cur.is_empty() {
        tokens.push(cur);
    }
    tokens
}

fn parse_single_path_data(d: &str, scale: f32, out: &mut Vec<Spline>) {
    let tokens = tokenize_svg_path(d);
    let mut idx = 0usize;
    let mut cmd = 'M';
    let mut cur_x = 0.0_f32;
    let mut cur_z = 0.0_f32;
    let mut current_pts: Vec<BezierPoint> = Vec::new();

    let flush_spline = |pts: &mut Vec<BezierPoint>, closed: bool, out: &mut Vec<Spline>| {
        if pts.len() >= 2 {
            let mut sp = Spline::new();
            sp.points = std::mem::take(pts);
            sp.is_closed = closed;
            out.push(sp);
        } else {
            pts.clear();
        }
    };

    while idx < tokens.len() {
        let tok = &tokens[idx];
        if tok.len() == 1 && tok.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) {
            cmd = tok.chars().next().unwrap_or('M');
            idx += 1;
            if cmd == 'Z' || cmd == 'z' {
                flush_spline(&mut current_pts, true, out);
            }
            continue;
        }

        let next_f = |i: &mut usize| -> Option<f32> {
            let v = tokens.get(*i)?.parse::<f32>().ok()?;
            *i += 1;
            if v.is_finite() {
                Some(v)
            } else {
                None
            }
        };

        match cmd {
            'M' | 'm' => {
                flush_spline(&mut current_pts, false, out);
                let (Some(x), Some(y)) = (next_f(&mut idx), next_f(&mut idx)) else {
                    break;
                };
                if cmd == 'm' {
                    cur_x += x;
                    cur_z += y;
                    cmd = 'l';
                } else {
                    cur_x = x;
                    cur_z = y;
                    cmd = 'L';
                }
                let p = Vec3::new(cur_x * scale, 0.0, cur_z * scale);
                current_pts.push(BezierPoint::new(p, p, p));
            }
            'L' | 'l' => {
                let (Some(x), Some(y)) = (next_f(&mut idx), next_f(&mut idx)) else {
                    break;
                };
                if cmd == 'l' {
                    cur_x += x;
                    cur_z += y;
                } else {
                    cur_x = x;
                    cur_z = y;
                }
                let p = Vec3::new(cur_x * scale, 0.0, cur_z * scale);
                current_pts.push(BezierPoint::new(p, p, p));
            }
            'H' | 'h' => {
                let Some(x) = next_f(&mut idx) else {
                    break;
                };
                cur_x = if cmd == 'h' { cur_x + x } else { x };
                let p = Vec3::new(cur_x * scale, 0.0, cur_z * scale);
                current_pts.push(BezierPoint::new(p, p, p));
            }
            'V' | 'v' => {
                let Some(y) = next_f(&mut idx) else {
                    break;
                };
                cur_z = if cmd == 'v' { cur_z + y } else { y };
                let p = Vec3::new(cur_x * scale, 0.0, cur_z * scale);
                current_pts.push(BezierPoint::new(p, p, p));
            }
            'C' | 'c' => {
                let (Some(x1), Some(y1), Some(x2), Some(y2), Some(x), Some(y)) = (
                    next_f(&mut idx),
                    next_f(&mut idx),
                    next_f(&mut idx),
                    next_f(&mut idx),
                    next_f(&mut idx),
                    next_f(&mut idx),
                ) else {
                    break;
                };
                let (c1x, c1z, c2x, c2z, nx, nz) = if cmd == 'c' {
                    (cur_x + x1, cur_z + y1, cur_x + x2, cur_z + y2, cur_x + x, cur_z + y)
                } else {
                    (x1, y1, x2, y2, x, y)
                };
                if let Some(prev) = current_pts.last_mut() {
                    prev.handle_out = Vec3::new(c1x * scale, 0.0, c1z * scale);
                }
                cur_x = nx;
                cur_z = nz;
                let p = Vec3::new(cur_x * scale, 0.0, cur_z * scale);
                let h_in = Vec3::new(c2x * scale, 0.0, c2z * scale);
                current_pts.push(BezierPoint::new(p, h_in, p));
            }
            'Q' | 'q' => {
                let (Some(qx), Some(qy), Some(x), Some(y)) = (
                    next_f(&mut idx),
                    next_f(&mut idx),
                    next_f(&mut idx),
                    next_f(&mut idx),
                ) else {
                    break;
                };
                let (cx, cz, nx, nz) = if cmd == 'q' {
                    (cur_x + qx, cur_z + qy, cur_x + x, cur_z + y)
                } else {
                    (qx, qy, x, y)
                };
                // Degree-elevate quadratic Bezier (P0, Q, P2) to cubic handles
                let h1x = cur_x + (2.0 / 3.0) * (cx - cur_x);
                let h1z = cur_z + (2.0 / 3.0) * (cz - cur_z);
                let h2x = nx + (2.0 / 3.0) * (cx - nx);
                let h2z = nz + (2.0 / 3.0) * (cz - nz);
                if let Some(prev) = current_pts.last_mut() {
                    prev.handle_out = Vec3::new(h1x * scale, 0.0, h1z * scale);
                }
                cur_x = nx;
                cur_z = nz;
                let p = Vec3::new(cur_x * scale, 0.0, cur_z * scale);
                let h_in = Vec3::new(h2x * scale, 0.0, h2z * scale);
                current_pts.push(BezierPoint::new(p, h_in, p));
            }
            _ => {
                idx += 1;
            }
        }
    }

    flush_spline(&mut current_pts, false, out);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_import_svg_paths_when_closed_rect_should_parse_closed_spline() {
        let svg = r#"<svg><path d="M 0 0 L 100 0 L 100 50 L 0 50 Z" /></svg>"#;
        let splines = import_svg_paths(svg, 0.01);
        assert_eq!(splines.len(), 1);
        assert!(splines[0].is_closed);
        assert_eq!(splines[0].points.len(), 4);
    }
}
