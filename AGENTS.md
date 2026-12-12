# open-control-ontology

This repository holds ontology data and its checks: a Brick extension,
RealEstateCore pieces and ASHRAE 223P alignments. Engine code belongs in
`open-control-engine`; control sequences, routines and faults belong in
`open-control-library`.

## Start here

Read the [scope](README.md), the assigned issue and its milestone tracking
issue, including comments. Check dependencies before starting. Use Rust and
Oxigraph's RDF crates for ontology tooling.

## Issue → branch → PR → merge

1. Branch from `development` as `<area>/<what-it-does>`.
2. Update [CHANGELOG.md](CHANGELOG.md) under Unreleased in the same PR,
   citing `(GitHub #N)` for each change. Stage new files before checking them.
3. With Git, Bash and rustup installed, run `bash .agents/gate.sh full`.
   Paste the actual tail in the PR. The PR and full modes currently run the
   same checks; the release workflow repeats them on a fresh checkout.
4. Open a PR into `development`. Related issues may share a PR; write
   `Closes #N` once per issue. Squash-merge only when the branch is up to date
   and `CI OK` has reported success on the current head.
5. Release by PR from `development` to `main` using a merge commit.
   Require both workflows' `CI OK` results on the up-to-date head.

## Standing rules

- Until 1.0.0, keep formats at revision 1 and change them in place.
- Keep absolute home paths, UUID-shaped strings and secrets out of tracked files.
- Record the licence before copying upstream content. Never commit licensed
  ASHRAE text.
- Change gate commands in `pr-gate.yml` first, then `.agents/gate.sh`, then
  any pinned command list. Pin actions by full commit SHA.
- Consumers pin producers. Advance a pin when the consumer needs a feature.
