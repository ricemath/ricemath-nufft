I will inspect the plan, gate composition, and current repository state.
I will add the specified generator and gate step while preserving its required digest.
I will run focused generator and lint checks; the full gate exceeds this run's budget.
Removed the reported unused generator symbols; Ruff, Vulture, generator --check, lint, fmt and Clippy pass.
The checkout's generator is a stub and the specified full-script checksum does not match; the full gate is disallowed by the run budget.
