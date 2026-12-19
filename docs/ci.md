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

`dist/open-control.nt` is the union: the distinct triples of every module in the
`oco:` namespace. Pages publishes it for readers. The manifest does not list it,
because nobody pins it.

## Migration records

A site stores `oco:` IRIs in its data. `dist/<module>.migration.json` tells it what
to change when it advances its pin. The record covers one step of the module:
`from` is its version in the last release before the change, `to` is its version
now. A term can pass from one module to another, so a site applies the records
[release by release](../README.md#advance-your-pin), not module by module. The
[module design](design/modules.md#5-checks-and-migration-records) has the full
rule.

A term is a class, a relation or an individual. A shape is not one. When a pull
request removes, renames or moves a term:

1. Change the Turtle source, and raise the module's `owl:versionInfo`.
2. Open the record of the module that the term leaves. It already exists, and may
   still hold the entries of the last release. Leave those: step 4 removes them.
3. Add one entry for each term that the module no longer declares:

   | What happened | List | Entry |
   | --- | --- | --- |
   | The same meaning has a new IRI | `renamed` | `{"from": "<old IRI>", "to": "<new IRI>"}` |
   | Another term is to be used instead, but its meaning differs | `replaced` | `{"from": "<old IRI>", "to": "<other IRI>"}` |
   | The same IRI is now declared by another module | `moved` | `{"iri": "<IRI>", "to": "<module>"}` |
   | There is no successor | `retired` | `{"iri": "<IRI>"}` |

   Write full IRIs. Use `replaced`, not `renamed`, if a person has to look at each
   use: a program may apply `renamed` by itself. Both names in `renamed` must be
   the same kind of term. The new term must be one that a module declares now, or
   a class of the pinned `Brick.ttl` that is neither retired nor an alias.
4. Run `pins --write-extension` as in [the README](../README.md#contribute-a-class).
   It sets the record's own `from` and `to`, sorts the lists and leaves out the
   entries of the last release. Do not set those two versions by hand.

A term keeps its kind: if it has to become another kind, for example a datatype
property instead of an object property, give the new term a new IRI.

Added terms need no entry. The command and the gate compare with the last release,
so they find every removed term. They refuse a missing entry, a second one for the
same term, and one for a term that was not removed. Each message names the term and
the list. A refusal writes nothing, so your entries stay as you wrote them.

A module that does not differ from the last release keeps that release's record,
byte for byte. Between two releases, all changes of a module go into one record.

## Add a module

`core` keeps its revision 1 rules. Every other module is checked beside
`core` under rules of its own; the
[module design](design/modules.md#5-checks-and-migration-records) has the
reasons. The synthetic module is a complete example that is never shipped:
[its entry](../tools/check/src/bin/pins/extension/synthetic.rs),
[its source and fixtures](../tools/check/tests/modules/synthetic). The gate
takes it through these same steps in a test tree. One pull request adds:

1. **The source**, `extensions/<module>.ttl`. Copy the synthetic header and
   change its IRI, label and description. It keeps `owl:versionInfo "0.1.0"`,
   the import of `https://w3id.org/open-control/brick`, the creator and both
   licences, and takes no other property. Every term has one `rdfs:isDefinedBy`
   link to the header's IRI. Classes, relations and individuals also have an
   English `rdfs:label` and `skos:definition`.
2. **The entry** in
   [`modules.rs`](../tools/check/src/bin/pins/extension/modules.rs): a constant
   like `SYNTHETIC`, added to `MODULES` after `CORE`.
   - `name` is `<module>`, `iri` the header's IRI, `source` the file of step 1
     and `output` `dist/<module>.nt`. `namespace` is `iri!(oco, "")`. The name is
     lowercase words joined by hyphens, because Pages publishes `<module>.ttl`. It
     is not `brick`, `brick-extension` or `open-control`, which other files use.
   - `parents`, `domains` and `ranges` list the upstream classes that the module
     needs in each role, and no others. Its own classes and those of `core` need
     no entry.
   - `import`, `individuals`, `tags` and `shape` are as in `SYNTHETIC` for every
     module that imports `core`. `shape` is `"urn:oco:check:ModuleClass"`, the
     shape in [`checks/classes.ttl`](../checks/classes.ttl) for such a module.
   - `fixtures` has the directory, `tests/<module>`, and the names of the cases
     of step 3 without `.ttl`.
3. **The fixtures**, in that directory:
   - `instances/<case>.ttl` is a small site. Each class of the module needs an
     instance in a case that conforms. Add cases that break its shapes: a SHACL
     component that neither Brick nor `core` uses must fail in one.
   - `declarations/<case>.ttl` is optional. It holds more classes, to show what
     `shape` refuses.
   - `expected/<case>.json` is the [expected report](#expected-reports) of each
     case. `expected/declarations.json` is the one for the module's own classes,
     which must conform.
4. **The tracked files** in [the gate](../.agents/gate.sh), in the list that
   starts with `pins/upstream.json`: the source, the consumer file, its checksum,
   `dist/<module>.migration.json` and the fixtures.
5. **A changelog [fragment](../changelog.d/README.md)**.

Then generate the consumer file, its checksum, its first migration record, the
union and the manifest. Stage everything and run the gate:

```bash
git fetch --tags origin +main:refs/remotes/origin/main
cargo run --manifest-path tools/Cargo.toml --locked --bin pins -- --write-extension
git add .agents changelog.d dist extensions tests tools
bash .agents/gate.sh full
```

| Rule | `core` | Another module |
| --- | --- | --- |
| Parent or domain | Any live Brick class, or a class of `core` | An upstream class that its rules list for that role, or a class of its own or of `core` |
| Range of a relation | `brick:Class`, or a class of `core` | As for a parent or domain |
| Individuals | Of `oco:DerivationFunction` | Of one class that the module itself declares |
| Brick tags | On every class but a registry under `brick:Class` | Below `brick:Point` and `brick:Equipment`; optional elsewhere |
| Names that Brick uses | Refused for classes | Refused for every term |
| Target of a shape | Not restricted | A class or relation that the module itself declares; never `sh:targetNode` or `sh:target` |
| Class that a shape names, as in `sh:class` | Not checked | A class of the pinned `Brick.ttl`, of its own or of `core` |

A listed class, and one that a shape names, must exist in the pinned
`Brick.ttl`, which includes REC, and may be neither retired nor an alias.
`Brick.ttl` also uses some classes that it does not declare, such as
`qudt:QuantityKind` and `qudt:Unit`. A shape cannot name those yet; open an issue
if your module needs one. In every module the checks for labels, definitions, name suffixes, datatypes,
cycles, disjoint classes and blank nodes are the same.

Two modules may not declare the same name, and a module may not use a term of
any module but `core`. A need for that is a sign that the term belongs in
`core`, or that the two are one module.

### Expected reports

Write down what a fixture should cause before you run it. A case that conforms:

```json
{
  "conforms": true,
  "results": []
}
```

Otherwise `conforms` is `false` and `results` has one object for each failure,
sorted by its fields in this order. The synthetic module has
[an example](../tools/check/tests/modules/synthetic/expected/wrong-event.json).

| Field | Value |
| --- | --- |
| `focus` | The node that fails, `<IRI>` |
| `path` | The property, `<IRI>`, or `null` if the shape is no property shape |
| `component` | `http://www.w3.org/ns/shacl#` and the component, such as `MinCountConstraintComponent`, without brackets |
| `shape` | The shape, `<IRI>`. One without an IRI is the class it belongs to and its content; copy that from the message |
| `severity` | `http://www.w3.org/ns/shacl#Violation` |
| `value` | The value that fails, as in N-Triples, or `null` if the component reports none, such as a missing value |

The gate runs both validators on these files. To run only that part, put the
pinned pySHACL on PATH, with the Python in `tools/.python-version`:

```bash
scratch=$(mktemp -d)
python3 -m venv "$scratch/venv"
export PATH="$scratch/venv/bin:$PATH"
python -m pip install -q --require-hashes --only-binary=:all: -r tools/requirements.txt
cargo run --manifest-path tools/Cargo.toml --locked --bin pins -- --qualify "$scratch/first"
```

The last argument is a directory that does not exist yet, so take a new name for
each run. `core` goes first, for 4 to 5 minutes, and then each module on Brick,
QUDT, `core` and itself. The run stops at the first problem:

| Message | What to do |
| --- | --- |
| `<module>/<case>: expected …; both reported …` | The validators agree and the expected file does not. If the report is right, correct the file: `None` is `null`, and `Some("…")` is the string. If it is wrong, correct the fixture or the shape |
| `<module>/<case>: Shifty …; authoritative pySHACL …` | The validators disagree. No expected file can settle that: state the constraint in another way, or open an issue |
| `positive fixture coverage differs from declared classes` | Add an instance of each class it names to a case that conforms |
| `missing top-level component failures` | Add a case in which each component it names fails |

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

   Only `release` should change. The [migration records](#migration-records) do
   not: each was written when its module changed. Read the records whose module has
   a new version, and check that `### Migration notes` tells people the same.

   Stage the manifest, the changelog and the fragment deletions. Run the full gate
   and merge the preparation PR into `development`.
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
   The workflow checks the tag's commit against `origin/main` and the tag
   against `release` in `dist/modules.json`. It checks the N-Triples checksums and
   compares the union with the files of its modules. It builds nothing from the tag.
   Then it publishes:

   | File | Content |
   | --- | --- |
   | `open-control.ttl` | The union, `dist/open-control.nt`. N-Triples is also Turtle |
   | `brick.ttl` | The authored Turtle of `core` |
   | `<module>.ttl` | The authored Turtle of each other module in the manifest |

   After deployment, verify HTTP 200 and `content-type: text/turtle; charset=utf-8`
   for each file:

   ```bash
   curl -sI -H 'Accept: text/turtle' https://jscott3201.github.io/open-control-ontology/open-control.ttl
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
