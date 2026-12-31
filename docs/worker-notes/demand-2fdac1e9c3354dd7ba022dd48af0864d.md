I will inspect the Ada API and its tests for the eleven named C functions.
I will preserve existing Ada names and record name mappings where they apply.
I will implement missing functions in the current Ada style and add replay checks.
I will regenerate the Ada gap list and run focused checks without the full gate.
The initial check found all eleven names in the gap list. Existing Ada functions and replay tests cover them through dimension-generic calls. I added explicit name mappings and an Ada README, then regenerated the gap list.
The language checker and its self-test pass. A base comparison confirms exactly eleven removals and no added gap. The mw-test wrapper selected zero Ada tests, so I am building and running the existing AUnit suite directly.
The page checker passes. The basics checker first reported the absent generated bibliography page; I am generating that page through its tool before repeating the check. The Ada test build is still running.
Finished: the Ada build and all 35 AUnit tests pass, including both precisions of grid and target replay and rules. Language coverage, its self-test, page checks, basics checks and git diff --check pass. Exactly eleven gaps were removed. The full gate is deferred to merge testing as instructed.
