# Appendix G. Group 4 Codes Summary

Group 4 (ITU-T T.6) compresses bilevel pages by comparing changing elements on the coding line with the preceding reconstructed line. Start with the prescribed all-white reference. Where the next transitions align, a vertical mode encodes their small displacement; pass mode advances past a reference-line run that lies before the next current transition. Horizontal mode supplies two explicit run lengths when that comparison does not efficiently describe progress. These are decisions about transition positions, not about grayscale intensity.

Consider a page of nearly vertical black stripes. Successive lines mostly place their transitions at the same columns, so vertical-zero modes dominate once the stripes appear. Now remove a narrow stripe from the current row while retaining it in the reference row. Passing the reference pair prevents the decoder from inventing a transition in the current row. Use a validated syntax table and track the current color and line width independently; a mistaken end-of-line condition can otherwise corrupt the next line. For a decoder test, start with identical rows, then add a displacement and a missing stripe, checking pixel equality and the exact output width on each row.

## Review

**Why can a bad reference line affect subsequent lines?** Each newly reconstructed row can become the next reference. A reset or independently framed block limits propagation.
