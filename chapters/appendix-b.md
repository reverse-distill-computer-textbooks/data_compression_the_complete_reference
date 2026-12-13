# Appendix B. Bibliography

## B.1 General Works

A general reference helps compare families by assumptions: statistical codes estimate surprise, dictionary methods exploit recurring substrings, and transforms concentrate signal structure. Use general works to choose candidates and recover vocabulary, not to establish a format's exact bit patterns.

**Example.** Start with a general reference to decide whether repeated prefixes in timestamped logs suggest a dictionary baseline. Then measure both encoded bytes and decoding time against a context-coding baseline on held-out logs.

## B.2 References

Trace the original algorithm or format specification when an exact build or historical claim matters. Record authors, title, date, version and stable location, and separate documented facts from your implementation choices.

**Example.** If a fax decoder disagrees with a file, use the applicable profile of ITU-T T.6 to check modes and boundary handling. A tutorial implementation can be an independent test fixture, but a successful round trip with your own encoder is not independent evidence.

## Review

**Where should you verify an exact mode table?** The applicable normative specification, not a secondary worked example.
