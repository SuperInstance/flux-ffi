# flux-ffi

> Small fleet-math functions with a C ABI — Eisenstein norm, Laman edge count, holonomy sum, Manhattan distance, and a 48-direction lattice code

Part of the [SuperInstance](https://github.com/SuperInstance) music constraint theory ecosystem.

## What It Does

**flux-ffi** is written in Rust and exports plain `extern "C"` functions, so C (or anything that speaks C) can call them. It builds as a static library, a shared library and a Rust library. The header is `include/flux_ffi.h`.

These functions were chosen with music constraint theory in mind: **Eisenstein integers** (`a + bω`, `ω = e^{2πi/3}`) live on a hexagonal lattice, and **Laman graphs** describe which constraint sets are just enough to be rigid. The functions themselves are plain arithmetic.

## Install

```sh
cargo add flux-ffi
```

## Building

```sh
cargo build --release   # target/release/libflux_ffi.a and .so
cargo test
```

## Quick Start

```rust
use flux_ffi::{flux_eisenstein_norm, flux_manhattan_distance};

assert_eq!(flux_eisenstein_norm(3, 2), 7);

let (a, b) = ([0, 0, 0], [3, 2, -1]);
// SAFETY: both pointers come from arrays of length 3.
let dist = unsafe { flux_manhattan_distance(a.as_ptr(), b.as_ptr(), 3) };
assert_eq!(dist, 6);
```

From C:

```c
#include "flux_ffi.h"

int main(void) {
    double v[] = {1.0, 6.0}, b[] = {5.0, 5.0};
    return flux_constraint_check(v, b, 2); /* 1 violation */
}
```

## API

| Function | What it returns |
|---|---|
| `flux_eisenstein_norm(a, b)` | a² − ab + b²; -1 if it does not fit |
| `flux_laman_edges(n)` | 2n − 3 (0 for n = 0 or 1); -1 if negative or too large |
| `flux_edge_count_is_laman(n, e)` | whether `e` equals that count. A necessary condition only: it does **not** test rigidity |
| `flux_holonomy_check(t, len)` | whether the values sum to exactly zero; false if missing or empty |
| `flux_manhattan_distance(a, b, len)` | L1 distance; -1 if missing or too large |
| `flux_pythagorean48_encode(x, y)` | `r²·48 + sector` for the rounded point, sector 0–47; -1 if not representable. Not unique per point |
| `flux_constraint_check(v, b, len)` | number of `v[i] <= b[i]` that do not hold (NaN does not hold); -1 if missing or empty |
| `flux_spline_interpolate(p, t, n)` | piecewise **linear** interpolation; NaN if missing |
| `flux_deadband_filter(v, base, th)` | `v` if more than `th` from `base`, else `base`; NaN for NaN or negative input threshold |

Functions that take pointers are `unsafe` in Rust: the memory must really hold `len` values. Null, misaligned and impossibly long inputs are refused.

## Related Repos

- [**creative-engine-c**](https://github.com/SuperInstance/creative-engine-c) — C implementation of creative dynamics
- [**creative-engine-rust**](https://github.com/SuperInstance/creative-engine-rust) — Rust creative dynamics
- [**constraint-toolkit**](https://github.com/SuperInstance/constraint-toolkit) — constraint validation
- [**flux-genome**](https://github.com/SuperInstance/flux-genome)
- [**flux-hyperbolic**](https://github.com/SuperInstance/flux-hyperbolic) — hyperbolic tradition embeddings

## Version history

- **0.2.0** — pointer functions are `unsafe`; missing or impossible input no longer passes. See `CHANGELOG.md`; release dates: see crates.io.

## Installation

```toml
[dependencies]
flux-ffi = "0.2"
```

## Limitations

This is a 0.x research-grade crate: the API may change between minor versions, and it has not been independently audited. Where results are numerical, they are computed in floating point with tolerances, so validate against your own references before relying on them in production.

## Links

- API docs: https://docs.rs/flux-ffi
- crates.io: https://crates.io/crates/flux-ffi
- Sibling crate: [flux-fracture](https://crates.io/crates/flux-fracture)

## License

MIT
