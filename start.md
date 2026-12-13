# Start here

Compression works when a model makes likely events cheap to describe. A transform can expose structure before any bits are saved. A lossy codec reduces demanding detail, so its reconstruction must be judged against an explicit use case rather than just a compression ratio.

## Pick an entry point

- [Chapter 1](chapters/01.md) asks what can be simplified without changing the data.
- [Chapter 2](chapters/02.md) turns probability models into short descriptions and explains why a code must be decodable.
- [Chapter 3](chapters/03.md) uses repeated strings and synchronized dictionaries rather than a probability per isolated symbol.
- [Chapter 4](chapters/04.md) distinguishes image predictors, transform coding and progressively refinable representations.
- [Chapter 5](chapters/05.md) rearranges data and changes the modeling unit. The [appendices start with byte conventions](chapters/appendix-a.md) and review the mathematical and coding tools these methods depend on.

## Reversible block lab

![Rotate and sort the word banana; the last column is nnbaaa and the original is on zero-based row 3](images/bwt-rows.svg)

Run the [Python implementation](examples/python/bwt.py) or [Rust implementation](examples/rust/bwt.rs), then inspect [the tests](tests/test_bwt.py). For the byte string `banana`, the transform returns `nnbaaa` and zero-based primary row 3. Move-to-front replaces each byte by its current rank in an initially increasing list of all 256 bytes, giving hex ranks `6e0063630000`. The zeroes indicate immediately repeated choices after an alphabet update.

The decoder reverses move-to-front, then matches each last-column occurrence to the same-ranked occurrence of that byte in the sorted first column. The primary row tells it which rotation to return. The inverse is tested on produced transforms, not claimed to detect all malformed or corrupt blocks.

**Try it:** Make the input periodic, such as `xyxyxy`. What changes when rotations tie? The lab breaks ties by rotation offset, so Python and Rust report the same primary index, but equal rotation strings decode to the same content. Measure total encoded bits only after supplying a code for the ranks and counting the framing overhead.
