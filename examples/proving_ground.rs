//! Proving-ground harness for `flux-ffi`: runs the README quick-start workload
//! 20 times, asserting its checks every iteration, and prints a deterministic
//! iteration count plus measured wall time. Same count on every machine;
//! elapsed time is the measured part. See docs/THOR-PROVING-GROUND.md.
#![allow(unused_variables, unused_mut)]

use flux_ffi::{flux_eisenstein_norm, flux_manhattan_distance};

fn main() {
    let iterations: u64 = 20;
    let start = std::time::Instant::now();
    let mut count_checksum: u64 = 0;
    for i in 0..iterations {
        count_checksum += i + 1;
        assert_eq!(flux_eisenstein_norm(3, 2), 7);

        let (a, b) = ([0, 0, 0], [3, 2, -1]);
        // SAFETY: both pointers come from arrays of length 3.
        let dist = unsafe { flux_manhattan_distance(a.as_ptr(), b.as_ptr(), 3) };
        assert_eq!(dist, 6);
    }
    let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
    println!(
        "proving_ground crate=flux-ffi iterations={iterations} count_checksum={count_checksum} elapsed_ms={elapsed_ms:.3}"
    );
}
