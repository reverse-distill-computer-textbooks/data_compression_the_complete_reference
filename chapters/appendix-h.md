# Appendix H. Hashing

## H.1 Hash Functions

Convert a string into a table location. For dictionary matching, a fast rolling hash can avoid rescanning identical-length windows. A hash collision is merely a candidate match: compare the actual bytes before emitting a reference.

**Example.** For a simple base-31 polynomial hash, sliding one position drops the leading byte's weighted contribution, multiplies by 31 and adds the incoming byte, all modulo the table modulus. Test rolling updates against full recomputation on every position.

## H.2 Collision Handling

Chaining stores colliding keys together; open addressing probes alternate slots. Length limits and eviction policies in a compressor trade match quality for bounded CPU and memory, but must never permit a falsely reported match.

**Example.** With `h(key) = key mod 8`, keys 7, 15 and 23 collide. Linear probing can occupy 7, 0, 1; clearing slot 0 without a tombstone or repair can cause lookup for 23 to terminate early.

## Review

**What guarantees exactness if two strings hash alike?** Confirm their bytes and length before selecting a back-reference.
