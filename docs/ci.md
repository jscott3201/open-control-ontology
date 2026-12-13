# CI and releases

Both workflows run [the gate](../.agents/gate.sh) with full Git history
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
   heading, before the generated sections. Stage the changelog and fragment
   deletions. Run the full gate and merge the preparation PR into `development`.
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
   After deployment, verify HTTP 200 and `Content-Type: text/turtle`:

   ```bash
   curl -sI -H 'Accept: text/turtle' https://jscott3201.github.io/open-control-ontology/brick.ttl
   ```

   **One time for `v0.1.0`:** the tag predates the workflow. Once the owner
   has selected GitHub Actions as the Pages source and allowed `development`
   and release tags in the `github-pages` environment, run **Publish extension
   Turtle** from `development` in Actions with `tag` set to `v0.1.0`.
   Only the workflow comes from `development`; checkout uses the release
   tag. Verify the same URL and headers before registering the redirect.
