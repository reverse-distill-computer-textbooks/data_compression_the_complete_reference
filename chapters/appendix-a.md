# Appendix A. The ASCII Code

## A.1 ASCII Features

A codec sees integers before it sees letters. Seven-bit ASCII assigns values 0–127, splitting printable characters (32–126) from controls (0–31 and 127). This is useful when a file syntax explicitly defines ASCII delimiters. Do not treat bytes above 127 as characters from a universal “extended ASCII”: their meaning depends on the encoding. UTF-8 agrees with ASCII only for the first 128 values.

**Example.** The sequence `41 0D 0A` in hexadecimal is `A` followed by CR/LF. A text reader can present that as one line ending, but exact decompression must restore both bytes. Verify round trips on byte arrays, not on lines read through a text API.

## Review

**What does lossless mean for CR/LF?** Both original control bytes must be recovered even if the display shows one newline.
