# Worker notes: NUFFT-PACKAGES-CARRY-LICENCE-TEXTS

- Plan: add tools/third_party_notices.py (text from the row), run it with --write to append the licence section to NOTICE.
- Correct libm licence line in NOTICE to MIT and point to the new section.
- Add a gate step running the tool with --check; copy NOTICE and licence files into python/ where wheel workflows copy them.
- Add a Rust test under tests/ that checks NOTICE has the section and libm is MIT.
- Keep edits small; the run has a turn budget.
- Done: tool written and run; NOTICE section added (libm only); gate steps added; wheel and npm copies added; notice_licences test passes (3); tool --check passes.
- Not verified: full gate (fortran, java, etc. tools missing here); node package.mjs needs a wasm build not done here.
- Last line: committing now. Left python/LICENSE-* tracked as before; root .gitignore not edited (out of scope list).
