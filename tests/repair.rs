// Calls go through `unsafe` so this file also builds against 0.1.0.

use flux_ffi::*;
use std::ptr::null;

#[test]
fn unrepresentable_norm_and_edges_are_minus_one() {
    assert_eq!(flux_eisenstein_norm(i32::MIN, i32::MAX), -1);
    assert_eq!(flux_laman_edges(i32::MAX), -1);
    assert_eq!(flux_laman_edges(-4), -1);
}

#[test]
fn missing_input_never_passes() {
    unsafe {
        assert!(!flux_holonomy_check(null(), 0));
        assert!(!flux_holonomy_check(null(), 3));
        assert_eq!(flux_constraint_check(null(), null(), 1), -1);
        assert_eq!(flux_manhattan_distance(null(), null(), 1), -1);
        assert!(flux_spline_interpolate(null(), 0.5, 2).is_nan());
    }
}

#[test]
fn nan_is_a_violation() {
    let (v, b) = ([f64::NAN, 0.0], [1.0, f64::NAN]);
    assert_eq!(
        unsafe { flux_constraint_check(v.as_ptr(), b.as_ptr(), 2) },
        2
    );
    assert!(flux_deadband_filter(f64::NAN, 1.0, 0.5).is_nan());
    assert!(flux_deadband_filter(2.0, 1.0, -1.0).is_nan());
}

#[test]
fn holonomy_sum_does_not_wrap() {
    let t = [i64::MAX, i64::MAX, 2];
    assert!(!unsafe { flux_holonomy_check(t.as_ptr(), 3) });
}

#[test]
fn encoding_matches_brute_force_nearest_of_48_directions() {
    let step = std::f64::consts::TAU / 48.0;
    for ix in -40i32..=40 {
        for iy in -40i32..=40 {
            let want = if ix == 0 && iy == 0 {
                0
            } else {
                let dot = |k: i32| {
                    let a = k as f64 * step - std::f64::consts::PI;
                    a.cos() * ix as f64 + a.sin() * iy as f64
                };
                let k = (0..48).max_by(|&p, &q| dot(p).total_cmp(&dot(q))).unwrap();
                (ix * ix + iy * iy) * 48 + k
            };
            assert_eq!(
                flux_pythagorean48_encode(ix as f64, iy as f64),
                want,
                "{ix},{iy}"
            );
        }
    }
}

#[test]
fn encoding_refuses_what_it_cannot_hold() {
    for x in [f64::NAN, f64::INFINITY, 50_000.0, 1e300] {
        assert_eq!(flux_pythagorean48_encode(x, 0.0), -1);
    }
}
