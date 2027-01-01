# C scalar number forms

## scratch_len_ratio

This wrapper uses the scratch count rule in [line](line.md#nufft_scratch_len).
It checks a zero denominator before conversion. It checks an integral value
with the existing exact integer conversion. Other ratios round once to f64.
The count is an exact integer. It is returned with denominator 1.
A count above the signed 64-bit range gives an overflow error.
No output changes on error. No buffer is allocated.

## scratch_len_i64

This wrapper uses the same rule. It treats the integer as a ratio over 1.
It rejects an integer that f64 cannot hold exactly before calling the core.
The output and errors are the same as for the ratio wrapper.
