//! Small fleet-math functions with a C ABI.
//!
//! No function panics. An answer that is not known is `-1`, `false` or NaN, as
//! each function says.
//!
//! The functions that read through a pointer are `unsafe`. They reject a null or
//! misaligned pointer and a length whose byte size passes `isize::MAX`, but they
//! cannot check that the memory is really there: that is the caller's promise.
//!
//! ```compile_fail
//! // Reading through a raw pointer needs `unsafe`.
//! flux_ffi::flux_holonomy_check(8 as *const i64, 4);
//! ```

use std::os::raw::c_int;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;

/// Borrow `len` values, or `None` if the pointer or length cannot be a slice.
///
/// # Safety
/// If `ptr` is non-null and aligned, it must point to `len` initialised values
/// in one allocation that nobody writes to while the slice is in use.
unsafe fn slice<'a, T>(ptr: *const T, len: usize) -> Option<&'a [T]> {
    let fits = len <= isize::MAX as usize / std::mem::size_of::<T>();
    let aligned = ptr as usize & (std::mem::align_of::<T>() - 1) == 0;
    if ptr.is_null() || !aligned || !fits {
        return None;
    }
    // SAFETY: non-null, aligned and at most isize::MAX bytes, checked above;
    // the caller promises the memory itself (see this function's contract).
    Some(unsafe { std::slice::from_raw_parts(ptr, len) })
}

/// Eisenstein integer norm: a² - ab + b².
///
/// Returns -1 if the norm does not fit in `int64_t`.
#[no_mangle]
pub extern "C" fn flux_eisenstein_norm(a: c_int, b: c_int) -> i64 {
    let (a, b) = (i128::from(a), i128::from(b));
    i64::try_from(a * a - a * b + b * b).unwrap_or(-1)
}

/// Edge count of a minimally rigid (Laman) graph in the plane: 2n - 3.
///
/// Returns 0 for 0 or 1 vertices, and -1 for a negative count or if 2n - 3 does
/// not fit in `int`.
#[no_mangle]
pub extern "C" fn flux_laman_edges(vertices: c_int) -> c_int {
    match vertices {
        0 | 1 => 0,
        n if n < 0 => -1,
        n => c_int::try_from(2 * i64::from(n) - 3).unwrap_or(-1),
    }
}

/// Whether the edge count equals the Laman count (2n - 3, or 0 below 2 vertices).
///
/// This is a necessary condition for minimal rigidity, not a sufficient one: it
/// never looks at which vertices the edges join.
#[no_mangle]
pub extern "C" fn flux_edge_count_is_laman(vertices: c_int, edges: c_int) -> bool {
    let want = flux_laman_edges(vertices);
    want >= 0 && edges == want
}

/// Whether the values sum to zero. The sum is exact.
///
/// Returns false for a null or unusable pointer and for `len == 0`.
///
/// # Safety
/// A non-null, aligned `transforms` must point to `len` readable `int64_t`.
#[no_mangle]
pub unsafe extern "C" fn flux_holonomy_check(transforms: *const i64, len: usize) -> bool {
    // SAFETY: the caller's contract is the one `slice` asks for.
    match unsafe { slice(transforms, len) } {
        Some(t) if !t.is_empty() => t.iter().map(|&x| i128::from(x)).sum::<i128>() == 0,
        _ => false,
    }
}

/// Manhattan (L1) distance between two integer vectors.
///
/// Returns -1 for a null or unusable pointer, or if the sum does not fit in
/// `int64_t`. Two vectors of length 0 are at distance 0.
///
/// # Safety
/// Non-null, aligned `a` and `b` must each point to `len` readable `int`.
#[no_mangle]
pub unsafe extern "C" fn flux_manhattan_distance(
    a: *const c_int,
    b: *const c_int,
    len: usize,
) -> i64 {
    // SAFETY: the caller's contract is the one `slice` asks for, for both.
    let (Some(a), Some(b)) = (unsafe { slice(a, len) }, unsafe { slice(b, len) }) else {
        return -1;
    };
    a.iter()
        .zip(b)
        .try_fold(0i64, |sum, (&x, &y)| {
            sum.checked_add((i64::from(x) - i64::from(y)).abs())
        })
        .unwrap_or(-1)
}

