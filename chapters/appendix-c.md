# Appendix C. Curves That Fill Space

## C.1 The Hilbert Curve

A finite Hilbert traversal visits a square grid one cell at a time, with successive cells sharing an edge. Recursive rotations and reflections connect four copies without jumps. Use it to turn nearby image samples into a stream when the source has local correlation; not every pair of neighboring pixels will end up near each other in the order.

**Example.** An order-one traversal can go `(0,0), (0,1), (1,1), (1,0)`. Consecutive Manhattan distances are all one; ordinary row-major order jumps diagonally at the row boundary.

## C.2 The Sierpinski Curve

A Sierpiński space-filling construction provides a different recursively repeated ordering. Distinguish a finite drawing or discretization from the limiting curve; it is the limit that fills the region in the mathematical sense. Use alternate traversals when testing whether a model benefits from their particular locality.

**Example.** Subdivide a square into triangular pieces and compare the aggregate predictor residual of a traversal that respects those boundaries with a Hilbert traversal on the same sampled diagonal-edge image. Orientation can change the result.

## C.3 Traversing the Hilbert Curve

Maintain orientation as recursion enters quadrants; either emit the coordinates or compute them from an index. For indexing the whole grid with no materialized table, rank/unrank routines are useful, but endpoint continuity is an essential invariant.

**Example.** For a `4 × 4` test, require 16 distinct in-range coordinates, Manhattan distance one at every step and `rank(unrank(i)) == i` for each index.

## C.4 Traversing the Peano Curve

A Peano construction uses a three-by-three recursive partition rather than the Hilbert curve's two-by-two partition. Choose consistent child orientations so the exit and entry meet across shared edges. This is useful for square arrays of side `3^n`, or when the codec explicitly defines padding and clipping.

**Example.** A `3 × 3` base traversal can snake through three columns, alternating up and down. Merely concatenating nine translated base traversals at the next refinement fails unless child orientations are reconciled.

## C.5 L Systems

An L-system rewrites a string in parallel; a turtle interpreter can map symbols to forward movement and turning. Grammar rules and the start symbol encode the recursive pattern compactly, so use them to describe a curve generator rather than store each segment.

**Example.** The toy rule `F → F+F-F-F+F` with right-angle turns turns one forward segment into five. After two expansions there are 25 forward steps. Treat `+` and `-` as turns, and stream expansions at high depth to avoid a giant intermediate string.

## Review

**Why check both adjacency and uniqueness?** A repeated or missing cell can satisfy adjacency without producing a reversible permutation.
