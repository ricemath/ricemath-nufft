<!-- user-page -->
# Examples from daily work

Each example below is one program: `examples/daily_work.rs`. The gate runs it and compares its output with the block at the end of this page. A point is a time in radians of one cycle. A value is in volts.

## Example 1: readings at uneven times

A sensor gives six voltages at uneven times. You want three evenly spaced Fourier modes. Call `nufft1` with the times, the voltages, `Sign::Minus` and an accuracy of 1e-9. Mode 1 is the middle mode. Its imaginary part is zero, and its real part is 1.9 volt.

## Example 2: the wave at chosen times

You have the three modes of example 1. You want the wave at the times 0, 1 and 2 radians. Call `nufft2` with those times and `Sign::Plus`. Each result is a complex number in volts.

## Example 3: amplitude and phase with uncertainty

Each voltage of example 1 is known to 0.05 volt. Call `nufft1_u` with that standard deviation, then call `polar` on mode 1. You get an amplitude and a phase, each with its standard deviation. The amplitude is in volts. The phase is in radians.

## Output

<!-- examples-output:begin -->
```text
example 1: readings at uneven times
  mode 0: 3.4263 -0.0600i volt
  mode 1: 1.9000 +0.0000i volt
  mode 2: 3.4263 +0.0600i volt
example 2: wave value at chosen times
  t = 0.0 rad: 8.7527 +0.0000i volt
  t = 1.0 rad: 5.5015 -0.0000i volt
  t = 2.0 rad: -1.0609 -0.0000i volt
example 3: amplitude and phase with uncertainty
  amplitude 1.9000 +/- 0.1225 volt, phase 0.0000 +/- 0.0645 rad
```
<!-- examples-output:end -->
