# Contributing to Open Control Ontology

Branch from `development` as `<area>/<what-it-does>` and open a PR back to
`development` with `Closes #N` for each issue it resolves.

For each change users can see, add a `changelog.d/<issue>-<slug>.md`
[fragment](changelog.d/README.md) citing `(#N)` instead of editing
`CHANGELOG.md`. Mark breaking changes and include a separate migration
fragment. Run `python3 scripts/changelog.py check`.

Stage new files, run `bash .agents/gate.sh full` and paste its tail in the
PR. See [CI and releases](docs/ci.md) for prerequisites and release steps.
