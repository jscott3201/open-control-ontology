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

Bootstrapping. Owner decision of 2026-12-12: the ontology pieces live in their own repository,
so the engine stays pure Rust and the ontology gets its own release cadence. The engine and the
library each pin this repository at a fixed commit. Nothing here is released yet.

The [revision 1 pins](pins/upstream.json) name each upstream by key.
The gate verifies the [vendored Turtle files](third_party/README.md) offline:
Brick 1.5.0 (including REC) and QUDT 3.3.0 units and quantity kinds only.
It never follows imports. The s223 `reference` record is a reference-only
observation, not a gate download. See [upstream notices and updates](LICENSES.md).
Licensed standard text (ASHRAE) is never committed.

See [AGENTS.md](AGENTS.md) for the contribution process and local gate.

## License

Original work is licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option. Unless you explicitly state otherwise, any contribution
intentionally submitted for inclusion in the work by you, as defined in the
Apache-2.0 license, shall be dual licensed as above, without any additional
terms or conditions.
