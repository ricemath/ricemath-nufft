Read the repository plan and rules before changing code.
Check the retained Go and Python coverage failures for generated number forms.
Keep checks for handwritten public functions and exclude generated forms only.
Run focused tests and relevant lint steps; the factory runs the full gate.
The Go parser already excludes generated forms and has a regression test. Python still counts them; its first run needs the C library built before the reported failure can be reproduced.
Reproduced the Python failure for nudft1_direct_ratio after building the C library. Added a failing parser regression, then excluded only number forms declared in generated Rust files. The focused Go coverage tests pass.
The mw-test wrapper collected no tests for the Python file; use the gate's unittest command for Python and mw-test for Rust.
Python coverage now passes, including the new handwritten-name regression. The generator check passes for all six modules. Focused Rust number-form checks and required lint commands are running.
All 26 Python binding tests and all 11 Rust number-form integration tests pass. Cargo fmt, workspace Clippy, the lint standard and its self-test, and the gate's Ruff command pass. An extra strict Ruff run outside the gate's configured Python file set reported existing unittest style findings; keep the original checks and use the declared lint scope.
The mw-test wrapper also collected zero tests for a Rust path. Direct focused cargo test runs execute the intended tests; run generated examples by their _forms suffix next.
The 11 generated example tests and seven Rust fixture replay tests pass. No source or fixture value changed in this fix. The Go coverage race check is still running; the full gate remains reserved for factory verification.
Final: the Go coverage tests pass with the race detector. Python coverage rerun, fixture integrity, joined parts, and Ruff formatting with the repository configuration pass. The fix is complete; the factory must run the full gate to confirm GATE GREEN.
