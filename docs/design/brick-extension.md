# The Open Control Brick extension

**Proposed · [#3](https://github.com/jscott3201/open-control-ontology/issues/3) · owner review before implementation.**
**Verified** marks source observations and recorded decisions. **Proposed** marks
our recommendations and inferences, including trade-offs and risks.

**Verified.** [#3 and its Rust-first comment](https://github.com/jscott3201/open-control-ontology/issues/3)
put one standalone extension here, superseding **only the home** in item 7 of
the [library rulings](https://github.com/jscott3201/open-control-library/issues/123#issuecomment-7646346302).
The [release plan](https://github.com/jscott3201/open-control-ontology/issues/4)
requires [upstream pins and licence records](https://github.com/jscott3201/open-control-ontology/issues/2)
before classes land. Neither consumer edits `Brick.ttl`.

## 1. Which names do consumers keep?

**Verified.** [w3id redirects to existing HTTPS content](https://github.com/perma-id/w3id.org/blob/master/docs/guides/create-an-id.md);
it does not host the graph.

**Proposed.** Use `oco:` = `https://w3id.org/open-control/brick#`; omit `#`
for the ontology IRI. First publish the Turtle on this repository's GitHub
Pages at `https://jscott3201.github.io/open-control-ontology/brick.ttl`.
Verify `Accept: text/turtle` returns Turtle, then submit `ids/open-control/`
with a 302 rule matching `^brick$` (fragments stay client-side), maintainer
`jscott3201` and owner-supplied email. If rejected, seek `open-control-ontology/`
instead and update all IRIs **before** any pin. Compare full IRIs; never
resolve the redirect at build time.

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

**Proposed.** Author `extensions/brick_extension_oco.ttl` directly. Give its
`owl:Ontology` exactly one `owl:imports`, `<https://brickschema.org/schema/1.5/Brick>`
([released graph](https://github.com/BrickSchema/Brick/releases/download/v1.5.0/Brick.ttl)),
distinct from the class namespace `https://brickschema.org/schema/Brick#`.
Avoid the generator's metadata risk and a hybrid's second authoring path.
Derive one checked-in consumer file, `dist/brick-extension.nt`.

**Verified.** The [repository lock](../../tools/Cargo.lock) selects `oxttl`
0.2.6 and `oxrdf` 0.3.6. [N-Triples writing](https://docs.rs/oxttl/0.2.6/oxttl/ntriples/struct.NTriplesSerializer.html)
operates triple by triple; [oxrdfio](https://docs.rs/oxrdfio/) provides format
dispatch and [oxigraph](https://docs.rs/oxigraph/) a store. [This oxrdf version](https://docs.rs/oxrdf/0.3.6/oxrdf/dataset/enum.CanonicalizationAlgorithm.html)
offers RDFC-1.0 blank-node canonicalization behind `rdfc-10`; [upstream development](https://github.com/oxigraph/oxigraph/tree/9bb3962b54a0fededc9e714337091f6c6d1cfc6a/lib/oxrdfcanon)
puts it in `oxrdfcanon`.

**Verified.** The [generic checker](../../tools/check/src/main.rs#L12-L17) supplies a base IRI.

**Proposed.** Parse the extension separately without a base; reject `@base`,
`BASE`, relative IRIs and blank nodes. Beyond the header and reviewed subclass
edges, allow only class, property and individual declarations and named shapes.
No list constraints (`sh:or`, `sh:in`, `sh:languageIn`, list paths) or per-class
`sh:rule`. Label and language meta-shapes live in `checks/classes.ttl`;
that file, fixtures and upstream graphs are outside the ban and the digest.

**Proposed.** With locked `oxttl`/`oxrdf`, serialize distinct triples as UTF-8
N-Triples, one LF each, sort lines by unsigned bytes, concatenate and SHA-256.
Test reorderings, duplicates, round trips and a byte golden. Before admitting
lists or anonymous shapes, qualify bounded `rdfc-10` blank-node canonicalization.
With no blank nodes it changes no identifiers, hence the same writer and sort
must yield the same digest. This is not a claim of canonical Turtle output.

## 3. What fails every PR?

**Proposed.** Extend the [existing gate](../../.agents/gate.sh), rather than
deferring semantic checks to release. Run all checks below on every PR:

1. Verify the upstream digests, parse every tracked Turtle file, regenerate
   the consumer file and compare bytes. Reject a changed import or stale output.
2. Require both class types, nonblank English `rdfs:label` and `skos:definition`,
   and at least one `brick:hasAssociatedTag` resolving to a declared tag.
   Every parent must resolve; reject cycles, aliases and deprecated parents.
   Follow local parents to a live Brick 1.5.0 class. Test each rejection.
3. Apply [library #127 §3](https://github.com/jscott3201/open-control-library/blob/e3cfc8f55bfbb4bc70b7d45c8e5961005b9b4a58/docs/design/rule-inputs-named-by-brick-class.md):
   capitalized words, single underscores, point-kind suffix for measured points,
   no Brick name collision (including aliases and retired names). Review
   specificity, entering/leaving water and supply air. Check the 64-byte limit
   on names and proposed qualified examples here; the library checks actual
   `Class__Qualifier` combinations, roles and relationships at its pin.
   Exempt `DerivedSignal` descendants from the suffix only (`Expected_Pump_Power`);
   reserve the three legacy names in §5. Rust checks each concrete derived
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

**Proposed — identical offline inputs.** Merge RDF graphs with source-local
blank nodes kept distinct. Let B be pinned `Brick.ttl` plus QUDT 3.3.0 unit
and quantity-kind graphs, E the extension. Disable network imports; exclude
`recimports`, BACnet and s223. Give both validators the same serialized pairs:

| Pass | `data.ttl` | `shapes.ttl` |
| --- | --- | --- |
| Declarations | B + E | `checks/classes.ttl`, explicitly targeting each local class |
| Instances | B + E + one fixture | Brick + E |

**Proposed — validation only.** Disable RDFS, OWL-RL and SHACL-AF rule
inference on both sides. Test asserted facts without the rule set repairing
fixtures. For downstream tag inference rely on Brick's `bsh:TagInferenceRule`
in a separate inference step, not duplicate extension rules.

- Pin [`shifty-engine = "=0.7.0"`](https://docs.rs/shifty-engine/0.7.0/shifty_engine/)
  in `tools/Cargo.toml`. Use [typed data-only validation](https://github.com/gtfierro/shifty/blob/v0.7.0/crates/shifty-engine/tests/graph_modes.rs)
  (`validate_graphs_with_mode`, `ValidationGraphMode::Data`) without an inference
  pass. Read `conforms` and violations directly. One lock avoids a separate git
  build, platform binaries and CLI parsing. For CLI reproduction only, run
  `shifty validate --data data.ttl --shapes shapes.ttl --graph-mode data --no-infer --format json`;
  parse JSON `conforms` and violations, never infer conformity from exit status.
- Run [pySHACL 0.40.2](https://github.com/RDFLib/pySHACL/tree/v0.40.2)
  from hash-locked wheels on pinned Python:
  `pyshacl -i none -s shapes.ttl -f turtle data.ttl` (no `-a`, `-it` or `-im`).
  Read the RDF report.

**Proposed — promotion.** Run both every PR until they agree on conformity,
focus nodes and constraint components for every class's positive fixture,
a Brick violation and missing metadata. Errors, missing reports, unsupported
required features and mismatches block promotion; pySHACL remains authoritative
if qualification fails. After parity, run Shifty every PR and both in `full`;
reopen qualification on tool, shape or upstream changes or any disagreement.

## 4. What crosses repository boundaries?

**Verified.** [Brick 1.5.0](https://github.com/BrickSchema/Brick/releases/download/v1.5.0/Brick.ttl)
inlines REC and imports `https://w3id.org/rec/recimports`, QUDT 3.3.0 unit and quantity-kind graphs
and BACnet. [Brick](https://github.com/BrickSchema/Brick/blob/v1.5.0/LICENSE)
and [REC v4.0.0](https://github.com/RealEstateCore/rec/blob/v4.0.0/LICENSE)
use BSD-3-Clause; [QUDT 3.3.0](https://github.com/qudt/qudt-public-repo/blob/v3.3.0/LICENSE.md)
requires CC BY 4.0 attribution to QUDT.org. The [Open223 file](https://open223.info/223p.ttl)
declares Apache-2.0; [Open223](https://open223.info/) is a community source.

**Proposed.** Ship only our triples. Keep future REC and s223 alignments in
separate optional graphs with independent digests, rather than force both
on every reader. Have #2 confirm the bundled REC 4.0 provenance and notices,
and the authoritative s223 bytes. Never copy standard text. Use only listed,
verified files; if a shape needs another import (including BACnet), block
until separately pinned and licensed. No claim of full import closure.

**Proposed.** Follow [revision 1 in place until 1.0.0](../../AGENTS.md).
Record release identity in `owl:versionInfo` (first `0.1.0`), not a new
format revision. Instead of following a branch or tag, each consumer records
the full tagged commit, artifact path, SHA-256, namespace, revision and
upstream manifest digest. Verify before parsing; reject mismatches.
Add a class and fixtures here first, review and tag, then advance pins in
separate consumer PRs as needed. The library packages the verified `.nt`
with its dictionaries and retires migrated declarations atomically. M8
`oce-semantics`/`oce-bind` reads the same file with pinned Brick for subclass
matching; reject package/pin skew before binding.

## 5. First content

**Proposed.** First content PR into `development`: just `oco:Demand_Override_Status` under
`brick:Overridden_Status` for `sys#demand_override_active`. Prove it matches
the parent and that generic overrides do not match the child. This tests the
[owner ruling](https://github.com/jscott3201/open-control-library/issues/123#issuecomment-7646346302)
without releasing an incomplete vocabulary.

**Proposed.** Then add missing measured points and auxiliary heat, RTU heat source and ERV
recovery equipment; reuse `brick:Lighting_Equipment`. Move `SoftwareSignal`,
`DerivedSignal` and `DerivedAggregate` together, preserving that parent-to-child
order under `brick:Point`. Stage library integration on the complete commit;
tag `v0.1.0` only after the full library class set lands, then confirm the
library pin against the tagged commit.

**Verified.** In [Brick 1.5.0, lines 9024–9029 and 12672–12677](https://github.com/BrickSchema/Brick/releases/download/v1.5.0/Brick.ttl),
`Cooling_Valve` controls air temperature via a cooling coil;
`Chilled_Water_Valve` only specifies modulation of chilled-water flow.

## 6. Owner questions — proposed answers

1. **Identity?** Use `oco:` on w3id backed by GitHub Pages, maintained by
   `jscott3201` (please supply email), rather than tie class IRIs to a host.
2. **Blank nodes?** Keep revision 1 declarations and named shapes list-free;
   put meta-shapes outside the artifact rather than require RDFC now.
3. **Validation?** Use typed Shifty with rules off and paired qualification,
   then pySHACL in `full` and as fallback, rather than permanent dual PR runs.
4. **Release?** Start with demand override on `development`; wait for full
   library coverage before `v0.1.0`, rather than tag the first slice.
5. **Valve edge?** Refine [item 3](https://github.com/jscott3201/open-control-library/issues/123#issuecomment-7646346302):
   defer `Chilled_Water_Valve` → `Cooling_Valve` pending evidence of coil
   control, rather than classify every chilled-water valve as coil-specific.
6. **Signals?** Parent `SoftwareSignal` under `brick:Point` rather than exempt
   it from ancestry. Keep derived names like `Expected_Pump_Power` rather
   than force measured-point suffixes onto computed values.
