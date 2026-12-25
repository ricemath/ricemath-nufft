# Bibliography register

Every public function shows where its method comes from and how it works inside. The register has these files:

- `works.toml`: one table for each work, such as `[dutt1993]`. Keys: `kind` (paper, book, standard, report, dataset, web, code), `authors`, `title`, `year`, and when they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` says where the data were checked and the date, or `"no"`. This proves the publication data, not that the work was read.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`. `["Type::*"]` covers the plain accessors of a type. Keys: `kind`, `method` (`docs/methods/<module>.md#<heading>`), `refs` (a list of `{work, locator, read, via, role}`) and `note`. `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`. `role` is formula, algorithm, constants, range or see-also. `kind` is published, textbook, derived, definition, algorithm, constants or same-as (`of` names the plain function; no refs).
- `docs/methods/<module>.md`: one section for each function that is not same-as: what it calculates, the equation, the steps of the code, the range and errors, and the derivation or the source.
- `docs/missing-citations.txt`: `name<TAB>reason` for each function that is not complete. `first-gaps.txt`: the names at the start. It only gets shorter.

A function is complete when it is definition or derived (with its section), or has one ref with a locator and `read` direct or via, or is same-as a complete function.
A work that nobody read has `read = "none"` and `locator = "missing"`.

`python3 -I tools/bibliography.py --write` makes `works.bib`, `docs/pages/bibliography.md`, the `# References` part of each rustdoc, the `Sources` line of each function in `docs/pages/functions.md` and one line in `README.md`. `--check` fails with the name and what to write. The gate runs it. The tests are in `tests/bibliography/`.
