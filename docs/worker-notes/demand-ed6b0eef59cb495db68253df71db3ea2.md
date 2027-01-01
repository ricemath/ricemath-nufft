Fix the reported Python number-form lint and type findings.
Keep dispatch behavior and generated wrappers consistent with the generator.
Run focused Python tests, generation checks, and required lint commands.
Read the reported files; the code index is empty. Split conversion and test branches, and fix generator types and import layout.
Ruff targeted rules and Pyright now pass; split registry checks retain all form calls. Refurb reports one chained assignment in the C ratio helper.
All 37 Python tests passed. Pyright has zero errors and 100 percent public completeness; cargo fmt, Clippy, lint standard and generator checks pass.
The mw-test wrapper selected Rust tests for the Python path and collected zero; direct unittest discovery ran the Python tests successfully.
Final: fixed every reported finding; 37 Python tests pass, generated files and language coverage agree, and required focused lint checks pass. Full gate is reserved for the factory.
Broad optional scans also found existing unused Plan1 methods and two existing Refurb suggestions in _api.py, outside the reported findings; these were left unchanged.
