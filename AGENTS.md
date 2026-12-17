# open-control-ontology

This repository holds ontology data and its checks: a Brick extension,
RealEstateCore pieces and ASHRAE 223P alignments. Engine code belongs in
`open-control-engine`; control sequences, routines and faults belong in
`open-control-library`.

## Start here

Read the [scope](README.md) and the assigned issue with its comments.
Issues are tracked in Linear, team `OCL` (shared with `open-control-library`):
open a new issue on GitHub, and it arrives there. Issues open on 2026-12-17
were renumbered (`#4` is `OCL-248`, `#10` is `OCL-249`); `#N` always means
GitHub. Work only from an issue in status Ready; a `Needs decision` issue
waits for a comment that begins "Decision (owner, date)". Only the lead
session writes to Linear. Check dependencies before starting. Use Rust and
Oxigraph's RDF crates for ontology tooling.

## Issue → branch → PR → merge

1. Branch from `development` as `<area>/<what-it-does>`.
2. Add a [fragment](changelog.d/README.md) per user-visible change in
   `changelog.d/<issue>-<slug>.md`, citing `(#N)`. Label breaking changes
   and add a migration fragment. Never list entries directly in `[Unreleased]`.
   Stage new files before checking them with `python3 scripts/changelog.py check`.
3. With Git, Bash, rustup and the Python in `tools/.python-version` installed
   (on PATH or discoverable by `uv`), run `bash .agents/gate.sh full`.
   Paste the actual tail in the PR. Full mode cleans `tools/target` first.
4. Open a PR into `development`. Related issues may share a PR; write
   `Closes #N` once per issue. Squash-merge only when the branch is up to date
   and `pr-gate.yml` has reported `CI OK` on the current head.

## Release

Follow the [release steps](docs/ci.md#release): assemble the fragments on
a branch from `development`, write `### Release highlights` by hand and
generate the GitHub title and notes from the assembled section.

Before opening a release PR, fetch `origin` and check
`git merge-base --is-ancestor origin/main origin/development`. If it fails,
branch from `development`, run `git merge origin/main` and open a sync PR
into `development`. After `CI OK`, use a **merge commit, never squash**:
a squash loses the ancestry needed by strict branch protection. This sync
is the only exception to squash-merging into `development`.

Release by PR from `development` to `main` using a merge commit once
`release-gate.yml` alone reports `CI OK` on the up-to-date head.

## Standing rules

- Until 1.0.0, keep formats at revision 1 and change them in place.
- Keep absolute home paths, UUID-shaped strings and secrets out of tracked files.
- Record the licence before copying upstream content. Never commit licensed
  ASHRAE text.
- `.agents/gate.sh` is the single source of gate commands. The CI gate
  workflows only call it. The Pages workflow separately verifies and
  publishes release tags. Pin actions by full commit SHA.
- The workflow set is closed: add a contract in `tools/check/src/workflow.rs` before adding a workflow.
- Consumers pin producers. Advance a pin when the consumer needs a feature.
