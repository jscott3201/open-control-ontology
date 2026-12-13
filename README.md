# open-control-ontology

The ontology pieces that the [Open Control Engine](https://github.com/jscott3201/open-control-engine)
and the [open-control-library](https://github.com/jscott3201/open-control-library) share:

- **A Brick extension.** It covers the point and equipment classes that Brick does not define,
  the derived-value classes and their derivation functions, and axioms for known gaps in Brick's
  class hierarchy. It is written in Brick's documented extension form: a standalone graph in its
  own namespace that imports Brick and is never merged into `Brick.ttl`.
- **The RealEstateCore pieces Brick uses** (planned).
- **ASHRAE 223P alignments** (planned).

## Status

`0.1.0` is the first release. Consumers [pin the tagged commit](docs/design/brick-extension.md#4-what-crosses-repository-boundaries),
`dist/brick-extension.nt` and its SHA-256. The `w3id.org` namespace won't
resolve until [#10](https://github.com/jscott3201/open-control-ontology/issues/10).

Owner decision of 2026-12-12: the ontology pieces live in their own repository,
so the engine stays pure Rust and the ontology gets its own release cadence. The engine and the
library each pin this repository at a fixed commit.

The [revision 1 pins](pins/upstream.json) name each upstream by key.
The gate verifies the [vendored Turtle files](third_party/README.md) offline:
Brick 1.5.0 (including REC) and QUDT 3.3.0 units and quantity kinds only.
It never follows imports. The s223 `reference` record is a reference-only
observation, not a gate download. See [upstream notices and updates](LICENSES.md).
Licensed standard text (ASHRAE) is never committed.

See [AGENTS.md](AGENTS.md) for the contribution process and local gate.

## Brick extension

Edit [the Turtle source](extensions/brick_extension_oco.ttl). From the
repository root, regenerate both consumer files:

```sh
cargo run --manifest-path tools/Cargo.toml --locked --bin pins -- --write-extension
(cd dist && shasum -a 256 -c brick-extension.nt.sha256)
```

`pins --check-extension` runs in the gate. Both modes verify the pins first
and use the same parsed Brick triples. The checker reads at most 1 MiB of
source, accepts up to 32,768 distinct triples and bounds expanded N-Triples
at 8 MiB including repeats. It sorts distinct UTF-8 lines by byte, including
one LF per line. The gate compares both files against fresh bytes in memory.
The checksum sidecar lets consumers verify `brick-extension.nt` with standard
tools without changing the upstream pin manifest.

The [revision 1 rules](docs/design/brick-extension.md) apply to the extension
only. Shifty and pySHACL validate declarations against the
[checking shapes](checks/classes.ttl) outside the digest and instance
fixtures against Brick and the extension, without inference.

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
