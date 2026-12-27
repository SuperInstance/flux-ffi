# flux-ffi

> Unified C FFI layer for fleet math functions: Eisenstein norm, Laman edge count, holonomy sum, Manhattan distance, and a 48-direction lattice code.

## Why it exists

**flux-ffi** provides a minimal, safe C ABI layer for math functions used in music constraint theory and related domains. It is not a general-purpose math library, nor does it perform symbolic computation or complex numerical analysis. It is not a replacement for mature math libraries like BLAS or FFTW, nor for domain-specific tools like constraint solvers or graph libraries. When you need to call these functions from C or another language with C ABI support, and the functions are simple arithmetic or combinatorial, use this crate. When you need more than basic arithmetic or symbolic manipulation, consider alternatives like [num](https://crates.io/crates/num) or [nalgebra](https://crates.io/crates/nalgebra).

Prior-art check (2026-12-27, crates.io API): no crate by that name was found on crates.io in the 2026-12-27 check, and no direct equivalent is claimed for this function set.

## Theory

### Definitions

- **Eisenstein integer**: A complex number of the form `a + bω`, where `ω = e^{2πi/3}` and `a, b` are integers.
- **Laman graph**: A graph that is minimally rigid in the plane, with `2n - 3` edges for `n` vertices (0 for `n < 2`).
- **Holonomy sum**: A sum of integers that must equal zero for a valid transformation sequence.
- **Manhattan distance**: The sum of absolute differences between coordinates of two vectors.
- **Pythagorean 48 code**: A compact encoding of a lattice point using squared distance and sector (0–47) in 48 directions.

### Theorems and Invariants

- **Eisenstein norm**: For integers `a, b`, the norm is `a² - ab + b²`. This is always non-negative and integer-valued.
- **Laman edge count**: For `n ≥ 2`, the count is `2n - 3`. For `n < 2`, it is 0.
- **Holonomy sum**: The sum of values in a sequence must be exactly zero.
- **Manhattan distance**: For vectors of length `n`, the distance is the sum of `|a[i] - b[i]|` for `i = 0..n`. Overflow returns -1.
- **Pythagorean 48 code**: For finite `x, y`, the code is `r²·48 + sector`, where `r² = x² + y²` and `sector` is the angle in 48ths of a turn, modulo 48. Overflow returns -1.
- **Constraint check**: For vectors of length `n`, the count of `values[i] > bounds[i]` is returned. NaN counts as a violation. Overflow returns `INT_MAX`.

### Proof Sketches

- **Eisenstein norm**: The expression `a² - ab + b²` is always ≥ 0 for integer `a, b`. It is computed using `i128` to avoid overflow in intermediate steps.
- **Laman edge count**: The formula `2n - 3` is valid for `n ≥ 2`. For `n < 2`, it returns 0.
- **Holonomy sum**: The sum is computed using `i128` to avoid overflow in intermediate steps.
- **Manhattan distance**: The sum is computed using `i64` with overflow detection via `checked_add`.
- **Pythagorean 48 code**: The code is computed using `atan2` and modulo 48. Overflow is checked against `c_int::MAX`.
- **Constraint check**: The count is computed using `usize` and converted to `c_int`, with overflow returning `INT_MAX`.

### Heuristics

- **Pointer safety**: Functions that take raw pointers are `unsafe`. The caller must ensure memory is valid and aligned.
- **Overflow handling**: Functions return `-1` or `false` or `NaN` for overflow or invalid inputs.
- **Zero-length inputs**: Functions return `false` or `-1` for zero-length inputs.

## Worked examples

### Eisenstein norm

```rust
assert_eq!(flux_ffi::flux_eisenstein_norm(3, 2), 7);
assert_eq!(flux_ffi::flux_eisenstein_norm(0, 0), 0);
assert_eq!(flux_ffi::flux_eisenstein_norm(1, 1), 1);
```

### Laman edge count

```rust
assert_eq!(flux_ffi::flux_laman_edges(4), 5);
assert_eq!(flux_ffi::flux_laman_edges(0), 0);
assert_eq!(flux_ffi::flux_laman_edges(1), 0);
```

### Holonomy check

```text
let transforms: [i64; 4] = [1, 2, -3, 0];
assert!(unsafe { flux_ffi::flux_holonomy_check(transforms.as_ptr(), 4) });
```

### Manhattan distance

```text
let a: [i32; 3] = [0, 0, 0];
let b: [i32; 3] = [1, 2, 3];
assert_eq!(
    unsafe { flux_ffi::flux_manhattan_distance(a.as_ptr(), b.as_ptr(), 3) },
    6
);
```

### Pythagorean 48 code

```rust
assert_eq!(flux_ffi::flux_pythagorean48_encode(0.0, 0.0), 0);
assert_eq!(flux_ffi::flux_pythagorean48_encode(1.0, 0.0), 72); // r2 = 1, sector 24 (sectors counted from the negative x axis; +x is sector 24), code = 1*48 + 24
```

### Constraint check

```rust
let values: [f64; 4] = [1.0, 6.0, 3.0, 10.0];
let bounds: [f64; 4] = [5.0, 5.0, 5.0, 5.0];
assert_eq!(
    unsafe { flux_ffi::flux_constraint_check(values.as_ptr(), bounds.as_ptr(), 4) },
    2
);
```

### Spline interpolation

```rust
let pts: [f64; 2] = [0.0, 10.0];
assert!((unsafe { flux_ffi::flux_spline_interpolate(pts.as_ptr(), 0.5, 2) } - 5.0).abs() < 1e-10);
```

### Deadband filter

```rust
assert!((flux_ffi::flux_deadband_filter(11.0, 10.0, 0.5) - 11.0).abs() < 1e-10);
```

## API guide

### Public signatures

```text
pub extern "C" fn flux_eisenstein_norm(a: c_int, b: c_int) -> i64
pub extern "C" fn flux_laman_edges(vertices: c_int) -> c_int
pub extern "C" fn flux_edge_count_is_laman(vertices: c_int, edges: c_int) -> bool
pub unsafe extern "C" fn flux_holonomy_check(transforms: *const i64, len: usize) -> bool
pub unsafe extern "C" fn flux_manhattan_distance(a: *const c_int, b: *const c_int, len: usize) -> i64
pub extern "C" fn flux_pythagorean48_encode(x: f64, y: f64) -> c_int
pub unsafe extern "C" fn flux_constraint_check(values: *const f64, bounds: *const f64, len: usize) -> c_int
pub unsafe extern "C" fn flux_spline_interpolate(control_points: *const f64, t: f64, n_points: usize) -> f64
pub extern "C" fn flux_deadband_filter(value: f64, baseline: f64, threshold: f64) -> f64
```

### Cost

- **Eisenstein norm**: O(1)
- **Laman edges**: O(1)
- **Edge count is Laman**: O(1)
- **Holonomy check**: O(n)
- **Manhattan distance**: O(n)
- **Pythagorean 48**: O(1)
- **Constraint check**: O(n)
- **Spline interpolate**: O(1)
- **Deadband filter**: O(1)

### Failure modes

- **Eisenstein norm**: Returns -1 if norm overflows `i64`.
- **Laman edges**: Returns -1 if `n < 0` or `2n - 3` overflows `c_int`.
- **Edge count is Laman**: Returns `false` if `edges != 2n - 3`.
- **Holonomy check**: Returns `false` if `ptr` is null or `len == 0`.
- **Manhattan distance**: Returns -1 if `ptr` is null or `len == 0` or sum overflows `i64`.
- **Pythagorean 48**: Returns -1 if `x` or `y` is NaN or infinite or code overflows `c_int`.
- **Constraint check**: Returns -1 if `ptr` is null or `len == 0` or count overflows `c_int`.
- **Spline interpolate**: Returns `f64::NAN` if `ptr` is null or `len == 0` or `t` is NaN.
- **Deadband filter**: Returns `f64::NAN` if any input is NaN or `threshold < 0`.

### Install

```toml
flux-ffi = "0.2"
```

## Honest limitations

- The crate is not audited for numerical robustness.
- Functions that take raw pointers are `unsafe` and require the caller to ensure memory validity.
- The API is not stable and may change between minor versions.
- The crate is not intended for production use without validation.
- The functions are not optimized for performance in all cases.

## Interconnections

This crate is part of the [SuperInstance](https://github.com/SuperInstance) ecosystem and is used by [creative-engine-c](https://github.com/SuperInstance/creative-engine-c), [creative-engine-rust](https://github.com/SuperInstance/creative-engine-rust), and [constraint-toolkit](https://github.com/SuperInstance/constraint-toolkit).

## References

- [SuperInstance](https://github.com/SuperInstance) — Music constraint theory ecosystem.
- [flux-fracture](https://crates.io/crates/flux-fracture) — Related crate for fractal geometry.

## Not this? Look next

- [num](https://crates.io/crates/num) — General number types and math.
- [nalgebra](https://crates.io/crates/nalgebra) — Linear algebra and geometry.

## Goes with

- [constraint-toolkit](https://github.com/SuperInstance/constraint-toolkit) — Constraint validation.
- [creative-engine-rust](https://github.com/SuperInstance/creative-engine-rust) — Creative dynamics.

## Help improve / expand

- File an issue for any incorrect behavior in the API.
- Add invariant tests for edge cases.
- Submit a PR with a new function that fits the API.
- Command: `cargo test` to run all tests.
- Expected: All tests pass.
