#include <stdarg.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>

/**
 * Eisenstein integer norm: |a + bω|² = a² - ab + b²
 */
int64_t flux_eisenstein_norm(int a, int b);

/**
 * Laman graph edges: 2n - 3 for n >= 2
 */
int flux_laman_edges(int vertices);

/**
 * Check if (vertices, edges) satisfies Laman rigidity condition
 */
bool flux_is_rigid(int vertices, int edges);

/**
 * Holonomy check: sum of transforms should be identity (zero for our encoding)
 */
bool flux_holonomy_check(const int64_t *transforms, uintptr_t len);

/**
 * Manhattan (L1) distance between two integer vectors
 */
int64_t flux_manhattan_distance(const int *a, const int *b, uintptr_t len);

/**
 * Pythagorean 48-cell encoding: maps (x,y) to a lattice index
 */
int flux_pythagorean48_encode(double x, double y);

/**
 * Count how many constraints are violated: values[i] > bounds[i]
 */
int flux_constraint_check(const double *values, const double *bounds, uintptr_t len);

/**
 * Simple linear interpolation along control points at parameter t ∈ [0,1]
 */
double flux_spline_interpolate(const double *control_points, double t, uintptr_t n_points);

/**
 * Deadband filter: return value if |value - baseline| > threshold, else baseline
 */
double flux_deadband_filter(double value, double baseline, double threshold);
