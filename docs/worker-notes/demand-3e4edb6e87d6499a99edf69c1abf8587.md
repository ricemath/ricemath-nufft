# Worker notes: NUFFT-PACKAGES-CARRY-LICENCE-TEXTS

- Plan: add tools/third_party_notices.py (text from the row), run it with --write to append the licence section to NOTICE.
- Correct libm licence line in NOTICE to MIT and point to the new section.
- Add a gate step running the tool with --check; copy NOTICE and licence files into python/ where wheel workflows copy them.
- Add a Rust test under tests/ that checks NOTICE has the section and libm is MIT.
- Keep edits small; the run has a turn budget.
