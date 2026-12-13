# CI and releases

Both CI gate workflows run [the gate](../.agents/gate.sh) with full Git history
so `commit:` pins are checked. Install Git, Bash, rustup and the Python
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
   heading, before the generated sections. On the preparation branch, before
   running the gate, set `owl:versionInfo` in `extensions/brick_extension_oco.ttl`
   to `X.Y.Z` without the `v`. Pages rejects a tag whose version differs.
   Update the expected version in `tools/check/src/bin/pins/extension.rs`
   and any fixtures that pin it, including the header and mutation cases in
   `tools/check/src/bin/pins/extension/tests.rs`. Keep the wrong-release
   test's replacement distinct from the new version.

   Regenerate `dist/brick-extension.nt` and `dist/brick-extension.nt.sha256`:

   ```bash
   cargo run --manifest-path tools/Cargo.toml --locked --bin pins -- --write-extension
   ```

   Stage the version changes, both generated files, the changelog and the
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
5. Pushing the annotated release tag triggers [Pages](../.github/workflows/pages.yml).
   The workflow checks the tag's commit against `origin/main`, the N-Triples
   checksum and the Turtle version before publishing the authored Turtle.
   After deployment, verify HTTP 200 and `content-type: text/turtle; charset=utf-8`:

   ```bash
   curl -sI -H 'Accept: text/turtle' https://jscott3201.github.io/open-control-ontology/brick.ttl
   ```

   **Pages setup:** the owner selects GitHub Actions as the Pages source
   and sets two deployment rules on the `github-pages` environment:

   - A **branch** rule for `development`: manual dispatch from that branch
     deploys under `refs/heads/development`, even when the input is a tag.
   - A **tag** rule for `v*`: a tag push deploys under `refs/tags/v…`.

   **One time for `v0.1.0`:** the tag predates the workflow. Run **Publish
   extension Turtle** from `development` in Actions with `tag` set to
   `v0.1.0`. Verify the same URL and headers before registering the redirect.
   Keep the `development` rule for manual redeployments. Only the workflow
   comes from that branch; every redeployment checks out the requested tag
   and repeats the same tag and `origin/main` ancestry checks.
