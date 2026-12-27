//! Basic example for `flux-ffi`, from the README quick-start (verified as a doctest where the crate includes it).
#![allow(unused_variables, unused_mut)]

use flux_ffi::{flux_eisenstein_norm, flux_manhattan_distance};

fn main() {
    assert_eq!(flux_eisenstein_norm(3, 2), 7);

    let (a, b) = ([0, 0, 0], [3, 2, -1]);
    // SAFETY: both pointers come from arrays of length 3.
    let dist = unsafe { flux_manhattan_distance(a.as_ptr(), b.as_ptr(), 3) };
    assert_eq!(dist, 6);
    println!("flux-ffi basic example ok");
}
