# Appendix F. Fourier Transform

## F.1 The Frequency Domain

A discrete Fourier transform rewrites a finite block as coefficients of complex sinusoids. DC represents the mean up to convention; coefficient magnitude measures strength and phase captures timing. The transform itself is not compression: savings require compact coding, or quantization/discarding with a stated loss budget.

**Example.** For `[1,0,−1,0]`, the unnormalized four-point DFT is `[0,2,0,2]`. The two nonzero bins are a conjugate pair for a real signal. An off-bin tone spreads across bins, so keeping only the largest bin may noticeably distort reconstruction.

## Review

**Does a Fourier transform lower the number of coefficients?** No. It changes representation and may concentrate energy, enabling subsequent coding or approximation.
