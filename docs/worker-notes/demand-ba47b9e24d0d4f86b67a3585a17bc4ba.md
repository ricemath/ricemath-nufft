Implement the two- and three-dimensional NUFFT functions and uncertainty forms.
Read the plan and permitted sources, then reuse the existing transform contracts.
Start with a failing grid test. Keep fixtures and oracle code unchanged.
Run focused tests and the project gate; record evidence and remaining limits.
- 2026-12-22T18:04:15Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-ba47b9e24d0d4f86b67a3585a17bc4ba.md, tests/grid.rs.
The initial test failed on missing exports. Tensor spreading, axis FFTs, and doubled-frequency uncertainty sums are now written; next add full fixture and derivative checks.
Fixture replay and random direct-sum tests are written for both precisions and signs. Fixed the integer frequency lookup and recursive stencil lint; next verify uncertainty against an independent sum.
All six focused tests passed in 28.80 seconds, including every fixture, both precisions, all epsilon decades, direct covariance sums, bit equality, and four fixed-seed Monte Carlo cases. Next add invalid-input coverage and finish lint checks.
Clippy found only test structure issues; split long uncertainty helpers and kept error tests short. Added named input errors, short buffers, invalid uncertainties, empty points, and large finite coordinates.
Added all eight API error suites. Their first run exposed output/variance validation order; validate the transform shape before uncertainty buffers. Cached each axis stencil to remove repeated kernel evaluation inside tensor products.
All 19 grid tests now pass in 25.61 seconds. Invalid arguments leave outputs unchanged. The full gate and release-mode million-point timings are running; fixtures and oracle sources remain unchanged.
The gate passed its default-feature tests, examples, and lint checks; no-default-feature checks are in progress. Added larger non-fixture shapes to exercise several grid sizes. The release timing driver now links against the local dependency artifacts.
The release timing run completed: one million points took 0.758094 s in 1D, 4.065597 s in 2D, and 27.976614 s in 3D, with eight modes per axis at epsilon 1e-6. Recorded the method and limits in docs/grid-measurements.md.
Larger release grids also agree with direct sums: relative L2 errors range from 2.627333e-15 to 1.059458e-13 at epsilon 1e-12. The final gate includes all 20 grid tests.
Final verification: 20 default-feature grid tests passed in 29.99 seconds. All four invalid-uncertainty suites passed separately. No fixture, oracle, seed signature, plan, or gate changes were made.
