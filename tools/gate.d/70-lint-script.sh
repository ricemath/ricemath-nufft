# One lint script for the languages other than Rust and Python.
step "lint script: every language folder (tools/lint.sh)"
sh tools/lint.sh --all
