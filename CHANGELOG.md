# Changelog

## [Unreleased]

- Complete SHACL parity coverage for all 19 components, qualify invalid
  readings and check Shifty focus multiplicity (GitHub #15).
- Complete the library class plan with 11 fitted and modelled signals and
  seven derivation functions, slice 5 of 5 (GitHub #11).
- Add 11 population aggregates and two refrigerant saturation classes,
  register the evaporating pressure-or-proxy calculation and distinguish
  missing firing evidence from zero active stages, slice 4 of 5 (GitHub #11).
- Rename `oco:Suction_Refrigerant_Temperature_Sensor` to
  `oco:Suction_Line_Refrigerant_Temperature_Sensor` before `v0.1.0`;
  nothing pins the extension yet (GitHub #11).
- Distinguish the energy recovery ventilation unit, its active device and
  both heater roles, and reject retired quantity kinds and substances in
  class declarations, slice 3 of 5 (GitHub #11).
- Add eight measured and ten flow-position classes, validate class quantities
  and substances against pinned terms, and require positive fixtures for
  every class, slice 2 of 5 (GitHub #11).
- Add software signal classes, derivation links and eight generic functions
  with Rust-checked class links, a registry tag exemption and positive
  instance coverage, slice 1 of 5 (GitHub #11).
- Add `oco:Demand_Override_Status` under `brick:Overridden_Status` for
  demand-driven overrides and interlocks (GitHub #9).
- Cross-check Shifty 0.7.0 against hash-locked pySHACL 0.40.2 on verified
  offline declaration and instance graphs in both gates, with SPARQL
  targets, rule-free shapes and fixture coverage reporting (GitHub #8).
- Check Brick extension declarations against verified Brick and gate the
  sorted N-Triples consumer file and SHA-256 sidecar (GitHub #7).
- Pin Brick, inlined REC, QUDT and the s223 reference with licence records;
  verify the exact file set, sizes and SHA-256 digests of three unchanged
  Turtle graphs offline (GitHub #2).
- Record the ruled Brick extension design: namespace, authoring, validation
  and consumer pins (GitHub #3).
- Add the repository workflow and `CI OK` gate for tracked-file hygiene,
  workflow rules and Turtle syntax, with a matching local gate (GitHub #1).
