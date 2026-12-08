//! Adaptive exact floating-point expansion geometric predicates (`orient2d`, `orient3d`)
//! with explicit `PredicatePolicy` and `ExactnessTier` reporting.

use std::fmt;

/// Policy governing exactness vs. bounded-precision fallback in kernel predicates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PredicatePolicy {
    /// Rejects non-finite inputs or uncertified degeneracies with `PredicateError`.
    Strict,
    /// Uses exact adaptive expansion arithmetic and falls back cleanly on extreme overflow.
    #[default]
    Approximate512,
}

/// Certainty tier stamped onto downstream kernel outcomes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactnessTier {
    Certified,
    ApproximateFallback,
}

/// Explicit kernel execution context passed through geometric predicates and Booleans.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KernelContext {
    pub policy: PredicatePolicy,
}

impl KernelContext {
    #[must_use]
    pub const fn new(policy: PredicatePolicy) -> Self {
        Self { policy }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PredicateError {
    NonFiniteInput,
    UncertifiedDegeneracy,
}

impl fmt::Display for PredicateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonFiniteInput => write!(f, "Non-finite coordinate passed to geometric predicate"),
            Self::UncertifiedDegeneracy => {
                write!(f, "Geometric predicate could not be certified under Strict policy")
            }
        }
    }
}

impl std::error::Error for PredicateError {}

// ---------------------------------------------------------------------------
// Shewchuk Error-Free Transformations (f64 expansion arithmetic)
// ---------------------------------------------------------------------------

const SPLITTER: f64 = 134_217_729.0; // 2^27 + 1
const EPSILON: f64 = 1.110_223_024_625_156_5e-16; // 2^-53
const ORIENT2D_ERRBOUND: f64 = (3.0 + 16.0 * EPSILON) * EPSILON;
const ORIENT3D_ERRBOUND: f64 = (7.0 + 56.0 * EPSILON) * EPSILON;

#[inline]
fn two_sum(a: f64, b: f64) -> (f64, f64) {
    let x = a + b;
    let b_virt = x - a;
    let a_virt = x - b_virt;
    let b_err = b - b_virt;
    let a_err = a - a_virt;
    (x, a_err + b_err)
}

#[inline]
fn two_diff(a: f64, b: f64) -> (f64, f64) {
    let x = a - b;
    let b_virt = a - x;
    let a_virt = x + b_virt;
    let b_err = b_virt - b;
    let a_err = a - a_virt;
    (x, a_err + b_err)
}

#[inline]
fn split(a: f64) -> (f64, f64) {
    let c = SPLITTER * a;
    let a_big = c - a;
    let a_hi = c - a_big;
    let a_lo = a - a_hi;
    (a_hi, a_lo)
}

#[inline]
fn two_product(a: f64, b: f64) -> (f64, f64) {
    let x = a * b;
    let (a_hi, a_lo) = split(a);
    let (b_hi, b_lo) = split(b);
    let err1 = x - (a_hi * b_hi);
    let err2 = err1 - (a_lo * b_hi);
    let err3 = err2 - (a_hi * b_lo);
    let y = (a_lo * b_lo) - err3;
    (x, y)
}

#[inline]
fn two_two_diff(a1: f64, a0: f64, b1: f64, b0: f64) -> [f64; 4] {
    let (s1, s0) = two_diff(a0, b0);
    let (u1, u0) = two_diff(a1, b1);
    let (t1, t0) = two_sum(s1, u0);
    let (x3, x2) = two_sum(u1, t1);
    let (x1, x0) = two_sum(t0, s0);
    [x0, x1, x2, x3]
}

fn grow_expansion(e: &[f64], b: f64) -> Vec<f64> {
    let mut h = Vec::with_capacity(e.len() + 1);
    let mut q = b;
    for &ei in e {
        let (sum, err) = two_sum(q, ei);
        q = sum;
        if err != 0.0 {
            h.push(err);
        }
    }
    if q != 0.0 || h.is_empty() {
        h.push(q);
    }
    h
}

fn expansion_sum(e: &[f64], f: &[f64]) -> Vec<f64> {
    let mut h = e.to_vec();
    for &fi in f {
        h = grow_expansion(&h, fi);
    }
    h
}

