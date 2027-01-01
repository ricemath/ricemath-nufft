Read the repository rules and inspect the retained Python number dispatch failure.
Keep the existing work packet and the public API behavior.
Add focused regression evidence for dispatch and the numbered acceptance criteria.
Run the permitted focused checks; the launcher runs the full gate.
The assistant example builder does not reconstruct complex records from the generated Number union; added a regression that runs its check and self-test before the fix.
The new test reproduced both retained traceback paths; the other 11 number-form tests passed. The mw-test wrapper routes Python file names to Cargo in this project and collected zero tests. Run the focused unittest commands directly with the built C library.
The fix reconstructs complex records when complex is a member of the numeric hint. All 12 number-form tests now pass in under one second; formatting, Clippy, lint standard v1, Ruff, and language coverage passed. Fixture and compatibility checks are running.
Finished: 12 number-form tests and 27 fixture, error, uncertainty, scratch, coverage, README, and offline wheel tests passed. The assistant check and self-test each report 13 functions and 26 questions. All requested lint commands passed. Criterion 4 still requires the full tools/gate.sh merge test, which this run is forbidden to invoke. Criteria 1–3 have passing named tests in python/tests/test_number_forms.py and python/tests/test_fixtures.py.
