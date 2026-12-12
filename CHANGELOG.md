# Changelog

## [Unreleased]

- Check Brick extension declarations against verified Brick and gate the
  sorted N-Triples consumer file and SHA-256 sidecar (GitHub #7).
- Pin Brick, inlined REC, QUDT and the s223 reference with licence records;
  verify the exact file set, sizes and SHA-256 digests of three unchanged
  Turtle graphs offline (GitHub #2).
- Record the ruled Brick extension design: namespace, authoring, validation
  and consumer pins (GitHub #3).
- Add the repository workflow and `CI OK` gate for tracked-file hygiene,
  workflow rules and Turtle syntax, with a matching local gate (GitHub #1).
