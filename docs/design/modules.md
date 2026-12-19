# Ontology modules beyond rule inputs

**Status: draft for review, 2026-12-19.**
[#38](https://github.com/jscott3201/open-control-ontology/issues/38).
This note changes no term, file or digest. It extends the
[revision 1 design](brick-extension.md), which stays in force for `core`.

Each section says what is **settled** (an owner decision already on an issue),
**proposed** (this note's answer, to confirm in review) or **open**.
Facts were checked at ontology [`69f4feb0`][onto], library
[`86cc2ac7`][lib] and engine [`707105d9`][eng].

**Settled** (owner, 2026-12-19, on #38): the extension widens beyond rule
inputs, as modules in this repository, each with its own digest. Brick 1.5.0
with REC 4.0 and QUDT 3.3.0 stays the base. Terms use Brick first, and named
classes where Brick falls short. Tariff and billing terms stay out
([#37](https://github.com/jscott3201/open-control-ontology/issues/37)).

## 1. Which module holds a term?

**Proposed: one test decides.** A term is in `core` when a library rule or
routine, or the point dictionary behind it, names it: as an input, as equipment
or as a derivation function. Every other term is in the module for its subject.
The test is about who reads the term, because the library and the engine's
binder read `core` and nothing else.

| Module | Holds | First reader |
| --- | --- | --- |
| `core` | Today's 51 classes, 16 derivation functions and 2 link properties | Library and engine binder |
| `operations` | Schedules, demand groups, fault cases, control programs, command claims | A host |
| `references` | Modbus and Haystack addresses, beside `ref:BACnetReference` | A host, exchange tools |
| `binding` | The library's semantic profile and derivation manifest vocabulary (§6) | Library tools |
| `affordances` | What an automated writer must know before it commands a point | A host |

**This splits #36 and #37**, which #38 proposed to place in `operations` whole:

| Term | Module | Why |
| --- | --- | --- |
| Scheduled occupancy | `core` | Input of the AHU rules ([library #298](https://github.com/jscott3201/open-control-library/issues/298)) |
| Time to next occupancy | `core` | Input of `OptimalStart` ([library #301](https://github.com/jscott3201/open-control-library/issues/301)) |
| Cooling and heating demand level | `core` | Input of the demand limit routine ([library #300](https://github.com/jscott3201/open-control-library/issues/300)) |
| Schedule, and the relation from a space or equipment to the schedule that governs it | `operations` | No rule reads them |
| Demand group, exempt member, demand mode, shift phase, demand target, projected demand | `operations` | No library row names them yet |

If these point classes stayed in `operations`, the library could not name them
in a dictionary and the binder could not match them.

**A term can move.** When a library row first names an `operations` term, the
term moves to `core` in the next `core` release. Its IRI does not change (§2),
and the move is recorded (§5). A term is declared in exactly one module at
any tag.

**Reuse before adding.** Read in the pinned `Brick.ttl`:

| Need | Start from | What is missing |
| --- | --- | --- |
| Schedule | `brick:Schedule_Temperature_Setpoint` is the only class with the word | A schedule class and the governing relation |
| Occupancy | `brick:Occupancy_Command`, `Occupancy_Status`, `Occupied_Mode_Status` | What the schedule says, as distinct from what the equipment is told |
| Measured demand | `brick:Demand_Sensor`, `Peak_Demand_Sensor`, `Demand_Setpoint` | Nothing for a measured value |
| Load shedding | `brick:Load_Shed_Command`, `_Status`, `_Setpoint`, `Curtailment_Override_Command` | Level, phase and exemption |
| Demand group | `brick:Automation_Collection`, whose definition invites subclasses; members by `rec:includes` | The subclass |
| Fault case | `rec:Event`, with `rec:start` and `rec:end`. `brick:Fault_Status` is a point, not a case | A case that names its rule, equipment and state |
| Command claim | `rec:ActuationEvent` is one message to a point; `rec:Agent` can be the holder | A claim that is held over time |
| Control program | No match by name in Brick or REC | The class |
| Field device | `brick:Controller` and its Modbus and BACnet subclasses, `brick:hosts` | Nothing |
| Point address | `ref:BACnetReference`, `ref:TimeseriesReference`, `ref:IFCReference` | Modbus and Haystack |
| Writable range | `brick:Limit`, `Min_Limit`, `Max_Limit`, which are points | A range that is not itself a point |
| Protective function | `brick:Freeze_Status`, `Low_Freeze_Protect_Temperature_Parameter` and others name single cases | A mark that covers them all |

**Open:** the class names. An `oco:SoftwareSignal` descendant may not end in
`_Status` or `_Command`, so the #36 names need that rule or an amendment.
Each module's issue settles its names.

## 2. Namespaces

**Proposed: one namespace for building terms, a second for `binding`.**

| Modules | Namespace |
| --- | --- |
| `core`, `operations`, `references`, `affordances` | `oco:` = `https://w3id.org/open-control/brick#` |
| `binding` | `ocb:` = `https://w3id.org/open-control/binding#` |

- **One namespace lets a term move** to `core` without a new IRI. With one
  namespace per module, the same move would rename a class that sites already
  store. The cost is that an IRI does not say which module declares it.
- Each module has its own ontology IRI for its header, such as
  `https://w3id.org/open-control/operations`. Every term outside `core`
  carries `rdfs:isDefinedBy` with that IRI. No link means `core`, whose
  bytes stay as they are.
- A local name is unique across all `oco:` modules, and still may not repeat
  a Brick name.
- **`binding` is separate** because it describes library documents, not
  buildings. Its properties have names such as `source`, `input`, `kind` and
  `unit`, which should not become `oco:` terms. The prefix is not `ocl:`,
  which has another meaning in the library (§6).

**Effect on [#10](https://github.com/jscott3201/open-control-ontology/issues/10),
which stays parked.** The prepared rule sends `brick` to `brick.ttl`, which
holds `core` only. An `operations` IRI would then resolve to a file that does
not declare it. Nothing is registered yet, so the rule can still change.
**Open:** publish one generated union of the `oco:` modules for readers, point
`brick` at it, and add a rule for `binding`. Nobody pins the union.

## 3. Files, versions and digests

**Proposed.**

| Module | Source | Consumer file |
| --- | --- | --- |
| `core` | `extensions/brick_extension_oco.ttl` (unchanged) | `dist/brick-extension.nt` (unchanged) |
| others | `extensions/<module>.ttl` | `dist/<module>.nt` |

Every module uses the revision 1 serializer: distinct triples, sorted by byte,
SHA-256 in a sidecar. A module's header imports the `core` ontology IRI. As
today, no tool follows an import.

**Each module has its own version.** This has to change first. Today:

- the [release steps][ci] set `core`'s `owl:versionInfo` to the tag's version;
- the checker compares that value with [a constant][version];
- [Pages][pages] refuses a tag whose version differs.

So every ontology release, even one that adds only a Modbus term, would change
the `core` digest. Instead, a tag `vX.Y.Z` releases the repository, and a
module's `owl:versionInfo` moves only when its own triples change. The gate
compares with the previous tag and refuses changed triples with an old version,
and a new version with no other change.

**A release manifest joins them.** `dist/modules.json`, generated and checked
by the gate. Pages checks the tag against it, not against the `core` header.

```json
{
  "revision": 1,
  "release": "0.2.0",
  "modules": {
    "core": {
      "iri": "https://w3id.org/open-control/brick",
      "version": "0.1.0",
      "path": "dist/brick-extension.nt",
      "sha256": "7a210a0df063cc3592bd677dbee8e8ba16a061a5fd23c2e2b182d798b8933ee7"
    },
    "references": {
      "iri": "https://w3id.org/open-control/references",
      "version": "0.1.0",
      "path": "dist/references.nt",
      "sha256": "<digest of dist/references.nt>",
      "core_sha256": "7a210a0df063cc3592bd677dbee8e8ba16a061a5fd23c2e2b182d798b8933ee7"
    }
  }
}
```

## 4. The pin rule

**Proposed.**

1. **`core` reaches a host through the library.** A host does not pin `core`
   itself: it uses the digest in the library's pin record, which the engine's
   binder must also accept.
2. **A host pins the other modules at one ontology tag**, by path and digest
   from `dist/modules.json`. It does not mix tags.
3. **The `core` digests must be equal.** Each module entry records the `core`
   it was checked against. A host refuses a tag whose `core_sha256` is not the
   digest its library pin carries. There are no ranges and no "or later".
4. The record is in the manifest, not in the module's triples. A `core` release
   then leaves the digest of an untouched module alone.

**What this does and does not give a host.** While `core` stands still, a host
can take any new tag with no library or engine release. After `core` changes,
it cannot: every later tag extends the new `core`, so the host stays on the last
tag that matches until its library and engine pins advance. The engine binder
accepts one `core` digest, [compiled in][wire], so today that also takes an engine
release ([engine #1145](https://github.com/jscott3201/open-control-engine/issues/1145)
asks to make the index an input).

**`core` will change.** "Unchanged" in #38 means unchanged by this work and by
the other modules. Known changes are the reworded derivation functions
([#35](https://github.com/jscott3201/open-control-ontology/issues/35)) and the
three inputs in §1. **Proposed:** ship them as one `core` release, and advance
the library and engine pins once. Later `core` changes are batched the same way.

**Upstream pins.** The library also records the digest of `pins/upstream.json`.
A module that needs another upstream file records it in `pins/<module>.json`,
so that digest stays tied to `core`.

## 5. Checks and migration records

Each module runs the whole gate. The revision 1 rules were written for `core`,
so the current checker was run on one-term probes appended to the extension:

| Probe | Result |
| --- | --- |
| Subclass of `brick:Automation_Collection` | Accepted |
| `oco:` class under `brick:Entity`, and a relation with that class as its range | Accepted |
| Datatype property with a Brick domain | Accepted |
| Property shape with its own IRI | Accepted |
| Subclass of `ref:ExternalReference` or `rec:Event` | Refused: a parent must be a `brick:` class |
| Datatype property with the domain `ref:ExternalReference` | Refused |
| Relation with the range `brick:Equipment` or `rec:Agent` | Refused |
| Class with no parent | Refused |
| Term outside the `oco:` namespace | Refused |
| Shape with a blank node | Refused |
| `core` header with another version | Refused |

The relation to a schedule class is therefore already allowed, which corrects
the review comment of 2026-12-19 on #36. These probes ran the declaration
checks only, not Shifty or pySHACL.

**Proposed changes, per module and never for `core`:**

- **Parents and ranges.** Each module lists the upstream classes it may extend
  or point at: `ref:ExternalReference` for `references`; named `rec:` and
  `brick:` classes for `operations`. Alias, retirement, cycle and disjointness
  checks still apply.
- **`binding` has its own rule set.** Its classes have no Brick parent and no
  tags. Labels, definitions, domains and ranges are required as everywhere.
- **Blank nodes and lists stay banned** in shipped files. `ref:BACnetReference`
  uses both. A new reference class uses property shapes with their own IRIs.
- **Validation.** The data for a module's passes is Brick, QUDT, `core` and that
  module. Each local class needs a conforming fixture, as now. Both validators
  run on every module until
  [#15](https://github.com/jscott3201/open-control-ontology/issues/15) settles promotion.

**Modules do not depend on each other.** Each extends `core` only. A module that
needs a term from another is a sign that the term belongs in `core` or that the
two are one module.

**Migration records** ([#34](https://github.com/jscott3201/open-control-ontology/issues/34)):
one `dist/<module>.migration.json` per module, outside the pinned digest, with
its own checksum. Beside renamed, replaced and retired it lists **moved**: same
IRI, other module. The gate finds added and removed terms by comparing with the
previous tag across all modules, so a move is not reported as a retirement.

## 6. Moving the library's vocabulary into `binding`

**What is there.** `routines/ontology/ocl-vocabulary.ttl` declares 9 classes and
57 properties under `urn:open-control-library:ontology:`, version `0.1.0-draft`.
All 66 are used by the library's two semantic schemas and by its SHACL file.
None has a label, a definition or a domain, and 32 have a range.

**No bundle breaks.** No rule, routine, dictionary or registry entry uses the
namespace. It appears in nine tracked files: the vocabulary, the pin record, the
shapes, one schema, `SCHEMA.md`, the lint and its test, and two synthetic
fixtures. A second schema and a second lint module use the prefix without the
IRI. The library crate ships the vocabulary and the pin record, so a reader
of those two files is affected.

**Two other uses of `ocl` stay exactly as they are:**

- `ocl:<bundle-id>` in `derived_from`, which the engine's registry [parses][registry];
- schema names such as `ocl/card/v1`.

A text replacement of `ocl:` would break the first. The change replaces the
namespace IRI and the terms, file by file.

**Proposed steps.**

1. **Here:** review the 66 terms before copying them. Some may repeat Brick, QUDT
   or `core` (`unit`, `quantityKind`, `brickClass`, `localClass`). Write the
   missing labels, definitions, domains and ranges for those that stay. This is
   most of the work.
2. **Here:** release `binding`.
3. **Library, one pull request:** pin `binding` in place of the `local` record,
   change the schemas, shapes, lint and fixtures to the new IRI, and delete
   `ocl-vocabulary.ttl`. Mark it `Breaking (format)` with migration steps.

There is no alias, no `owl:equivalentClass` and no reader for both namespaces:
formats stay at revision 1 and change in place before 1.0.

**Proposed:** the library's SHACL file stays in the library, because it states the
rules of the library's own documents. Only the vocabulary moves.

`binding` does not describe the engine's `oce/bind/v1` request, which is JSON
with its own contract.

## 7. Alignment graphs and templates

**Alignments: here.** The revision 1 design already puts REC and 223 alignments
in separate optional graphs with their own digests. A Haystack-to-Brick graph
goes beside them: `alignments/haystack.ttl` and `dist/alignments/haystack.nt`,
listed in the manifest. No module imports an alignment. Record the licence of
the Haystack definitions before copying any of them.

**Equipment templates: generated in the library.** A template says which points
an equipment needs, and that is what the point dictionaries hold. This
repository does not hold rule content.

- **Confirmed rows only.** At this library commit 72 of 185 rows are confirmed,
  95 are provisional and 18 carry no flag. A template made from an unconfirmed
  row would turn a guess into a requirement. The generator lists the rows it
  leaves out.
- Templates use `oco:` and Brick classes, with their own IRIs and digest, and
  ship with a library release. Templates for one site belong to its host.

**Open:** whether to shape them so that BuildingMOTIF can read them. That format
was not checked for this note.

## 8. Follow-up issues

To be cut after review, in this order:

| # | Where | Issue | Needs |
| --- | --- | --- | --- |
| 1 | Ontology | Module versions, `dist/modules.json`, per-module rules, Pages and release steps; migration records (#34). No new terms | This note |
| 2 | Ontology | One `core` release: #35, and the three inputs of §1 | 1 |
| 3 | Library and engine | Advance both `core` pins together | 2 |
| 4 | Ontology | `references`: Modbus and Haystack | 1 |
| 5 | Ontology | `operations`: the rest of #36 and #37, fault case, program, claim | 1 |
| 6 | Ontology, then library | `binding` (§6) | 1 |
| 7 | Ontology | `affordances` | 1 |
| 8 | Ontology | Haystack alignment graph | 1 |
| 9 | Library | Equipment templates from confirmed rows | Confirmed dictionaries |

Items 4 to 8 do not wait for each other.

## 9. Questions for review

1. Does the test in §1 decide what is in `core`? It makes `core` change more
   often, and each change costs a library and an engine pin advance.
2. One `oco:` namespace for building terms, and a separate one for `binding`?
3. Exact `core` equality for a host's other modules, with no ranges?
4. A generated union file as the target of the `brick` redirect, when #10 resumes?
5. Does the library keep its SHACL file when the vocabulary moves?

[onto]: https://github.com/jscott3201/open-control-ontology/tree/69f4feb0afba2a3eb02f8770b69559b767944542
[lib]: https://github.com/jscott3201/open-control-library/tree/86cc2ac70026b9238ac1c1bc148e842393d8ab84
[eng]: https://github.com/jscott3201/open-control-engine/tree/707105d97a377f7f99a5bb253816fb2c4bc07d16
[ci]: https://github.com/jscott3201/open-control-ontology/blob/69f4feb0afba2a3eb02f8770b69559b767944542/docs/ci.md#release
[version]: https://github.com/jscott3201/open-control-ontology/blob/69f4feb0afba2a3eb02f8770b69559b767944542/tools/check/src/bin/pins/extension.rs#L226
[pages]: https://github.com/jscott3201/open-control-ontology/blob/69f4feb0afba2a3eb02f8770b69559b767944542/.github/workflows/pages.yml
[wire]: https://github.com/jscott3201/open-control-engine/blob/707105d97a377f7f99a5bb253816fb2c4bc07d16/crates/leverage/oce-bind/src/wire.rs#L391
[registry]: https://github.com/jscott3201/open-control-engine/blob/707105d97a377f7f99a5bb253816fb2c4bc07d16/crates/leverage/oce-registry/src/index.rs#L219
