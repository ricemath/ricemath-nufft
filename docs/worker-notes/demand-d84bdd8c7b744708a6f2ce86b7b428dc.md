# Worker notes demand-d84bdd8c7b744708a6f2ce86b7b428dc
- Goal: R page r/README.md install block works in fresh clone; add testthat test running README examples.
- Plan: read AGENTS.md, r/README.md, r/src/Makevars, r/tests/testthat/, then edit.
- Not running full gate (time limit); run only focused R/cargo checks if available.
- Install: edit r/README.md Install section; test: new r/tests/testthat/test-readme-examples.R; building capi in bg (/tmp/capi_build.log)
- Edited README install block and added test-readme-examples.R; next: verify build/install/test
- Install via README block OK; readme test rerun. Cleaning r/src build artifacts with git clean.
- Test now fails (not skips) when README missing. Committing.
