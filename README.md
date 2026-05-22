# flux-ffi

C FFI layer for FLUX VM math primitives. Provides `#[no_mangle] extern "C"` bindings to constraint-theory and geometry operations used by the FLUX bytecode runtime and across the Cocapn fleet.

## What It Does

Exports math functions as a C-compatible library with an auto-generated header (`include/flux_ffi.h` via cbindgen). These are the low-level primitives that the FLUX VM calls from its constraint opcodes:

- **Eisenstein integer norm** — lattice distance metric
- **Laman graph edges / rigidity** — structural rigidity theory
- **Holonomy check** — closed-loop transform verification
- **Pythagorean 48-cell encoding** — direction quantization to 48 sectors
- **Manhattan distance** — L1 norm for integer vectors
- **Constraint checking** — bound violation counting
- **Spline interpolation** — linear interpolation along control points
- **Deadband filter** — sub-threshold noise suppression

## Building

```bash
cargo build --release
```

Generates `include/flux_ffi.h` and produces both static and shared libraries.

## Usage from C

```c
#include "flux_ffi.h"

// Eisenstein norm: 2² - 2*3 + 3² = 7
int64_t norm = flux_eisenstein_norm(2, 3);

// Laman edges for 4 vertices: 2*4 - 3 = 5
int edges = flux_laman_edges(4);

// Rigidity check
bool rigid = flux_is_rigid(4, 5);  // true

// Deadband filter
double val = flux_deadband_filter(10.3, 10.0, 0.5);  // 10.0 (within band)

// Holonomy: sum of transforms must be zero
int64_t transforms[] = {1, 2, -3, 0};
bool trivial = flux_holonomy_check(transforms, 4);  // true

// Constraint violations
double vals[] = {1.0, 6.0, 3.0, 10.0};
double bounds[] = {5.0, 5.0, 5.0, 5.0};
int violated = flux_constraint_check(vals, bounds, 4);  // 2

// Manhattan distance
int32_t a[] = {0, 0, 0};
int32_t b[] = {1, 2, 3};
int64_t dist = flux_manhattan_distance(a, b, 3);  // 6

// Spline interpolation between two points
double pts[] = {0.0, 10.0};
double mid = flux_spline_interpolate(pts, 0.5, 2);  // 5.0
```

## API Reference

| Function | Signature | Returns |
|----------|-----------|---------|
| `flux_eisenstein_norm` | `(c_int, c_int) → i64` | a² - ab + b² |
| `flux_laman_edges` | `(c_int) → c_int` | 2n - 3 |
| `flux_is_rigid` | `(c_int, c_int) → bool` | edges == 2n - 3 |
| `flux_holonomy_check` | `(*i64, usize) → bool` | sum == 0 |
| `flux_manhattan_distance` | `(*c_int, *c_int, usize) → i64` | Σ|xᵢ - yᵢ| |
| `flux_pythagorean48_encode` | `(f64, f64) → c_int` | sector index |
| `flux_constraint_check` | `(*f64, *f64, usize) → c_int` | violation count |
| `flux_spline_interpolate` | `(*f64, f64, usize) → f64` | interpolated value |
| `flux_deadband_filter` | `(f64, f64, f64) → f64` | val or baseline |

## Running Tests

```bash
cargo test
```

## Related

- [superinstance-ffi](https://github.com/SuperInstance/superinstance-ffi) — Companion FFI crate with WASM support and additional functions (cascade match, spline with 2D control points)
- [flux-isa](https://github.com/SuperInstance/flux-isa) — FLUX bytecode spec that consumes these primitives
- [constraint-theory-core](https://github.com/SuperInstance/constraint-theory-core) — The Rust library these bindings wrap

## License

MIT
