# Appendix I. Interpolating Polynomials

## I.1 One-Dimensional Interpolation

Distinct nodes determine a unique polynomial of degree at most one less than the number of nodes. Lagrange basis functions equal one at their own node and zero at all others. Use local low-degree interpolation for a predictor on smooth data; avoid interpreting an exact fit at nodes as proof of accuracy between or outside them.

**Example.** The nodes `(0,1), (1,2), (2,5)` yield `1+x²`, giving `3.25` at `x=1.5`. A predictive codec can round deterministically and code the sample minus that prediction; the decoder still needs the same rounding rule.

## I.2 Two-Dimensional Interpolation

On a rectangular grid, combine interpolation weights in the two dimensions. Bilinear interpolation is affine along each axis separately and can be useful for image reconstruction across smooth surfaces, but it blurs sharp boundaries and does not preserve all detail.

**Example.** For corners `(0,0)=10`, `(1,0)=14`, `(0,1)=18`, `(1,1)=30`, the midpoint is the average, 18. The cross term is nonzero, so the patch is not a plane. At `(0.25,0.5)` the four weights are `0.375,0.125,0.375,0.125`, giving 16.

## Review

**Why is a useful predictor compatible with lossless compression?** Code the exact residual, then reproduce the prediction deterministically during decoding.
