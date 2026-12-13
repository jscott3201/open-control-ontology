# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

Entries for the next release are fragments in [`changelog.d/`](changelog.d/).
See the [fragment format](changelog.d/README.md) and run
`python3 scripts/changelog.py preview` to read the pending changes.

## [0.1.0] - 2026-12-13

### Release highlights

This first release publishes the Open Control Brick extension: 51 classes
and 16 derivation functions under `oco:`
(`https://w3id.org/open-control/brick#`), extending Brick 1.5.0 with what
open-control-library's rules read and Brick doesn't name. It ships as one
sorted N-Triples file, `dist/brick-extension.nt`, beside its SHA-256.
Consumers pin the tagged commit, that file and its digest, never a branch.
The vocabulary is pre-1.0 and may change before 1.0. The namespace IRI
doesn't resolve yet; publishing it and the w3id.org redirect follow in #10.

- **Points and equipment.** 18 measured point classes, ten of them
  flow-position sensors that say where a reading is taken, a demand
  override status, and equipment Brick doesn't separate, such as an energy
  recovery ventilation unit apart from its recovery device (#9, #11).
- **Derived signals.** `oco:DerivedSignal` and `oco:DerivedAggregate` say
  what a value is calculated from (`oco:inputClass`) and how
  (`oco:derivationFunction`): population aggregates, refrigerant
  saturation temperatures and fitted-model baselines among them (#11).
- **Checked against Brick, offline.** Every class has a parent, a label
  and a definition, every point and equipment class carries Brick tags, and
  all of it validates against the pinned Brick 1.5.0 (with REC 4.0) and
  QUDT 3.3.0. Shifty 0.7.0 and pySHACL 0.40.2 agree on every
  constraint component the shapes use, down to the results per focus
  node; the one known pySHACL divergence is documented (#2, #7, #8, #15).

### Added

- Pin Brick 1.5.0 (including REC 4.0) and QUDT 3.3.0 for offline use.
  Verify the three Turtle files by size and SHA-256, and document their
  licences and the s223 reference (#2). ([dbdedd0](https://github.com/jscott3201/open-control-ontology/commit/dbdedd0076b909a50a424fe4f5521b00c5cc91d8))

- The [Brick extension design](docs/design/brick-extension.md) defines the
  `oco:` namespace (`https://w3id.org/open-control/brick#`) and explains
  how to validate the extension and pin it in downstream projects (#3). ([d7a15be](https://github.com/jscott3201/open-control-ontology/commit/d7a15be2799879c090991216fc9dadb26e322036))

- **Checks:** Validate `https://w3id.org/open-control/brick#` declarations
  against pinned Brick. Load the sorted N-Triples graph from
  `dist/brick-extension.nt` and verify it with `dist/brick-extension.nt.sha256` (#7). ([f5141f6](https://github.com/jscott3201/open-control-ontology/commit/f5141f6f8f740aa3c87e8ab970a3d2172a3fb8b5))

- **Checks:** Compare SHACL validation results from Shifty 0.7.0 and
  pySHACL 0.40.2 on offline class declarations and instance graphs,
  including shapes with SPARQL targets (#8). ([1e4263a](https://github.com/jscott3201/open-control-ontology/commit/1e4263ae4ee80d17626857b93622170f84aa5ac5))

- **Vocabulary:** Add `oco:Demand_Override_Status` under `brick:Overridden_Status` for
  demand-driven overrides and interlocks (#9). ([ce14a52](https://github.com/jscott3201/open-control-ontology/commit/ce14a52ec6b2bcaff729bdc3a1cd4e75c4241814))

- **Vocabulary:** Add `oco:SoftwareSignal`, `oco:DerivedSignal`,
  `oco:DerivedAggregate` and `oco:DerivationFunction`. Use `oco:inputClass`
  and `oco:derivationFunction` to describe inputs and calculations,
  including eight generic functions (#11). ([9ef9e9e](https://github.com/jscott3201/open-control-ontology/commit/9ef9e9eb557613b82e9831967660425c720513c8))

- **Vocabulary:** Add 18 measured point classes, including 10 flow-position
  sensors that distinguish where a reading is taken, such as entering
  versus leaving water on the primary and secondary circuits (#11). ([5d629c1](https://github.com/jscott3201/open-control-ontology/commit/5d629c18085b722a6da07e1caabc2e91060e5133))

- **Vocabulary:** Model an `oco:Energy_Recovery_Ventilation_Unit` separately
  from its `oco:Energy_Recovery_Device`. Distinguish an
  `oco:Auxiliary_Heater` from an `oco:Rooftop_Unit_Heater` (#11). ([d4ea21e](https://github.com/jscott3201/open-control-ontology/commit/d4ea21ef8e15ae3e25f785f8e29d3f1f1fc74b9c))

- **Vocabulary:** Add 11 population aggregates and two refrigerant
  saturation temperature classes. Calculate evaporating temperature from
  pressure or a proxy. Distinguish missing firing data from a count of
  zero active boiler stages (#11). ([a24bade](https://github.com/jscott3201/open-control-ontology/commit/a24bade682d1e63028b4a944a36c78d4342a2863))

- **Vocabulary:** Add 11 fitted and modelled signals, including expected
  fan airflow, pump power and heat exchanger effectiveness, along with
  seven derivation functions (#11). ([0dfebb4](https://github.com/jscott3201/open-control-ontology/commit/0dfebb4e40c3b48b93f895702caf7838fa75f42b))

- **Checks:** Compare Shifty and pySHACL across all 19 SHACL constraint
  components used by the extension, including invalid readings. Check how
  many results Shifty reports for each focus node (#15). ([eb603db](https://github.com/jscott3201/open-control-ontology/commit/eb603db632e5a565c4c8e20e6ffaf7d93428b979))

### Changed

- Read pending changes with `python3 scripts/changelog.py preview`.
  GitHub release notes now come from the assembled changelog, with links
  to the commits that introduced each change (#23). ([763af5d](https://github.com/jscott3201/open-control-ontology/commit/763af5dd440dfb8ad368a89b5b9ae839ce6de482))
