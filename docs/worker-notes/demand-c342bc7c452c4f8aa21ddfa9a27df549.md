Start: read AGENTS.md, inspect blood/nufft/grid.blood, port grid fns 4-6.
Plan: append grid_modes/interpolate/variance-two helpers + nufft2_2d(_f32), nufft2_2d_u(_f32), nufft1_3d(_f32) to grid.blood; tests; blood_table cases; check replay.
Blood fns appended (untested). Next: example rust cases, check main.blood rows, tests, run.
example rust cases written; building
Rust example ok (445 rows). Next: check/main.blood rows + tests + blood test.
blood test (69) + lint ok, replay 445 ok. Next: update mjs tests, node replay, cargo test, commit