/// Code for the lattice point nearest (x, y): `r2 * 48 + sector`.
///
/// `r2` is the squared length of the rounded point and `sector` (0..=47) is the
/// nearest of 48 equal directions, counted from the negative x axis. The origin
/// is 0. Different points can share a code.
///
/// Returns -1 for NaN or infinite input, or if the code does not fit in `int`.
#[no_mangle]
pub extern "C" fn flux_pythagorean48_encode(x: f64, y: f64) -> c_int {
    if !x.is_finite() || !y.is_finite() {
        return -1;
    }
    // Adding 0.0 turns -0.0 into 0.0, which atan2 would otherwise tell apart.
    let (x, y) = (x.round() + 0.0, y.round() + 0.0);
    let r2 = x * x + y * y;
    if r2 == 0.0 {
        return 0;
    }
    if r2 * 48.0 + 47.0 > f64::from(c_int::MAX) {
        return -1;
    }
    let turn = (y.atan2(x) + std::f64::consts::PI) / std::f64::consts::TAU;
    let sector = (turn * 48.0).round() as c_int % 48;
    r2 as c_int * 48 + sector
}

/// Count the constraints `values[i] <= bounds[i]` that do not hold.
///
/// A NaN on either side counts as a violation. Returns -1 ("not known") for a
/// null or unusable pointer and for `len == 0`. Counts above `INT_MAX` are
/// reported as `INT_MAX`.
///
/// # Safety
/// Non-null, aligned `values` and `bounds` must each point to `len` readable
/// `double`.
#[no_mangle]
pub unsafe extern "C" fn flux_constraint_check(
    values: *const f64,
    bounds: *const f64,
    len: usize,
) -> c_int {
    // SAFETY: the caller's contract is the one `slice` asks for, for both.
    let (Some(v), Some(b)) = (unsafe { slice(values, len) }, unsafe { slice(bounds, len) }) else {
        return -1;
    };
    if len == 0 {
        return -1;
    }
    let holds = |(v, b): &(&f64, &f64)| v <= b;
    let bad = v.iter().zip(b).filter(|pair| !holds(pair)).count();
    c_int::try_from(bad).unwrap_or(c_int::MAX)
}

/// Piecewise linear interpolation through control points, `t` clamped to [0, 1].
///
/// Returns NaN for a null or unusable pointer, no points, or a NaN `t`.
///
/// # Safety
/// A non-null, aligned `control_points` must point to `n_points` readable
/// `double`.
#[no_mangle]
pub unsafe extern "C" fn flux_spline_interpolate(
    control_points: *const f64,
    t: f64,
    n_points: usize,
) -> f64 {
    // SAFETY: the caller's contract is the one `slice` asks for.
    let Some(p) = (unsafe { slice(control_points, n_points) }) else {
        return f64::NAN;
    };
    if p.is_empty() || t.is_nan() {
        return f64::NAN;
    }
    let at = t.clamp(0.0, 1.0) * (p.len() - 1) as f64;
    let lo = (at as usize).min(p.len() - 1);
    let frac = at - lo as f64;
    if frac <= 0.0 || lo + 1 == p.len() {
        return p[lo];
    }
    p[lo] * (1.0 - frac) + p[lo + 1] * frac
}

/// Deadband filter: `value` if it is more than `threshold` from `baseline`,
/// else `baseline`.
///
/// Returns NaN if any input is NaN or `threshold` is negative.
#[no_mangle]
pub extern "C" fn flux_deadband_filter(value: f64, baseline: f64, threshold: f64) -> f64 {
    if value.is_nan() || baseline.is_nan() || threshold.is_nan() || threshold < 0.0 {
        return f64::NAN;
    }
    if (value - baseline).abs() > threshold {
        value
    } else {
        baseline
    }
}

#[cfg(test)]
mod tests {
    #![allow(unused_unsafe)]
    use super::*;

    // --- Eisenstein norm ---
    #[test]
    fn test_eisenstein_norm_zero() {
        assert_eq!(flux_eisenstein_norm(0, 0), 0);
    }

    #[test]
    fn test_eisenstein_norm_unit() {
        assert_eq!(flux_eisenstein_norm(1, 0), 1);
        assert_eq!(flux_eisenstein_norm(0, 1), 1);
        assert_eq!(flux_eisenstein_norm(1, 1), 1);
    }

    #[test]
    fn test_eisenstein_norm_general() {
        // a=2, b=3: 4 - 6 + 9 = 7
        assert_eq!(flux_eisenstein_norm(2, 3), 7);
        // a=-1, b=2: 1 + 2 + 4 = 7
        assert_eq!(flux_eisenstein_norm(-1, 2), 7);
    }

    // --- Laman edges ---
    #[test]
    fn test_laman_edges_small() {
        assert_eq!(flux_laman_edges(0), 0);
        assert_eq!(flux_laman_edges(1), 0);
        assert_eq!(flux_laman_edges(2), 1);
        assert_eq!(flux_laman_edges(3), 3);
        assert_eq!(flux_laman_edges(4), 5);
    }

    // --- Is rigid ---
    #[test]
    fn test_is_rigid_laman() {
        assert!(flux_edge_count_is_laman(4, 5)); // 2*4-3 = 5
        assert!(flux_edge_count_is_laman(2, 1)); // 2*2-3 = 1
        assert!(!flux_edge_count_is_laman(4, 4)); // under-constrained
        assert!(!flux_edge_count_is_laman(4, 6)); // over-constrained
    }

