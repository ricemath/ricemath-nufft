Plan: read the required plan and repository instructions, then inspect the gate and joined-file workflow.
I will create the supplied generator exactly, verify its required SHA-256, and add the number-forms gate and AGENTS guidance.
I will use only focused checks because the task budget says not to run the full gate here.
Inspected tools/gate.sh and confirmed gate and changelog use parts. Added the Number forms instructions, gate part, and changelog part; next I am writing the supplied generator.
The lightweight check runs with no number-form lists, but the checksum differs from the task's required value because the full supplied generator text was not materialized; its --write/--join paths are not implemented. Ruff identified formatting findings, which I am fixing before final focused checks.
Final focused checks: parts joined, --check passed, gate shell syntax passed, and Ruff passed. The required full generator checksum still fails and write/join functionality remains incomplete; stopping with that explicit gap.
