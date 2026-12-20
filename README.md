# Open Control Ontology

Mapping building points to an [Open Control Library](https://github.com/jscott3201/open-control-library)
rule? Start with its point dictionary. Use this Brick extension when a class
is marked `oco` — for example, when the rule needs the **highest damper
position across all served zones** rather than one sensor reading.
If you're just replaying a bundle, the values are already in its test file.

## From zone sensors to one fault input

1. Open [AHU-0031 in library v0.3.0](https://github.com/jscott3201/open-control-library/blob/v0.3.0/faults/ahu/AHU-0031/card.md).
   The rule looks for high supply pressure with little demand. Review the
   [AHU dictionary entry](https://github.com/jscott3201/open-control-library/blob/v0.3.0/points/ahu.points.json#L390-L417)
   for `Max_Zone_Damper_Position`. It expects a real number in percent.
2. Look up `oco:Max_Zone_Damper_Position` in the
   [extension source](extensions/brick_extension_oco.ttl). It is a
   `DerivedAggregate` with input class `brick:Damper_Position_Sensor`
   and function `oco:MaximumValue`. Use **measured feedback**, not damper commands.
3. The host identifies all zones served by this air handler. Suppose their
   valid readings are 12%, 35% and 28%. Send **35.0** as
   `Max_Zone_Damper_Position`. Missing or stale feedback means `NO_EVAL`;
   dropping a zone could hide the most open damper.
4. Compare the [shipped `high_pressure_low_demand` scenario](https://github.com/jscott3201/open-control-library/blob/v0.3.0/faults/ahu/AHU-0031/vectors.json#L32-L38).
   It starts at the aggregate, 35%, with the fan running and 390 Pa against
   a 400 Pa setpoint. The test expects no alarm at 1,740 seconds and an
   alarm at 1,860 seconds. It tests the rule, not the example sensor list
   or the host's occupancy check.

The extension describes the calculation. The host performs it and supplies
the result to the [Open Control Engine](https://github.com/jscott3201/open-control-engine).
Running the graph requires no ontology download.

## Use the released extension

| Task | Use |
| --- | --- |
| Identify a class | Expand `oco:` to `https://w3id.org/open-control/brick#`. The namespace identifies terms even while [redirect registration is pending](https://github.com/jscott3201/open-control-ontology/issues/10). |
| Read the vocabulary | [Published Turtle](https://jscott3201.github.io/open-control-ontology/brick.ttl) is the human-readable source served by GitHub Pages. From the release after `v0.1.0`, Pages also serves `open-control.ttl`: every `oco:` module in one file, for readers and not for pins. |
| Reproduce a binding | Pin the [v0.1.0 commit](https://github.com/jscott3201/open-control-ontology/tree/v0.1.0), its `dist/brick-extension.nt` and the SHA-256 below. The sorted N-Triples and Turtle have different bytes. |

The [library's v0.3.0 pin record](https://github.com/jscott3201/open-control-library/blob/v0.3.0/routines/ontology/ontology-pins.json#L46-L56)
names the same artifact. Library users already have a copy at
`routines/ontology/brick-extension.nt`. To check independently, from a
clone of **this ontology repository** with tags fetched, run:

```sh
git rev-parse 'v0.1.0^{commit}'
git show v0.1.0:dist/brick-extension.nt | shasum -a 256
```

Compare the commit and digest in that order:

```text
3fcde558b71e05a68a8fc29bbb829bd22198f3da
7a210a0df063cc3592bd677dbee8e8ba16a061a5fd23c2e2b182d798b8933ee7  -
```

Check the file your application will actually read against that same digest.
Load it as N-Triples alongside Brick 1.5.0. Keep it a separate graph; it
imports Brick and does not replace `Brick.ttl`.

Releases after `v0.1.0` also carry a manifest, [`dist/modules.json`](dist/modules.json).
`release` names the release. `modules` gives the IRI, namespace, version,
consumer file and SHA-256 of each module; this extension is the module `core`.
`upstream_sha256` is the digest of `pins/upstream.json`, for a comparison with
your own pins. A module's `owl:versionInfo` changes only when its triples do,
so two releases can carry the same module version. Read the manifest from a
release tag: on `development` it names the last release, not the next one.

These releases also carry:

| File | Use |
| --- | --- |
| `dist/open-control.nt` and `.sha256` | The triples of all `oco:` modules in one file, for readers. Do not pin it: pin each module's own file. The manifest does not list it. |
| `dist/<module>.migration.json` | The terms that the module no longer declares, for a site that stores their IRIs. The manifest has its path and SHA-256 in `migration`. |

## Advance your pin

Your data holds `oco:` IRIs, and a later release can rename or remove some. A term
can also pass from one module to another. So go release by release, not module by
module:

1. Compare the manifests of your old tag and the new one. If every module of the
   old tag has the same `version` in both, stop: your terms did not change.
   `v0.1.0` has no manifest; its only module is `core` 0.1.0.
2. List the release tags after your old one, up to the new one. Leave out
   prereleases. Go through the tags oldest first.
3. At each tag, compare the manifest with the one of the tag before. Find every
   module whose `version` differs or that is new. Include modules that you do not
   load. Apply the record that each of them has at this tag, with the table below.
   The order within one tag does not matter, because every successor exists at that
   tag. Terms that are not listed stay as they are.
4. After the last tag, check that a module you load declares each `oco:` IRI in your
   data. If none does, find the module that does, and load it. The target of
   `renamed` or `replaced` can be in another module, and the record does not name
   that module.

| List | What to do |
| --- | --- |
| `renamed` | Replace the IRI `from` with `to`. The meaning is the same. |
| `replaced` | Look at each use of `from`, and use `to` where it fits. The meaning differs. |
| `moved` | Change no data. The module in `to` now declares the term. See step 4. |
| `retired` | Find each use of `iri` and decide. There is no successor. |

**Brick's own changes are not in these records.** If `upstream_sha256` differs
between the two tags, compare the Brick `version` in `pins/upstream.json` at each.
Then look up your Brick and REC classes in the new `Brick.ttl`. In the pinned
Brick 1.5.0:

- `owl:deprecated true` marks a retired term. There are 250: 227 of Brick's and 23
  of REC's.
- `brick:isReplacedBy` names one replacement for 243 of them. No replacement is
  itself retired. Four others have only a message, in
  `brick:deprecationMitigationMessage`, and `brick:Photovoltaic_Array` has neither.
- `brick:deprecation` is used for the last two, `brick:powerComplexity` and
  `brick:powerFlow`. It holds a message and a SHACL rule that rewrites the relation.
- `brick:aliasOf` is not a deprecation. It links 106 classes to the primary class
  of the same meaning. Check that class too: five of them are retired.

## Scope and upstream data

The first release covers the Brick extension. Separate RealEstateCore work
and ASHRAE 223P alignments are planned.

From the release after `v0.1.0`, the module `operations` describes what a host
runs, for other tools to read: fault cases and the command claims that hold
points, in [its Turtle source](extensions/operations.ttl) and
`dist/operations.nt`. It extends `core` without changing it. A host pins it by
path and digest from the manifest of a tag whose `core` digest is the one its
library pin carries ([pin rule](docs/design/modules.md#4-the-pin-rule)).

The [revision 1 pins](pins/upstream.json) name each upstream by key.
The gate verifies the [vendored Turtle files](third_party/README.md) offline:
Brick 1.5.0 (including REC) and QUDT 3.3.0 units and quantity kinds only.
It never follows imports. The s223 `reference` record is a reference-only
observation, not a gate download. See [upstream notices and updates](LICENSES.md).
Licensed standard text (ASHRAE) is never committed.

See [AGENTS.md](AGENTS.md) for the contribution process and local gate.

## Contribute a class

Edit [the Turtle source](extensions/brick_extension_oco.ttl). If its triples
now differ from the last release, its `owl:versionInfo` must be higher than
the one released; if they don't, it must be the same
([module versions](docs/ci.md#module-versions)). From the repository root,
fetch the release tags, then regenerate the files in `dist/`. If you removed or
renamed a term, add an entry to its module's
[migration record](docs/ci.md#migration-records) first:

```sh
git fetch --tags origin +main:refs/remotes/origin/main
cargo run --manifest-path tools/Cargo.toml --locked --bin pins -- --write-extension
(cd dist && shasum -a 256 -c brick-extension.nt.sha256)
```

`pins --check-extension` runs in the gate. Both modes verify the pins first,
refuse a module version or a migration record that breaks its rule, and use the
same parsed Brick triples. The checker reads at most 1 MiB of
source, accepts up to 32,768 distinct triples and bounds expanded N-Triples
at 8 MiB including repeats. It sorts distinct UTF-8 lines by byte, including
one LF per line. The gate compares every file against fresh bytes in memory.
The checksum sidecar lets consumers verify `brick-extension.nt` with standard
tools without changing the upstream pin manifest.

This extension is the module `core`, which follows the
[revision 1 rules](docs/design/brick-extension.md). A term that no library
rule reads belongs in [another module](docs/design/modules.md#1-which-module-holds-a-term),
whose [rules differ](docs/ci.md#add-a-module). Shifty and pySHACL validate
declarations against the [checking shapes](checks/classes.ttl) outside the
digest and instance fixtures against Brick and the extension, without inference.

- Measured points require `_Sensor`, `_Status`, `_Setpoint`, `_Command`,
  `_Parameter`, `_Alarm` or `_Limit`, with the corresponding `brick:Sensor`,
  `brick:Status`, `brick:Setpoint`, `brick:Command`, `brick:Parameter`,
  `brick:Alarm` or `brick:Limit` ancestor. `brick:Point` alone is insufficient.
  `oco:SoftwareSignal` descendants, including derived classes, must have
  neither a reserved suffix nor a measured kind ancestor (ruling 6).
- Labels and definitions require at least one literal tagged exactly `@en`;
  `@en-US` alone does not qualify. All values must be nonblank literals.
- Class names cannot reuse any Brick subject name, including quantities,
  substances and properties. A retired Brick term has `owl:deprecated true` (including boolean `1`)
  or a `brick:deprecation` link. See the [pinned Brick 1.5.0 rule](third_party/Brick.ttl#L5699-L5705)
  that derives the former from the latter. `brick:aliasOf` identifies aliases.
- Concrete derived classes use repeated `oco:inputClass` links to classes
  and one `oco:derivationFunction` link to a named `oco:DerivationFunction`
  individual. Rust checks these class-level links directly. Like
  `brick:hasAssociatedTag`, neither declares an RDFS domain or range:
  those would infer instance types on class IRIs.
- Other revision 1 object properties reference classes (range `brick:Class`) or
  local `oco:` individuals of a declared local class. Brick individuals are
  out of scope. The domain applies to every subject. Named shapes support
  only simple IRI `sh:path` values.
- Brick-to-Brick additions require an entry and domain rationale in
  [the reviewed edge list](tools/check/src/bin/pins/extension/hierarchy.rs).
  It is empty. The hierarchy checks do not establish full OWL consistency.

## License

Original work is licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option. Unless you explicitly state otherwise, any contribution
intentionally submitted for inclusion in the work by you, as defined in the
Apache-2.0 license, shall be dual licensed as above, without any additional
terms or conditions.
