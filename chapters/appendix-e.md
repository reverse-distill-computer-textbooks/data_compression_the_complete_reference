# Appendix E. Error Correcting Codes

## E.1 First Principles

Compression removes exploitable redundancy; channel coding adds controlled redundancy to detect or repair errors. Characterize the channel and decide which failure is worse: rejecting good data, silently accepting bad data, or retransmitting. For a compressed stream, protect framing metadata as well as payload.

**Example.** If a single bit flips in a variable-length stream, token boundaries can shift and the apparent damage can continue long after the flip. Protect independently framed blocks so later blocks can still be decoded.

## E.2 Voting Codes

Odd repetition permits majority voting without ties. This is simple and useful for intuition but inefficient: repeating each bit three times transmits three channel bits for one information bit.

**Example.** Encode `1` as `111`; receive `101` and decode `1`. Independent flips of probability `p` cause failure with probability `3p²(1−p)+p³`; a correlated error across all three copies defeats the independence assumption.

## E.3 Check Bits

A check bit records a relationship among selected data bits. Distinct overlapping relationships make error locations distinguishable. Use them when the decoder can verify the same group structure without sharing the original data.

**Example.** Check one group containing data positions A and B, another containing B and C. A flip in A fails the first, a flip in C fails the second, and a flip in B fails both. A practical code also distinguishes errors in the check positions themselves.

## E.4 Parity Bits

Even parity sets a bit so the XOR of all protected bits is zero. It detects any odd number of flips but cannot identify their location and misses even numbers. Use it for a cheap sanity check when its limits are acceptable.

**Example.** `1101` needs an appended `1`. Flipping its first two bits changes it to `00011`, whose XOR is still zero.

## E.5 Hamming Distance and Error Detecting

Hamming distance counts positions that differ. A code with minimum distance `d` can detect up to `d−1` flips if the decoder only checks membership, or correct up to `floor((d−1)/2)` by nearest distance in a bounded-error setting.

**Example.** `000` and `111` are distance three. Receiving `011` guarantees the transmitted word changed if at most two flips are permitted, but correcting to `111` is safe only under the one-flip assumption.

## E.6 Hamming Codes

Number positions starting at one. Put check bits at powers of two; a parity-check column is that position's binary label. With at most one error, the syndrome equals the position number. Use ordinary Hamming coding when the error model justifies that bounded guarantee.

**Example.** For positions 1 through 7, a flip at position 6 fails the parity tests for weights 2 and 4, and the syndrome is 6. Two errors at positions 2 and 4 produce the same syndrome; an ordinary one-error decoder would add a third flip.

## E.7 The SEC-DED Code

One overall parity bit extends a Hamming code so single errors can be corrected and double errors detected. Interpret both the Hamming syndrome and across-word parity before flipping any bit.

**Example.** A zero syndrome with odd overall parity points to the added parity bit. A nonzero syndrome with even overall parity signals a double error under the two-flip assumption and must not trigger a repair.

## E.8 Generating Polynomials

Represent a binary word by a polynomial over `GF(2)`, so addition is XOR. In a systematic cyclic construction, append the remainder after dividing a shifted message by the generator; receivers check divisibility. Use the generator specified by a protocol, including its initialization and bit-order conventions.

**Example.** With generator `x³+x+1`, message `x` becomes `x⁴` after shifting. The remainder is `x²+x`, so the transmitted word represents `x⁴+x²+x`; it is exactly divisible by the generator.

## Review

**Can two flipped bits pass ordinary parity?** Yes; their XOR changes cancel. SEC-DED uses the separate syndrome to distinguish such cases within its design assumptions.
