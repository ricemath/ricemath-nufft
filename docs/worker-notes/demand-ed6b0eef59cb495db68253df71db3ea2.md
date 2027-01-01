Implement Python number-form dispatch through the binding generator.
Check registry coverage and preserve existing float behavior.
Add focused tests for forms and conversion errors; run relevant gate steps.
Registry and scalar C ratio API confirmed. Added failing dispatch tests; next add generated wrappers and shared checks.
Generated wrappers now pass initial ratio and lossy-integer tests. Next expand all-form examples, NumPy inference, documentation, and lint checks.
Registry examples pass for plain, f32, ratio, integer, and uncertainty forms. Real NumPy arrays and mixed inputs pass. Added Number types documentation and generator gate check.
Ruff, lint-standard checks, and cargo fmt pass. Running final Python regression tests and checking generated artifacts; full gate is reserved for merge tests.
Final review found iterable inputs could be consumed during type discovery. Materialize them once, and validate explicit precision before inference. Added regression tests for both cases.
Completed implementation and review. All 37 Python tests pass in 3.682 seconds; new form tests complete below one second. Type completeness is 100 percent. Cargo fmt, workspace clippy with warnings denied, Ruff, lint standard, language coverage, page checks, and generator checks pass. Full gate remains for the factory as instructed.
