# The Open Control Brick extension

**Status: ruled, 2026-12-12.** [#3](https://github.com/jscott3201/open-control-ontology/issues/3). [Owner rulings][ruling].

**Verified.** [#3 and its Rust-first comment](https://github.com/jscott3201/open-control-ontology/issues/3)
put one standalone extension here, superseding **only the home** in item 7 of
the [library rulings](https://github.com/jscott3201/open-control-library/issues/123#issuecomment-7646346302).
The [release plan](https://github.com/jscott3201/open-control-ontology/issues/4)
requires [upstream pins and licence records](https://github.com/jscott3201/open-control-ontology/issues/2)
before classes land. Neither consumer edits `Brick.ttl`.

## 1. Which names do consumers keep?

**Verified.** [w3id redirects to existing HTTPS content](https://github.com/perma-id/w3id.org/blob/master/docs/guides/create-an-id.md);
it does not host the graph.

Use `oco:` = `https://w3id.org/open-control/brick#`; omit `#`
for the ontology IRI. First publish the Turtle on this repository's GitHub
Pages at `https://jscott3201.github.io/open-control-ontology/brick.ttl`.
Serve the authored `extensions/brick_extension_oco.ttl` byte for byte from
an annotated release tag whose commit is on `main`.
Verify `Accept: text/turtle` returns Turtle, then submit `ids/open-control/`
with a 302 rule matching `^brick$` (fragments stay client-side), maintainer
`jscott3201` and contact `jscott3201@gmail.com`. If rejected, seek `open-control-ontology/`
instead and update all IRIs **before** any pin. Compare full IRIs; never
resolve the redirect at build time.

**Superseded, 2026-12-19:** the redirect's target. By the
[module design](modules.md#2-namespaces) it becomes a generated union of the
`oco:` modules, `dist/open-control.nt`, and the rule is submitted once, after a
release contains that file. `brick.ttl` stays the authored Turtle of `core`.

## 2. What do we write and ship?

**Verified.** [Brick explicitly supports both manual Turtle and Python](https://docs.brickschema.org/extra/extending.html#creating-extensions).
The [1.5.0 generator](https://github.com/BrickSchema/Brick/blob/v1.5.0/generate_brick.py#L1070-L1090)
imports Python modules: `demo_extension.new_sensors` becomes
`extensions/demo_extension/new_sensors.ttl`. Its [class builder](https://github.com/BrickSchema/Brick/blob/v1.5.0/generate_brick.py#L304-L316)
emits `owl:Class`, `sh:NodeShape` and subclass edges.
[The demo](https://github.com/BrickSchema/Brick/blob/v1.5.0/demo_extension/new_sensors.py)
imports SHACL and uses the current date. [The `define_extension` metadata bug](https://github.com/BrickSchema/Brick/blob/v1.5.0/bricksrc/ontology.py):
imports come from `defn`, but creator, publisher and simple attributes
are read from the global `ontology` instead.

Author `extensions/brick_extension_oco.ttl` directly. Give its
`owl:Ontology` exactly one `owl:imports`, `<https://brickschema.org/schema/1.5/Brick>`
([released graph](https://github.com/BrickSchema/Brick/releases/download/v1.5.0/Brick.ttl)),
distinct from the class namespace `https://brickschema.org/schema/Brick#`.
Avoid the generator's metadata risk and a hybrid's second authoring path.
Derive one checked-in consumer file, `dist/brick-extension.nt`.

**Verified.** The [repository lock](../../tools/Cargo.lock) selects `oxttl`
0.2.4 to match Shifty 0.7.0's exact `oxrdf` 0.3.4 requirement.
[N-Triples writing](https://docs.rs/oxttl/0.2.4/oxttl/ntriples/struct.NTriplesSerializer.html)
operates triple by triple; [oxrdfio](https://docs.rs/oxrdfio/) provides format
dispatch and [oxigraph](https://docs.rs/oxigraph/) a store. [This oxrdf version](https://docs.rs/oxrdf/0.3.4/oxrdf/dataset/enum.CanonicalizationAlgorithm.html)
offers RDFC-1.0 blank-node canonicalization behind `rdfc-10`; [upstream development](https://github.com/oxigraph/oxigraph/tree/9bb3962b54a0fededc9e714337091f6c6d1cfc6a/lib/oxrdfcanon)
puts it in `oxrdfcanon`.

**Verified.** The [generic checker](../../tools/check/src/main.rs#L12-L17) supplies a base IRI.

Parse the extension separately without a base; reject `@base`,
`BASE`, relative IRIs and blank nodes. Beyond the header and reviewed subclass
edges, allow only class, property and individual declarations and named shapes.
[PR #18 ruling 5](https://github.com/jscott3201/open-control-ontology/pull/18#issuecomment-7663376205) allows class-only
`brick:hasQuantity` and `brick:hasSubstance` IRIs typed in the pins as `qudt:QuantityKind` and `brick:Substance`, respectively.
Exclude quantity kinds marked `qudt:deprecated true` and substances retired by `brick:deprecation` or `owl:deprecated true`.
No list constraints (`sh:or`, `sh:in`, `sh:languageIn`, list paths) or per-class
`sh:rule`. Label and language meta-shapes live in `checks/classes.ttl`;
that file, fixtures and upstream graphs are outside the ban and the digest.

With locked `oxttl`/`oxrdf`, serialize distinct triples as UTF-8
N-Triples, one LF each, sort lines by unsigned bytes, concatenate and SHA-256.
Test reorderings, duplicates, round trips and a byte golden. Before admitting
lists or anonymous shapes, qualify bounded `rdfc-10` blank-node canonicalization.
With no blank nodes it changes no identifiers, hence the same writer and sort
must yield the same digest. This is not a claim of canonical Turtle output.

## 3. What fails every PR?

Extend the [existing gate](../../.agents/gate.sh), rather than
deferring semantic checks to release. Run all checks below on every PR:

1. Verify the upstream digests, parse every tracked Turtle file, regenerate
   the consumer file and compare bytes. Reject a changed import or stale output.
2. Require both class types, nonblank English `rdfs:label` and `skos:definition`,
   and declared `brick:hasAssociatedTag` values (at least one unless a registry class under `brick:Class` outside Point, Equipment, Location, Measurable and Collection).
   Every parent must resolve; reject cycles, aliases and deprecated parents.
   Follow local parents to a live Brick 1.5.0 class. Test each rejection.
3. Apply [library #127 §3](https://github.com/jscott3201/open-control-library/blob/e3cfc8f55bfbb4bc70b7d45c8e5961005b9b4a58/docs/design/rule-inputs-named-by-brick-class.md):
   capitalized words, single underscores, point-kind suffix for measured points,
   no Brick name collision (including aliases and retired names). Review
   specificity, entering/leaving water and supply air. Check the 64-byte limit
   on names and proposed qualified examples here; the library checks actual
   `Class__Qualifier` combinations, roles and relationships at its pin.
   A suffix requires its matching measured kind. Neither is allowed under
   `SoftwareSignal` (ruling 6). Reserve the three legacy names in §5. Rust checks each concrete derived
   class has resolvable input classes and exactly one listed function, even
   for inputs without dictionary entries.
4. Require unique local IRIs, English labels and definitions for properties
   and function individuals. Check object vs datatype property declarations,
   domain/range references and value types; require each function to be a
   named individual of the declared function type. Reject dangling references.
5. Allow only reviewed `rdfs:subClassOf` additions between existing live Brick
   classes. Reject redundant edges, new cycles and inherited disjointness
   (including equivalent classes and disjoint sets) in the combined hierarchy.
   Exercise positive and negative matches. Require a domain rationale and
   block unresolved conflicts: these checks cannot prove full OWL consistency.
6. Run Shifty as below, with pySHACL on the qualification schedule.

**Verified.** [Shifty 0.7.0](https://github.com/gtfierro/shifty/tree/v0.7.0)
is a BSD-3-Clause Rust project reporting Core, partial AF, no JavaScript
constraints and [W3C results](https://shifty.gtf.fyi/conformance.html).
Its [CLI](https://github.com/gtfierro/shifty/blob/v0.7.0/crates/shifty-cli/src/main.rs)
defaults to union scope and rule inference; a completed nonconforming run
can exit zero. [Brick 1.5.0](https://github.com/BrickSchema/Brick/releases/download/v1.5.0/Brick.ttl)
contains thousands of triple rules and `bsh:TagInferenceRule`, which follows
superclasses to `brick:hasAssociatedTag`.

**Identical offline inputs.** Merge RDF graphs with source-local
blank nodes kept distinct. Let B be pinned `Brick.ttl` plus QUDT 3.3.0 unit
and quantity-kind graphs, E the extension. Disable network imports; exclude
`recimports`, BACnet and s223. Give both validators the same serialized pairs:

| Pass | `data.nt` | `shapes.nt` |
| --- | --- | --- |
| Declarations | B + E | `checks/classes.ttl`, explicitly targeting each local class |
| Instances | B + E + one fixture | Brick + E minus all `sh:rule` links |

For another module, E is `core` and that module, and only the module's own
classes are targeted, against the shape for [its rules](modules.md#5-checks-and-migration-records).

Parse each document independently without a base, rejecting BASE directives
even in checks and fixtures. Scope blank labels by document and encounter
order; sort and deduplicate N-Triples lines. This is deterministic for the
pinned inputs, not RDFC-1.0. Remove all triples with predicate `sh:rule`
from **shapes only**, in both passes. Keep SPARQL targets and constraints.
The synthetic declaration probes add one document to data and target its
classes too; `invalid` also targets an untyped IRI and a literal explicitly,
and checks the French label directly against `check:English`.

**Validation only.** Disable RDFS, OWL-RL and SHACL-AF rule
inference on both sides. Test asserted facts without the rule set repairing
fixtures. For downstream tag inference rely on Brick's `bsh:TagInferenceRule`
in a separate inference step, not duplicate extension rules.

- Pin [`shifty-engine = "=0.7.0"`](https://docs.rs/shifty-engine/0.7.0/shifty_engine/)
  and [`shifty-parse = "=0.7.0"`](https://docs.rs/shifty-parse/0.7.0/shifty_parse/)
  in `tools/Cargo.toml`. Pass the parser's schema and graphs to
  [typed data-only validation](https://github.com/gtfierro/shifty/blob/v0.7.0/crates/shifty-engine/tests/graph_modes.rs)
  (`validate_graphs_with_mode`, `ValidationGraphMode::Data`) without an inference
  pass. Check conformance and identical failing focus sets against
  `validate_report_graphs_with_mode` in the same mode. Require non-empty
  reasons for every typed violation. Per focus the reason count must equal
  the RDF result count, except that it may be higher when that focus has
  a `NodeConstraintComponent` result: Shifty unfolds conjuncts while
  `sh:node` reports once per failing value (SHACL §4.7.1). Compare only the
  latter's RDF result keys, not internal algebra reasons. One lock avoids a separate git
  build, platform binaries and CLI parsing. For CLI reproduction only, run
  `shifty validate --data data.nt --shapes shapes.nt --graph-mode data --no-infer --format json`;
  parse JSON `conforms` and violations, never infer conformity from exit status.
- Run [pySHACL 0.40.2](https://github.com/RDFLib/pySHACL/tree/v0.40.2)
  from hash-locked wheels on pinned Python:
  `pyshacl -i none -a -s shapes.nt -f nt data.nt` (no `-it` or `-im`).
  N-Triples avoids RDFLib's Turtle rewriting of `xsd:double` lexical forms.
  [Advanced mode](https://github.com/RDFLib/pySHACL/blob/v0.40.2/pyshacl/validator.py#L298-L337)
  enables [SPARQL targets](https://github.com/RDFLib/pySHACL/blob/v0.40.2/pyshacl/shape.py#L362-L383)
  but also gathers and applies rules. [Rule discovery](https://github.com/RDFLib/pySHACL/blob/v0.40.2/pyshacl/rules/__init__.py#L61-L75)
  iterates `subject_objects(SH_rule)`, now empty. Read the RDF report,
  never the exit status, for conformance. Limit each stream to 4 MiB
  and each invocation to 60 seconds.

**Promotion.** Run both every PR. Require `pins --qualify` to report no
missing components and no missing classes: every constraint component in
the declaration and Brick instance shapes must fail with parity in at
least one fixture, and each local class must be an explicit `rdf:type`
in a conforming instance fixture. Count top-level results only: nested
checks such as `languageIn` inside a qualified count do not earn credit
for the enclosing failure. Errors, missing reports, unsupported
required features and mismatches block promotion; pySHACL remains authoritative
if qualification fails. After parity, run Shifty every PR and both in `full`;
reopen qualification on tool, shape or upstream changes or any disagreement.

**Qualification status (GitHub #15): not promoted.** Both gate modes run
`pins --qualify` with an isolated Python environment. Refresh the wheel
lock from `tools/` with the command in `requirements.txt`. Dependency
installation needs a wheel cache or package index; validation does not
follow imports. The verifier supplies the checked bytes directly.

The declarations pass adds explicit `sh:targetNode` triples for all local
OWL classes. A separate metadata probe
exercises a complete bilingual class and a class missing an English label
and definition. `sh:languageIn` checks English language ranges; the Rust
declaration check additionally requires exact `@en`. The instance probes
include a temperature sensor with a QUDT-declared unit and an unknown unit.
Boundary probes target the pinned azimuth and resolution shapes directly
and attach the existing BACnet object-name property from inside `sh:or`
to a targeted probe. This makes the bounds and length failures top-level.
Missing component failures or missing positive classes fail qualification.
Both reports must match `tests/expected/` on conformance and sorted
results, including multiplicity, focus, optional canonical path, component,
source shape, severity and optional value. Resolve Shifty blank IDs in its
loaded shapes graph. For pySHACL match the copied description back to that
graph. Key anonymous shapes by named `sh:property`/`sh:node` owners, path
and sorted constraint signature, including nested shapes. For identical direct
properties without explicit targets, require a unique implicit class owner
in the named focus node's type ancestry. A shape used only through `sh:node`
cannot independently produce a top-level property failure. A named owner
reached through `sh:property` can (SHACL §4.7.2), so it blocks narrowing.
Ambiguous matches fail closed. Never compare blank labels across validators.

Only after every class has a positive fixture and all the above comparisons
pass may a follow-up PR move Python setup and the oracle to `full`. Keep
Shifty and the expected results on every PR, update the workflow checker
and its tests together, and restore both validators on PRs on any trigger
above. Until then, a disagreement fails the gate and pySHACL decides the
expected semantics.

**Known disagreement affecting promotion (GitHub #15).** Against
`sh:maxInclusive 360`, pySHACL 0.40.2 incorrectly accepts `"NaN"^^xsd:double`
and `xsd:boolean` values. In `pyshacl/rdfutil/compare.py`, `compare_literal`
falls through to `-1` when neither equality nor greater-than succeeds,
misclassifying unordered or incomparable values as smaller. NaN also
satisfies Brick's `bsh:NumericValue`. Shifty 0.7.0 correctly reports both
violations under SHACL §4.2. A Shifty-only regression test pins these
cases outside the parity corpus. Resolve this disagreement explicitly
before deciding on promotion; full component coverage does not settle it.

## 4. What crosses repository boundaries?

**Verified.** [Brick 1.5.0](https://github.com/BrickSchema/Brick/releases/download/v1.5.0/Brick.ttl)
inlines REC and imports `https://w3id.org/rec/recimports`, QUDT 3.3.0 unit and quantity-kind graphs
and BACnet. [Brick](https://github.com/BrickSchema/Brick/blob/v1.5.0/LICENSE)
and [REC v4.0.0](https://github.com/RealEstateCore/rec/blob/v4.0.0/LICENSE)
use BSD-3-Clause; [QUDT 3.3.0](https://github.com/qudt/qudt-public-repo/blob/v3.3.0/LICENSE.md)
requires CC BY 4.0 attribution to QUDT.org. The [Open223 file](https://open223.info/223p.ttl)
declares Apache-2.0; [Open223](https://open223.info/) is a community source.

Ship only our triples. Keep future REC and s223 alignments in
separate optional graphs with independent digests, rather than force both
on every reader. Have #2 confirm the bundled REC 4.0 provenance and notices,
and the authoritative s223 bytes. Never copy standard text. Use only listed,
verified files; if a shape needs another import (including BACnet), block
until separately pinned and licensed. No claim of full import closure.

Follow [revision 1 in place until 1.0.0](../../AGENTS.md).
`owl:versionInfo` is the version of these triples (first `0.1.0`), not a
format revision. It rises when a triple differs from the last release and
otherwise stays; `dist/modules.json` names the release. The
[module design](modules.md#3-files-versions-and-digests) decided this on
2026-12-19. Before that, `owl:versionInfo` held the release's identity.
Instead of following a branch or tag, each consumer records
the full tagged commit, artifact path, SHA-256, namespace, revision and
upstream manifest digest. Verify before parsing; reject mismatches.
Add a class and fixtures here first, review and tag, then advance pins in
separate consumer PRs as needed. The library packages the verified `.nt`
with its dictionaries and retires migrated declarations atomically. M8
`oce-semantics`/`oce-bind` reads the same file with pinned Brick for subclass
matching; reject package/pin skew before binding.

## 5. First content

First content PR into `development`: just `oco:Demand_Override_Status` under
`brick:Overridden_Status` for `sys#demand_override_active`. Prove it matches
the parent and that generic overrides do not match the child. This tests the
[owner ruling](https://github.com/jscott3201/open-control-library/issues/123#issuecomment-7646346302)
without releasing an incomplete vocabulary.

**Verified.** In [Shifty 0.7.0](https://github.com/gtfierro/shifty/blob/v0.7.0/crates/shifty-engine/src/lib.rs#L144-L159),
`shifty_engine::infer` is private; the engine exposes inference via a session.

**Optional smoke test for the first content PR.** In a separate session with
`SessionOptions.inference` enabled, give one demand-override instance no
asserted tags. Check `session.inferred()` for `brick:hasTag` with a tag
associated only with the extension class, via Brick's `bsh:TagInferenceRule`.
Keep those inferred triples out of both validation inputs.

Then add missing measured points and auxiliary heat, RTU heat source and ERV
recovery equipment; reuse `brick:Lighting_Equipment`. Move `SoftwareSignal`,
`DerivedSignal` and `DerivedAggregate` together, preserving that parent-to-child
order under `brick:Point`. Stage library integration on the complete commit;
tag `v0.1.0` only after the full library class set lands, then confirm the
library pin against the tagged commit.

**Verified.** In [Brick 1.5.0, lines 9024–9029 and 12672–12677](https://github.com/BrickSchema/Brick/releases/download/v1.5.0/Brick.ttl),
`Cooling_Valve` controls air temperature via a cooling coil;
`Chilled_Water_Valve` only specifies modulation of chilled-water flow.

## Rulings

1. **[Use `oco:` for `https://w3id.org/open-control/brick#`.][ruling]** Publish Turtle on GitHub Pages before requesting the redirect. The maintainer is `jscott3201`, contact `jscott3201@gmail.com`.
2. **[Keep revision 1 free of blank nodes and relative IRIs.][ruling]** Separate checking shapes from declarations and named shapes. Pin sorted N-Triples by SHA-256 and qualify RDFC-1.0 before admitting lists.
3. **[Validate with Shifty 0.7.0, inference off.][ruling]** Cross-check with pySHACL 0.40.2 on every PR during qualification, then in `full`. If qualification fails, pySHACL remains authoritative.
4. **[Start with `oco:Demand_Override_Status`; release the full library class set.][ruling]** The first content PR adds only that class. Wait for the remaining classes before tagging `v0.1.0`.
5. **[Defer `Chilled_Water_Valve` ⊑ `Cooling_Valve` for domain review.][ruling]** The [refinement to library #123 item 3](https://github.com/jscott3201/open-control-library/issues/123#issuecomment-7660443022) requires rules needing a chilled-water valve to name it explicitly until a narrower axiom is agreed.
6. **[Place `SoftwareSignal` under `brick:Point`; require point-kind suffixes only for measured points.][ruling]** Derived classes retain names such as `Expected_Pump_Power`.

[ruling]: https://github.com/jscott3201/open-control-ontology/pull/6#issuecomment-7660442855
