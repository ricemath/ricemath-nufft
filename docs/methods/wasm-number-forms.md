# JavaScript number forms

These methods adapt the existing Rust functions. They add no new numerical method.
The generator reads `docs/number-forms.tsv` and the existing JavaScript signatures.
It writes the methods and their type declarations together.
Single precision inputs round with `Math.fround`. The bridge selects Rust f32.
Ratio inputs use signed 64-bit components. Integer quotients divide as bigints
before conversion. A quotient that loses integer precision is rejected.
Other quotients round to JavaScript numbers. Scratch lengths remain exact ratios.
The tests in `wasm/tests/number-forms.mjs` check each supported registry row.
Existing fixture replays check the plain methods against native Rust bits.
See the method pages of the underlying transforms for their published formulas.