    #[test]
    fn test_is_rigid_trivial() {
        assert!(flux_edge_count_is_laman(0, 0));
        assert!(flux_edge_count_is_laman(1, 0));
        assert!(!flux_edge_count_is_laman(1, 1));
    }

    // --- Holonomy check ---
    #[test]
    fn test_holonomy_trivial() {
        assert!(!unsafe { flux_holonomy_check(std::ptr::null(), 0) });
    }

    #[test]
    fn test_holonomy_zero_sum() {
        let transforms: [i64; 4] = [1, 2, -3, 0];
        assert!(unsafe { flux_holonomy_check(transforms.as_ptr(), 4) });
    }

    #[test]
    fn test_holonomy_nonzero() {
        let transforms: [i64; 3] = [1, 2, 3];
        assert!(!unsafe { flux_holonomy_check(transforms.as_ptr(), 3) });
    }

    // --- Manhattan distance ---
    #[test]
    fn test_manhattan_identity() {
        let a: [i32; 3] = [1, 2, 3];
        let b: [i32; 3] = [1, 2, 3];
        assert_eq!(
            unsafe { flux_manhattan_distance(a.as_ptr(), b.as_ptr(), 3) },
            0
        );
    }

    #[test]
    fn test_manhattan_basic() {
        let a: [i32; 3] = [0, 0, 0];
        let b: [i32; 3] = [1, 2, 3];
        assert_eq!(
            unsafe { flux_manhattan_distance(a.as_ptr(), b.as_ptr(), 3) },
            6
        );
    }

    // --- Pythagorean 48 ---
    #[test]
    fn test_pythagorean48_origin() {
        assert_eq!(flux_pythagorean48_encode(0.0, 0.0), 0);
    }

    #[test]
    fn test_pythagorean48_unit_x() {
        let idx = flux_pythagorean48_encode(1.0, 0.0);
        // radius=1, sector at angle 0 => PI offset => sector ~24
        assert!(idx > 0);
    }

    // --- Constraint check ---
    #[test]
    fn test_constraint_check_none_violated() {
        let values: [f64; 3] = [1.0, 2.0, 3.0];
        let bounds: [f64; 3] = [5.0, 5.0, 5.0];
        assert_eq!(
            unsafe { flux_constraint_check(values.as_ptr(), bounds.as_ptr(), 3) },
            0
        );
    }

    #[test]
    fn test_constraint_check_some_violated() {
        let values: [f64; 4] = [1.0, 6.0, 3.0, 10.0];
        let bounds: [f64; 4] = [5.0, 5.0, 5.0, 5.0];
        assert_eq!(
            unsafe { flux_constraint_check(values.as_ptr(), bounds.as_ptr(), 4) },
            2
        );
    }

    // --- Spline interpolate ---
    #[test]
    fn test_spline_single_point() {
        let pts: [f64; 1] = [42.0];
        assert!((unsafe { flux_spline_interpolate(pts.as_ptr(), 0.5, 1) } - 42.0).abs() < 1e-10);
    }

    #[test]
    fn test_spline_two_points() {
        let pts: [f64; 2] = [0.0, 10.0];
        assert!((unsafe { flux_spline_interpolate(pts.as_ptr(), 0.0, 2) } - 0.0).abs() < 1e-10);
        assert!((unsafe { flux_spline_interpolate(pts.as_ptr(), 1.0, 2) } - 10.0).abs() < 1e-10);
        assert!((unsafe { flux_spline_interpolate(pts.as_ptr(), 0.5, 2) } - 5.0).abs() < 1e-10);
    }

    #[test]
    fn test_spline_three_points() {
        let pts: [f64; 3] = [0.0, 10.0, 20.0];
        assert!((unsafe { flux_spline_interpolate(pts.as_ptr(), 0.25, 3) } - 5.0).abs() < 1e-10);
    }

    // --- Deadband filter ---
    #[test]
    fn test_deadband_within_threshold() {
        assert!((flux_deadband_filter(10.0, 10.0, 0.5) - 10.0).abs() < 1e-10);
        assert!((flux_deadband_filter(10.3, 10.0, 0.5) - 10.0).abs() < 1e-10);
    }

    #[test]
    fn test_deadband_outside_threshold() {
        assert!((flux_deadband_filter(11.0, 10.0, 0.5) - 11.0).abs() < 1e-10);
        assert!((flux_deadband_filter(8.0, 10.0, 1.0) - 8.0).abs() < 1e-10);
    }

    #[test]
    fn test_deadband_negative() {
        assert!((flux_deadband_filter(-1.0, 0.0, 0.5) - (-1.0)).abs() < 1e-10);
    }
}
