#include <stdarg.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>

/**
 * Eisenstein integer norm: a² - ab + b².
 *
 * Returns -1 if the norm does not fit in `int64_t`.
 */
int64_t flux_eisenstein_norm(int a, int b);

/**
 * Edge count of a minimally rigid (Laman) graph in the plane: 2n - 3.
 *
 * Returns 0 for 0 or 1 vertices, and -1 for a negative count or if 2n - 3 does
 * not fit in `int`.
 */
int flux_laman_edges(int vertices);

/**
 * Whether the edge count equals the Laman count (2n - 3, or 0 below 2 vertices).
 *
 * This is a necessary condition for minimal rigidity, not a sufficient one: it
 * never looks at which vertices the edges join.
 */
bool flux_edge_count_is_laman(int vertices, int edges);

/**
 * Whether the values sum to zero. The sum is exact.
 *
 * Returns false for a null or unusable pointer and for `len == 0`.
 *
 * # Safety
 * A non-null, aligned `transforms` must point to `len` readable `int64_t`.
 */
bool flux_holonomy_check(const int64_t *transforms, uintptr_t len);

/**
 * Manhattan (L1) distance between two integer vectors.
 *
 * Returns -1 for a null or unusable pointer, or if the sum does not fit in
 * `int64_t`. Two vectors of length 0 are at distance 0.
 *
 * # Safety
 * Non-null, aligned `a` and `b` must each point to `len` readable `int`.
 */
int64_t flux_manhattan_distance(const int *a, const int *b, uintptr_t len);

/**
 * Code for the lattice point nearest (x, y): `r2 * 48 + sector`.
 *
 * `r2` is the squared length of the rounded point and `sector` (0..=47) is the
 * nearest of 48 equal directions, counted from the negative x axis. The origin
 * is 0. Different points can share a code.
 *
 * Returns -1 for NaN or infinite input, or if the code does not fit in `int`.
 */
int flux_pythagorean48_encode(double x, double y);

/**
 * Count the constraints `values[i] <= bounds[i]` that do not hold.
 *
 * A NaN on either side counts as a violation. Returns -1 ("not known") for a
 * null or unusable pointer and for `len == 0`. Counts above `INT_MAX` are
 * reported as `INT_MAX`.
 *
 * # Safety
 * Non-null, aligned `values` and `bounds` must each point to `len` readable
 * `double`.
 */
int flux_constraint_check(const double *values, const double *bounds, uintptr_t len);

/**
 * Piecewise linear interpolation through control points, `t` clamped to [0, 1].
 *
 * Returns NaN for a null or unusable pointer, no points, or a NaN `t`.
 *
 * # Safety
 * A non-null, aligned `control_points` must point to `n_points` readable
 * `double`.
 */
double flux_spline_interpolate(const double *control_points, double t, uintptr_t n_points);

/**
 * Deadband filter: `value` if it is more than `threshold` from `baseline`,
 * else `baseline`.
 *
 * Returns NaN if any input is NaN or `threshold` is negative.
 */
double flux_deadband_filter(double value, double baseline, double threshold);
