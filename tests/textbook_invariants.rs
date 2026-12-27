use flux_ffi::*;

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
    assert_eq!(flux_eisenstein_norm(3, 2), 7);
    assert_eq!(flux_eisenstein_norm(2, 3), 7);
    assert_eq!(flux_eisenstein_norm(-1, 2), 7);
}

#[test]
fn test_laman_edges_small() {
    assert_eq!(flux_laman_edges(0), 0);
    assert_eq!(flux_laman_edges(1), 0);
    assert_eq!(flux_laman_edges(2), 1);
    assert_eq!(flux_laman_edges(3), 3);
    assert_eq!(flux_laman_edges(4), 5);
}

#[test]
fn test_laman_edge_count_is_laman() {
    assert!(flux_edge_count_is_laman(4, 5));
    assert!(flux_edge_count_is_laman(2, 1));
    assert!(!flux_edge_count_is_laman(4, 4));
    assert!(!flux_edge_count_is_laman(4, 6));
    assert!(flux_edge_count_is_laman(0, 0));
    assert!(flux_edge_count_is_laman(1, 0));
    assert!(!flux_edge_count_is_laman(1, 1));
}

#[test]
fn test_holonomy_check_zero_sum() {
    let transforms: [i64; 4] = [1, 2, -3, 0];
    assert!(unsafe { flux_holonomy_check(transforms.as_ptr(), 4) });
}

#[test]
fn test_holonomy_check_nonzero() {
    let transforms: [i64; 3] = [1, 2, 3];
    assert!(!unsafe { flux_holonomy_check(transforms.as_ptr(), 3) });
}

#[test]
fn test_manhattan_distance_basic() {
    let a: [i32; 3] = [0, 0, 0];
    let b: [i32; 3] = [1, 2, 3];
    assert_eq!(
        unsafe { flux_manhattan_distance(a.as_ptr(), b.as_ptr(), 3) },
        6
    );
}

#[test]
fn test_manhattan_distance_identity() {
    let a: [i32; 3] = [1, 2, 3];
    let b: [i32; 3] = [1, 2, 3];
    assert_eq!(
        unsafe { flux_manhattan_distance(a.as_ptr(), b.as_ptr(), 3) },
        0
    );
}

#[test]
fn test_pythagorean48_encode_origin() {
    assert_eq!(flux_pythagorean48_encode(0.0, 0.0), 0);
}

#[test]
fn test_pythagorean48_encode_unit_x() {
    assert_eq!(flux_pythagorean48_encode(1.0, 0.0), 72);
}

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

#[test]
fn test_spline_interpolate_single_point() {
    let pts: [f64; 1] = [42.0];
    assert!((unsafe { flux_spline_interpolate(pts.as_ptr(), 0.5, 1) } - 42.0).abs() < 1e-10);
}

#[test]
fn test_spline_interpolate_two_points() {
    let pts: [f64; 2] = [0.0, 10.0];
    assert!((unsafe { flux_spline_interpolate(pts.as_ptr(), 0.0, 2) } - 0.0).abs() < 1e-10);
    assert!((unsafe { flux_spline_interpolate(pts.as_ptr(), 1.0, 2) } - 10.0).abs() < 1e-10);
    assert!((unsafe { flux_spline_interpolate(pts.as_ptr(), 0.5, 2) } - 5.0).abs() < 1e-10);
}

#[test]
fn test_deadband_filter_within_threshold() {
    assert!((flux_deadband_filter(10.0, 10.0, 0.5) - 10.0).abs() < 1e-10);
    assert!((flux_deadband_filter(10.3, 10.0, 0.5) - 10.0).abs() < 1e-10);
}

#[test]
fn test_deadband_filter_outside_threshold() {
    assert!((flux_deadband_filter(11.0, 10.0, 0.5) - 11.0).abs() < 1e-10);
    assert!((flux_deadband_filter(8.0, 10.0, 1.0) - 8.0).abs() < 1e-10);
}
