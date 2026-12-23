# Worker notes demand-84af328e24cf450daa520fac28d9f59e
- Plan: check branch vs. criteria (bit-equality test vs old code, 2x speed of nufft1, benchmarks.md before/after, gate green).
- Previous runs left docs saying no speedup; need to find hot loops in src/line.rs and src/grid.rs.
- Keep changes small; run focused tests; commit after each part.
- 09:01 checked fft/line: nodes already once per call; fmt diff likely the gate failure; running fmt check + baseline bench
- 09:01 fmt diff fixed (src/line.rs test line). baseline bench: 100k/1024 0.0716 s, 1M/4096 0.5805 s. No bit-preserving hoist found for 2x; reporting PARTIAL
- 09:01 committed fmt fix + benchmark note. Stopping: 2x not reached.