fn scale_expansion(e: &[f64], b: f64) -> Vec<f64> {
    if b == 0.0 || e.is_empty() {
        return vec![0.0];
    }
    let mut h = Vec::with_capacity(e.len() * 2);
    let (mut q, hh) = two_product(e[0], b);
    if hh != 0.0 {
        h.push(hh);
    }
    for &ei in &e[1..] {
        let (t1, t0) = two_product(ei, b);
        let (s1, s0) = two_sum(q, t0);
        if s0 != 0.0 {
            h.push(s0);
        }
        let (q_next, hh_next) = two_sum(t1, s1);
        q = q_next;
        if hh_next != 0.0 {
            h.push(hh_next);
        }
    }
    if q != 0.0 || h.is_empty() {
        h.push(q);
    }
    h
}

fn expansion_estimate(e: &[f64]) -> f64 {
    e.iter().copied().sum()
}

/// Adaptive exact 2D orientation predicate.
///
/// Returns `> 0.0` if `(a, b, c)` is counter-clockwise, `< 0.0` if clockwise, `0.0` if collinear.
#[must_use]
pub fn orient2d_exact(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> f64 {
    let det_left = (a[0] - c[0]) * (b[1] - c[1]);
    let det_right = (a[1] - c[1]) * (b[0] - c[0]);
    let det = det_left - det_right;

    let det_sum = if det_left > 0.0 {
        if det_right <= 0.0 {
            return det;
        }
        det_left + det_right
    } else if det_left < 0.0 {
        if det_right >= 0.0 {
            return det;
        }
        -det_left - det_right
    } else {
        return det;
    };

    if det.abs() >= ORIENT2D_ERRBOUND * det_sum {
        return det;
    }

    // Exact expansion fallback
    let (ax_cx, ax_cx_lo) = two_diff(a[0], c[0]);
    let (by_cy, by_cy_lo) = two_diff(b[1], c[1]);
    let (ay_cy, ay_cy_lo) = two_diff(a[1], c[1]);
    let (bx_cx, bx_cx_lo) = two_diff(b[0], c[0]);

    let p1 = two_product(ax_cx, by_cy);
    let p2 = two_product(ax_cx_lo, by_cy);
    let p3 = two_product(ax_cx, by_cy_lo);
    let p4 = two_product(ax_cx_lo, by_cy_lo);

    let q1 = two_product(ay_cy, bx_cx);
    let q2 = two_product(ay_cy_lo, bx_cx);
    let q3 = two_product(ay_cy, bx_cx_lo);
    let q4 = two_product(ay_cy_lo, bx_cx_lo);

    let left = expansion_sum(
        &expansion_sum(&[p1.1, p1.0], &[p2.1, p2.0]),
        &expansion_sum(&[p3.1, p3.0], &[p4.1, p4.0]),
    );
    let right = expansion_sum(
        &expansion_sum(&[-q1.1, -q1.0], &[-q2.1, -q2.0]),
        &expansion_sum(&[-q3.1, -q3.0], &[-q4.1, -q4.0]),
    );
    let total = expansion_sum(&left, &right);
    expansion_estimate(&total)
}

/// Adaptive exact 3D orientation predicate.
///
/// Returns `> 0.0` if `d` lies below the oriented plane `(a, b, c)` (right-hand rule positive
/// volume), `< 0.0` if above, `0.0` if coplanar.
#[must_use]
pub fn orient3d_exact(a: [f64; 3], b: [f64; 3], c: [f64; 3], d: [f64; 3]) -> f64 {
    let adx = a[0] - d[0];
    let bdx = b[0] - d[0];
    let cdx = c[0] - d[0];
    let ady = a[1] - d[1];
    let bdy = b[1] - d[1];
    let cdy = c[1] - d[1];
    let adz = a[2] - d[2];
    let bdz = b[2] - d[2];
    let cdz = c[2] - d[2];

    let bdxcdy = bdx * cdy;
    let cdxbdy = cdx * bdy;
    let cdxady = cdx * ady;
    let adxcdy = adx * cdy;
    let adxbdy = adx * bdy;
    let bdxady = bdx * ady;

    let det = adz * (bdxcdy - cdxbdy) + bdz * (cdxady - adxcdy) + cdz * (adxbdy - bdxady);
    let permanent = adz.abs() * (bdxcdy.abs() + cdxbdy.abs())
        + bdz.abs() * (cdxady.abs() + adxcdy.abs())
        + cdz.abs() * (adxbdy.abs() + bdxady.abs());

    if det.abs() >= ORIENT3D_ERRBOUND * permanent {
        return det;
    }

    // Exact 3x3 determinant via expansion arithmetic
    let (adx1, adx0) = two_diff(a[0], d[0]);
    let (bdx1, bdx0) = two_diff(b[0], d[0]);
    let (cdx1, cdx0) = two_diff(c[0], d[0]);
    let (ady1, ady0) = two_diff(a[1], d[1]);
    let (bdy1, bdy0) = two_diff(b[1], d[1]);
    let (cdy1, cdy0) = two_diff(c[1], d[1]);
    let (adz1, adz0) = two_diff(a[2], d[2]);
    let (bdz1, bdz0) = two_diff(b[2], d[2]);
    let (cdz1, cdz0) = two_diff(c[2], d[2]);

    let det2 = |x1: f64, x0: f64, y1: f64, y0: f64, u1: f64, u0: f64, v1: f64, v0: f64| -> Vec<f64> {
        let p_hi = two_product(x1, y1);
        let p_m1 = two_product(x0, y1);
        let p_m2 = two_product(x1, y0);
        let p_lo = two_product(x0, y0);

        let q_hi = two_product(u1, v1);
        let q_m1 = two_product(u0, v1);
        let q_m2 = two_product(u1, v0);
        let q_lo = two_product(u0, v0);

        let ab_hi = two_two_diff(p_hi.0, p_hi.1, q_hi.0, q_hi.1);
        let mut acc = ab_hi.to_vec();
        acc = expansion_sum(&acc, &[p_m1.1, p_m1.0, p_m2.1, p_m2.0, p_lo.1, p_lo.0]);
        acc = expansion_sum(&acc, &[-q_m1.1, -q_m1.0, -q_m2.1, -q_m2.0, -q_lo.1, -q_lo.0]);
        acc
    };

    let bc = det2(bdx1, bdx0, cdy1, cdy0, cdx1, cdx0, bdy1, bdy0);
    let ca = det2(cdx1, cdx0, ady1, ady0, adx1, adx0, cdy1, cdy0);
    let ab = det2(adx1, adx0, bdy1, bdy0, bdx1, bdx0, ady1, ady0);

    let t_a = expansion_sum(&scale_expansion(&bc, adz1), &scale_expansion(&bc, adz0));
    let t_b = expansion_sum(&scale_expansion(&ca, bdz1), &scale_expansion(&ca, bdz0));
    let t_c = expansion_sum(&scale_expansion(&ab, cdz1), &scale_expansion(&ab, cdz0));

    let total = expansion_sum(&expansion_sum(&t_a, &t_b), &t_c);
    expansion_estimate(&total)
}

/// Evaluates `orient3d_exact` under an explicit `KernelContext`, returning `(det, ExactnessTier)`.
pub fn orient3d_with_policy(
    ctx: KernelContext,
    a: [f64; 3],
    b: [f64; 3],
    c: [f64; 3],
    d: [f64; 3],
) -> Result<(f64, ExactnessTier), PredicateError> {
    let all_finite = a.iter().chain(&b).chain(&c).chain(&d).all(|v| v.is_finite());
    if !all_finite {
        return Err(PredicateError::NonFiniteInput);
    }
    let det = orient3d_exact(a, b, c, d);
    if !det.is_finite() {
        return match ctx.policy {
            PredicatePolicy::Strict => Err(PredicateError::UncertifiedDegeneracy),
            PredicatePolicy::Approximate512 => Ok((0.0, ExactnessTier::ApproximateFallback)),
        };
    }
    Ok((det, ExactnessTier::Certified))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_orient2d_exact_when_adversarial_large_offset_should_preserve_exact_sign() {
        // Naive f64 loses precision at 1e15 + 1.0, exact expansion preserves exact orientation
        let a = [1.0e15_f64, 1.0e15_f64];
        let b = [1.0e15_f64 + 1.0, 1.0e15_f64 + 1.0];
        let c = [1.0e15_f64 + 2.0, 1.0e15_f64 + 2.0 + 1.0];
        let det = orient2d_exact(a, b, c);
        assert!(det > 0.0, "Expected strictly positive det, got {}", det);
    }

    #[test]
    fn test_orient3d_with_policy_when_non_finite_should_return_error() {
        let ctx = KernelContext::new(PredicatePolicy::Strict);
        let res = orient3d_with_policy(
            ctx,
            [f64::NAN, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
        );
        assert_eq!(res, Err(PredicateError::NonFiniteInput));
    }

    #[test]
    fn test_orient3d_exact_when_standard_tetrahedron_should_be_positive() {
        let det = orient3d_exact(
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.0, 0.0, 0.0],
        );
        assert!(det > 0.0);
    }
}
