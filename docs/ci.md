# CI and releases

Both CI gate workflows run [the gate](../.agents/gate.sh) with full Git history
and tags, so `commit:` pins and module versions are checked. Install Git, Bash, rustup and the Python
version in `tools/.python-version`. The gate uses that version for both
changelog checks and pySHACL. If `python3` on PATH doesn't match, the gate
uses `uv python find "$(cat tools/.python-version)"`. In the examples
below, substitute the returned path for `python3` in that case. Stage new files and
run `bash .agents/gate.sh full` before opening a PR. For just the changelog:

```bash
python3 scripts/changelog.py check
python3 -m unittest discover -s scripts -p 'test_changelog.py'
python3 -m unittest discover -s scripts/release
```

## Module versions

A module's `owl:versionInfo` follows its own triples, not the release tag.
The gate compares each module with the last release: the highest `vX.Y.Z`
tag merged into `origin/main`, prereleases left out. It reads that tag from
the local clone, so fetch each time before you run the gate:

```bash
git fetch --tags origin +main:refs/remotes/origin/main
```

In a single-branch clone a plain `git fetch` does not update `origin/main`,
and the gate would compare with an old release. A shallow clone needs
`--unshallow` as well, once. Without a release tag the gate fails and prints
the command for your clone.

It fails too when the manifest at that tag names another release, because a
wrong tag would stay the base and hide later changes. Follow the steps it
prints in order: your local tag may be the old one, and deleting first would
remove a corrected tag from `origin`.

| Module | `owl:versionInfo` must be |
| --- | --- |
| Any triple differs, header text included | Higher than at the last release |
| No triple differs | The version of the last release |
| Not in the last release | `0.1.0` |
| In the last release, now missing | Refused: a released module stays |

Set the version in the pull request that changes the module, then run
`pins --write-extension` as in [the README](../README.md#contribute-a-class).
Later changes before the same release need no further increase. A release
changes the base only when its tag is pushed, so the gate runs again after
[that step](#release). The [module design](design/modules.md#3-files-versions-and-digests)
has the full rule.

The gate also refuses equal triples whose generated file differs from the
released one: the serialization changed, and consumers pin that digest. Undo
the serializer change, or ship it together with a triple change, and so a
higher version, in each affected module.

`dist/modules.json` is the release manifest. Its `release` is the newest
version heading in `CHANGELOG.md`, so on `development` it names the last
release until the next one is assembled.

## Release

1. From an up-to-date `development` with full history, create a release
   preparation branch. Review the preview and its first-parent links.
   Replace `X.Y.Z` with the release version:

   ```bash
   version=X.Y.Z
   python3 scripts/changelog.py preview
   python3 scripts/changelog.py assemble --version "$version"
   ```

   `assemble` uses today's date unless given `--date YYYY-MM-DD`. It adds
   `## [X.Y.Z] - YYYY-MM-DD` below `[Unreleased]` and deletes the assembled
   fragments. For a rehearsal, add `--output` with a temporary file path
   instead. Leave released history intact.
2. Write `### Release highlights` by hand immediately below the new version
   heading, before the generated sections. Leave every `owl:versionInfo` as it
   is: module versions were set when the modules changed.

   Regenerate `dist/modules.json`, so that its `release` is `X.Y.Z`:

   ```bash
   cargo run --manifest-path tools/Cargo.toml --locked --bin pins -- --write-extension
   ```

   Only `release` should change. Stage the manifest, the changelog and the
   fragment deletions. Run the full gate and merge the preparation PR into
   `development`.
3. Fetch `origin`. Check `git merge-base --is-ancestor origin/main origin/development`.
   If it fails, follow the [sync procedure](../AGENTS.md#release) first.
   Open the release PR from `development` to `main`. Use a merge commit
   after `release-gate.yml` reports `CI OK` on the up-to-date head.
4. On the release commit, check no fragments remain before tagging. Generate
   the GitHub title (`Open Control Ontology vX.Y.Z`) and notes from that
   section, using the title and body verbatim for the release:

   ```bash
   python3 scripts/changelog.py check --no-fragments
   python3 scripts/release/changelog_notes.py --version "$version" --title
   python3 scripts/release/changelog_notes.py --version "$version" --max-chars 120000 \
     --full-url "https://github.com/jscott3201/open-control-ontology/blob/v$version/CHANGELOG.md"
   ```
5. Tag the release commit promptly after the merge. Until the tag is on
   `origin`, the gate compares module versions with the release before. Tag
   only when both hold:

   - `release-gate.yml` reports `CI OK` for the push to `main`.
   - `git ls-remote --tags origin` lists the previous release. If it does
     not, the gate compared this release with an older one: push that tag,
     then run the gate on `main` again with
     `gh workflow run release-gate.yml --ref main`.

   The tag must be annotated, because Pages refuses any other:

   ```bash
   git fetch --tags origin +main:refs/remotes/origin/main
   git tag -a "v$version" -m "Open Control Ontology v$version" origin/main
   git push origin "refs/tags/v$version"
   ```

   Then run the gate again on `development` and on every open pull request,
   so that each is compared with the new release. For a pull request, find
   the last run of its branch and rerun it, which fetches the tags afresh:

   ```bash
   gh workflow run release-gate.yml --ref development
   gh run list --workflow pr-gate.yml --branch BRANCH --limit 1 --json databaseId --jq '.[0].databaseId'
   gh run rerun RUN_ID
   ```

   GitHub reruns a run for 30 days. A new push to the branch works in any case.
6. Pushing the annotated release tag triggers [Pages](../.github/workflows/pages.yml).
   The workflow checks the tag's commit against `origin/main`, the tag
   against `release` in `dist/modules.json` and the N-Triples checksum before
   publishing the authored Turtle.
   After deployment, verify HTTP 200 and `content-type: text/turtle; charset=utf-8`:

   ```bash
   curl -sI -H 'Accept: text/turtle' https://jscott3201.github.io/open-control-ontology/brick.ttl
   ```

   **Pages setup:** the owner selects GitHub Actions as the Pages source
   and sets two deployment rules on the `github-pages` environment:

   - A **branch** rule for `development`: manual dispatch from that branch
     deploys under `refs/heads/development`, even when the input is a tag.
   - A **tag** rule for `v*`: a tag push deploys under `refs/tags/v…`.

   **Publishing a tag again:** run **Publish extension Turtle** from
   `development` in Actions with `tag` set to that release. Keep the
   `development` rule for this. Only the workflow comes from that branch;
   every redeployment checks out the requested tag and repeats the same checks.

   **`v0.1.0` can no longer be published again.** It has no
   `dist/modules.json`, so the workflow stops with `Release has no manifest`
   before it deploys anything. The Turtle published from that tag on
   2026-12-13 stays online until a later release replaces it.
