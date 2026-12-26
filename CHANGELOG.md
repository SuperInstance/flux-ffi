# Changelog

## 0.2.0

Breaking:
- The four functions that read through pointers are now `unsafe`. The C ABI is unchanged.
- `flux_is_rigid` is renamed `flux_edge_count_is_laman`: it only compares edge counts.
- Missing, empty or unrepresentable input gives -1, false or NaN as documented, where it used to give a passing value, wrap, or abort.
- `flux_constraint_check` counts NaN as a violation.
- `flux_pythagorean48_encode` sectors are 0 to 47, so two different radius/sector pairs no longer share a code. Codes on the negative x axis change.

## 0.1.0

First release.
