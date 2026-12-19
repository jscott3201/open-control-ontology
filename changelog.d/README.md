# Changelog fragments

For each user-visible change, add `<issue>-<short-slug>.md` here instead
of editing `[Unreleased]`. Include changes to the vocabulary, distributed
graphs, validation results and the way readers find release information.
Skip internal refactors and test-only changes. Use lowercase letters,
digits and hyphens. If there is no issue, use `<short-slug>.md`.

```markdown
---
section: Added
---
- **Vocabulary:** Add `oco:Demand_Override_Status` under
  `brick:Overridden_Status` for demand-driven overrides and interlocks (#9).
```

Choose one section, in release order: `Migration notes`, `Security`,
`Added`, `Changed`, `Deprecated`, `Removed`, `Fixed`. Within a section,
entries sort by issue number then slug, with issue-less entries last.

Write one Markdown bullet starting with `- `, indent continuation lines
two spaces and end with one newline. If the filename starts with `N-`,
cite that issue as `(#N)` in the bullet text. Keep the
entry to 300 characters (500 for migration notes). A wrapped line break
and its indentation count as one space; links count by visible text.

Use inline links with absolute `https://` or `http://` targets. Relative
paths and reference links break in GitHub Releases. The checker ignores
links and citations inside inline code spans.

## Markers

Readers need to know whether to edit graphs, adopt new terms or recheck
data. Start the bullet with the relevant marker:

- **Breaking (vocabulary):** a rename, removal or parent change that can
  invalidate an existing reference or inference.
- **Vocabulary:** new classes, relationships or derivation functions.
- **Checks:** consumer-visible validation or qualification changes.

Leave general entries unmarked. For every breaking change also add
`<issue>-<slug>-migration.md` under `Migration notes`, explaining who is
affected and what to replace or revalidate. The fragment is for people. A removed
or renamed term also needs an entry in its module's
[migration record](../docs/ci.md#migration-records), which programs read.

## Check and preview

Run `python3 scripts/changelog.py check` and `python3 scripts/changelog.py preview`.
Review citations, markers and migration steps alongside the preview.
The [release procedure](../docs/ci.md#release) assembles the fragments.

Normally omit `commit:`. Assembly links to the first-parent commit that
introduced the fragment on `development`. For backfills, add `commit:`
after `section:` with the original merge SHA (7–40 lowercase hex digits;
prefer all 40). Pins take precedence and are checked against mainline
history in a full clone. On a branch cut from `development`, run
`python3 scripts/changelog_pin_commits.py --dry-run` to find unambiguous
issue matches; omit `--dry-run` to write them. Pin ambiguous cases by hand.
