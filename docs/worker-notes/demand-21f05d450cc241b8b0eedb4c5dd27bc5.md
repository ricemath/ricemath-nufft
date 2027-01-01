I will check the Perl API and the eight reported language gaps.
I will add missing bindings and replay tests using existing repository data.
I will update Perl documentation and regenerate its gap list.
I will run focused checks; the full gate is reserved for factory validation.
The grid scratch API already selects dimensions by shape. Type 3 can use its existing public names with coordinate rows; I will test this dispatch and record the aliases.
- 2027-01-01T01:20:48Z launcher: no commit for 57 s; 155 s elapsed. Files changed so far: docs/worker-notes/demand-21f05d450cc241b8b0eedb4c5dd27bc5.md, perl/t/10-replay.t, perl/t/lib/Replay.pm.
The new replay test failed on 2D scratch sizing before the fix (289 instead of the saved 17733). The implementation now selects the C dimension from coordinate rows and rejects inconsistent row widths.
The saved API replay passed in five seconds. The coverage tool reports 62 functions across 13 languages with no errors. Added nonzero variance comparisons, row-width errors, empty-set cases, and both grid scratch aliases.
Nonzero variance and malformed-row checks passed. Empty inputs still require the core's nonzero scratch size; I corrected the new edge test to use the reported size, without changing saved data.
