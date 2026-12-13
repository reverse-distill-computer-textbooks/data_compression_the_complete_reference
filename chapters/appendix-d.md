# Appendix D. Determinants and Matrices

## D.1 Matrix Operations

Matrix dimensions must match for multiplication; matrix composition need not commute. For a square matrix over the reals, a nonzero determinant means its linear map is invertible. Use a solve rather than forming an explicit inverse for interpolating coefficients; watch conditioning because invertibility alone does not imply a stable computation.

**Example.** `[[2,1],[1,1]]` has determinant 1 and maps `(3,4)` to `(10,7)`. This determinant also permits an integer inverse, a useful property when an integer transform must be exactly reversible. In contrast, `[[2,0],[0,1]]` is invertible over the reals but does not have an integer inverse on all integer output vectors.

## Review

**When is an inverse over the reals insufficient?** When the inverse must keep all results integral or when floating-point conditioning makes the solve unreliable.
