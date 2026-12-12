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

**Proposed.** Reserve `https://w3id.org/open-control/brick#` as `oco:`, with
the fragmentless IRI naming the ontology. Secure the redirect and a maintainer
before the first pin; availability is unverified. Serve the Turtle there for
people, never as a floating build input. A repository URL ties names to its
owner; reusing [the library's `ocl:` URN](https://github.com/jscott3201/open-control-library/blob/development/routines/ontology/ocl-vocabulary.ttl)
would mix shared classes with library-only binding terms. Keep release numbers
out of IRIs. Compare expanded IRIs, never prefix spellings.

## 2. What do we write and ship?

**Verified.** [Brick explicitly supports both manual Turtle and Python](https://docs.brickschema.org/extra/extending.html#creating-extensions).
The [1.5.0 generator](https://github.com/BrickSchema/Brick/blob/v1.5.0/generate_brick.py#L1070-L1090)
imports Python modules: `demo_extension.new_sensors` becomes
`extensions/demo_extension/new_sensors.ttl`. Its [class builder](https://github.com/BrickSchema/Brick/blob/v1.5.0/generate_brick.py#L304-L316)
emits `owl:Class`, `sh:NodeShape` and subclass edges.
[Imports are supplied by the module](https://github.com/BrickSchema/Brick/blob/v1.5.0/bricksrc/ontology.py);
the [demo](https://github.com/BrickSchema/Brick/blob/v1.5.0/demo_extension/new_sensors.py)
imports SHACL and uses the current date. Importing Brick is our [explicit requirement](https://github.com/jscott3201/open-control-ontology/issues/3).

**Proposed.** Author `extensions/brick_extension_oco.ttl` directly. Give its
`owl:Ontology` exactly one `owl:imports`, `<https://brickschema.org/schema/1.5/Brick>`
([released graph](https://github.com/BrickSchema/Brick/releases/download/v1.5.0/Brick.ttl)),
distinct from the class namespace `https://brickschema.org/schema/Brick#`.
Python/rdflib generation helps with complex property shapes; a hybrid adds a
second authoring path. Neither earns its cost for a class list. Keep one source
and derive one checked-in consumer file, `dist/brick-extension.nt`.

**Verified.** The [repository lock](../../tools/Cargo.lock) selects `oxttl`
0.2.6 and `oxrdf` 0.3.6. [N-Triples writing](https://docs.rs/oxttl/0.2.6/oxttl/ntriples/struct.NTriplesSerializer.html)
operates triple by triple; [oxrdfio](https://docs.rs/oxrdfio/) provides format
dispatch and [oxigraph](https://docs.rs/oxigraph/) a store. [This oxrdf version](https://docs.rs/oxrdf/0.3.6/oxrdf/dataset/enum.CanonicalizationAlgorithm.html)
offers RDFC-1.0 blank-node canonicalization behind `rdfc-10`; [upstream development](https://github.com/oxigraph/oxigraph/tree/9bb3962b54a0fededc9e714337091f6c6d1cfc6a/lib/oxrdfcanon)
puts it in `oxrdfcanon`.

**Proposed.** Do not assume stable Turtle formatting or iteration order. For
revision 1 reject blank nodes and relative IRIs in **our extension only**.
Use `oxttl` and `oxrdf` to parse, serialize each distinct triple as UTF-8
N-Triples with one LF, sort whole lines by unsigned bytes and concatenate.
Hash those exact bytes with SHA-256. This is a project byte convention, not
an RDFC claim. No store, `rdf-canon` or Sophia needed. If anonymous shapes
become necessary, qualify bounded RDFC-1.0 first. Use `oxrdfio` when another
format is needed. Build Rust tools from locked sources; review byte changes
on upgrades against a golden, reordered input, duplicate triples and a round trip.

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
   capitalized words, single underscores, point-kind suffix for concrete points,
   no Brick name collision (including aliases and retired names). Review
   specificity, entering/leaving water and supply air. Check the 64-byte limit
   on names and proposed qualified examples here; the library checks actual
   `Class__Qualifier` combinations, roles and relationships at its pin.
4. Allow only reviewed `rdfs:subClassOf` additions between existing live Brick
   classes. Reject redundant edges, new cycles and inherited disjointness
   (including equivalent classes and disjoint sets) in the combined hierarchy.
   Exercise positive and negative matches. Require a domain rationale and
   block unresolved conflicts: these checks cannot prove full OWL consistency.
5. Run the paired SHACL checks below. A parser-only pass would miss a shape
   that rejects every instance; a shapes-only pass could target no instances.

**Verified.** [Shifty 0.7.0](https://github.com/gtfierro/shifty/tree/v0.7.0)
is a BSD-3-Clause Rust project reporting Core, partial AF, no JavaScript
constraints and a [pinned W3C suite](https://shifty.gtf.fyi/how-to/conformance.html).
Its [release notes](https://github.com/gtfierro/shifty/releases/tag/v0.7.0)
show changing AF support. [pySHACL](https://github.com/RDFLib/pySHACL/tree/v0.40.2)
allows explicit shapes, inference and import settings.

**Proposed.** Qualify Shifty as primary, rather than require Python's
`brickschema` loader or trust either validator alone. Build its CLI from the
[v0.7.0 commit](https://github.com/gtfierro/shifty/tree/bc1a0c1a417ac53e38067e12250247a5f9fe9798)
with its lockfile; install pySHACL 0.40.2 and transitive
dependencies from hash-locked wheels on a pinned Python. Before promotion and
on every PR, give both identical offline graphs, no automatic imports or extra
inference. Validate extension declarations with local shapes targeting each
local class, then instances of **each** new class with Brick and extension
shapes together, supplying the pinned hierarchy as data. Include a known
Brick violation and a missing-metadata case; assert expected focus nodes and
constraint components as well as conformity. Block on unsupported required
features, errors or disagreement. Parity is untested; if qualification fails,
keep pySHACL authoritative pending owner review, never silently skip shapes.

## 4. What crosses repository boundaries?

**Verified.** [Brick 1.5.0](https://github.com/BrickSchema/Brick/releases/download/v1.5.0/Brick.ttl)
contains REC terms and imports REC, QUDT 3.3.0 unit and quantity-kind graphs
and BACnet. [Brick](https://github.com/BrickSchema/Brick/blob/v1.5.0/LICENSE)
and the [REC repository](https://github.com/RealEstateCore/rec/blob/main/LICENSE)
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

**Proposed.** Start with just `oco:Demand_Override_Status` under
`brick:Overridden_Status` for `sys#demand_override_active`. Prove it matches
the parent and that generic overrides do not match the child. This tests the
[owner ruling](https://github.com/jscott3201/open-control-library/issues/123#issuecomment-7646346302)
without coupling the first pin to the entire rename.

**Proposed.** Next, review the chilled-water valve → cooling valve edge
separately: a chilled-water application may not imply coil control. Then
add missing measured points and auxiliary heat, RTU heat source and ERV
recovery equipment; reuse `brick:Lighting_Equipment`. Move `SoftwareSignal`,
`DerivedSignal` and `DerivedAggregate` together, retaining their hierarchy
and reserving those three legacy spellings. Require each concrete derived
class under `DerivedSignal` to link to input classes and a listed function,
even when an input lacks a dictionary entry. Defer the library cutover until
the pinned release covers every class it uses.
