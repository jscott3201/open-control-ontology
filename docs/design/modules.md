# Ontology modules beyond rule inputs

**Status: decided, 2026-12-19.**
[#38](https://github.com/jscott3201/open-control-ontology/issues/38).
This note changes no term, file or digest. The issues in §8 make the changes.
It extends the [revision 1 design](brick-extension.md), which stays in force for
`core` except in two places, to be corrected there when the change lands:

- its §4 puts the release's identity in `owl:versionInfo`. That value becomes
  the module's own version (§3);
- its §1 redirects the ontology IRI to the authored `core` Turtle. The target
  becomes the union file (§2).

**Settled** marks an owner decision; §9 lists them all. **Proposed** marks the
rest of the design, which review of this note approves. **Built** marks a part
that an issue has added since. **Open** is left to the issue named beside it.
Facts were checked at ontology [`69f4feb0`][onto], library [`86cc2ac7`][lib] and
engine [`707105d9`][eng].

The base decision: the extension widens beyond rule inputs, as modules in this
repository, each with its own digest. Brick 1.5.0 with REC 4.0 and QUDT 3.3.0
stays the base. Terms use Brick first, and named classes where Brick falls
short. Tariff and billing terms stay out
([#37](https://github.com/jscott3201/open-control-ontology/issues/37)).

## 1. Which module holds a term?

**Settled: one test decides.** A term is in `core` when a library rule or
routine, or the point dictionary behind it, names it: as an input, as equipment
or as a derivation function. Every other term is in the module for its subject.
The test is about who reads the term, because the library and the engine's
binder read `core` and nothing else.

| Module | Holds | First reader |
| --- | --- | --- |
| `core` | Today's 51 classes, 16 derivation functions and 2 link properties | Library and engine binder |
| `operations` | Schedules, demand groups, fault cases, control programs, command claims | A host |
| `references` | Haystack addresses first, Modbus later, beside `ref:BACnetReference` | A host, exchange tools |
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

**What `operations` describes.** It carries facts about what a host runs, for
other tools to read. Free text and the names of people stay out of the graph.
Two of its vocabularies are settled:

- **Fault case states** are a small shared set of named individuals: open,
  acknowledged, re-test, closed, dismissed and snoozed. A host with a finer
  lifecycle maps its states onto them. States can be added later; removing one
  that sites have stored needs a migration. Whether a closed case was verified
  is a separate fact on the case, not a seventh state.
- **Claim levels** are the host's own. The module defines the class of a claim
  level, with its rank and an optional slot in a point's priority array. Each
  host publishes its levels as individuals of that class, in its own namespace.
  The order of levels is a site setting, so this repository names none.

**Built: fault cases and command claims**
([#43](https://github.com/jscott3201/open-control-ontology/issues/43),
[#44](https://github.com/jscott3201/open-control-ontology/issues/44)), in
`extensions/operations.ttl`. `oco:Fault_Case` and `oco:Command_Claim` are
subclasses of `rec:Event`, whose `rec:start` and `rec:end` they use. A case names
its rule by `oco:ruleBundleId` and by `oco:ruleRevision`, an
`oco:Content_Revision` that holds the content id and the engine version that
computed it, so that many cases share one revision; the control program
([#46](https://github.com/jscott3201/open-control-ontology/issues/46)) will link to
the same class. The six states are individuals of `oco:Fault_Case_State`. A
closed or dismissed case carries `rec:end` and the other four do not, and only a
closed case carries `oco:faultCaseClosureVerified`, exactly once. A claim's point
and value are REC's `rec:targetPoint` and `rec:value`; its holder is a
`rec:Agent`, its end is never after its `oco:claimExpiry`, and its outcome is one
of five individuals of `oco:Claim_Outcome`. `oco:Claim_Level` has
`oco:levelRank`, where a higher rank wins, and an optional `oco:levelPriority`,
its slot in the priority array that the device or the host keeps for a point,
where a lower number wins
([#60](https://github.com/jscott3201/open-control-ontology/issues/60)). Two
levels of one host never have the same rank or the same level priority. No
shape checks either rule: no term ties a level to its host, and a graph may hold
the levels of more than one. The term names start with the name of the class
they describe: `faultCase`, `claim`, `level` and `revision`, and `rule` for the
case's rule.

**A term can move.** When a library row needs an `operations` term, the term
moves to `core` in the next `core` release. It takes with it every module term
its declaration uses: parent, domain, range and individuals. Its IRI does not
change (§2). Both modules get a new version in the same release, and the one that
the term leaves records the move (§5). A term is declared in exactly one module
at any tag.

**Reuse before adding.** Read in the pinned `Brick.ttl`:

| Need | Start from | What is missing |
| --- | --- | --- |
| Schedule | `brick:Schedule_Temperature_Setpoint` is the only class with the word | A schedule class and the governing relation |
| Occupancy | `brick:Occupancy_Command`, `Occupancy_Status`, `Occupied_Mode_Status` | What the schedule says, as distinct from what the equipment is told |
| Measured demand | `brick:Demand_Sensor`, `Peak_Demand_Sensor`, `Demand_Setpoint` | Nothing for a measured value |
| Load shedding | `brick:Load_Shed_Command`, `_Status`, `_Setpoint`, `Curtailment_Override_Command` | Level, phase and exemption |
| Demand group | `brick:Automation_Collection`, whose definition invites subclasses; members by `rec:includes` | The subclass |
| Fault case | `rec:Event`, with `rec:start` and `rec:end`. `brick:Fault_Status` is a point, not a case. Not `rec:AlarmObject` or `rec:ServiceObject`: their shapes fix `rec:status` and `rec:severity` to short lists of strings | A case that names its rule, equipment and state |
| Command claim | `rec:ActuationEvent` is one message to a point; `rec:Agent` can be the holder | A claim that is held over time |
| Control program | No match by name in Brick or REC | The class |
| Field device | `brick:Controller` and its Modbus and BACnet subclasses, `brick:hosts` | Nothing |
| Point address | `ref:BACnetReference`, `ref:TimeseriesReference`, `ref:IFCReference` | Modbus and Haystack |
| Writable range | `brick:Limit`, `Min_Limit`, `Max_Limit`, which are points | A range that is not itself a point |
| Protective function | `brick:Freeze_Status`, `Low_Freeze_Protect_Temperature_Parameter` and others name single cases | A mark that covers them all |

**Class names.** The checker ties a name's ending to its Brick ancestor for
every `oco:` class: Sensor, Status, Setpoint, Command, Parameter, Alarm and
Limit. The rule stays. A scheduled occupancy input may not end in `_Status` or
`_Command`, and the class of fault case states is `oco:Fault_Case_State`.

## 2. Namespaces

**Settled: one namespace for building terms, a second for `binding`.**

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

**Settled: the redirect**
([#10](https://github.com/jscott3201/open-control-ontology/issues/10)) waits for
the module files. The prepared rule sends `brick` to `brick.ttl`, which holds
`core` only, so an `operations` IRI would resolve to a file that does not declare
it. Nothing is registered yet, so the rule can still change. The release
publishes one generated union of the `oco:` modules for readers, and the owner
submits the redirect once. Nobody pins the union. A host may use the IRIs before
they resolve, because they do not change.

**Built: the union file**
([#42](https://github.com/jscott3201/open-control-ontology/issues/42)).
`dist/open-control.nt` holds the distinct triples of every `oco:` module, headers
included, in the revision 1 serializer, with a SHA-256 sidecar. The namespace
decides which modules are in it, so `binding` is not. It is committed, and the
gate regenerates and compares it. The manifest (§3) does not list it, because
nobody pins it. Pages publishes:

| Address | Content | For |
| --- | --- | --- |
| `open-control.ttl` | The union. N-Triples is also Turtle, so it is a copy | The redirect |
| `brick.ttl` | The authored `core` Turtle, as today | People |
| `<module>.ttl` | The authored Turtle of each other module | People |

- **The redirect** sends `brick`, `operations`, `references` and `affordances` to the
  union, so that every `rdfs:isDefinedBy` link in an `oco:` module resolves. The
  rule prepared in #10 names `brick.ttl` and is written again for this.
- **`binding` is not in that submission**, because a redirect has to point at a
  file that exists. Its one line is added when `binding` is released.
- **Pages publishes the whole site from one tag.** It refuses a tag without the
  union, and one whose union is not the merge of its modules' files. Publishing
  `v0.1.0` again would otherwise remove the redirect's target.

## 3. Files, versions and digests

**Built** ([#40](https://github.com/jscott3201/open-control-ontology/issues/40),
and [#34](https://github.com/jscott3201/open-control-ontology/issues/34) for
`migration`). `alignments` stays empty until §7 is built.

| Module | Source | Consumer file |
| --- | --- | --- |
| `core` | `extensions/brick_extension_oco.ttl` (unchanged) | `dist/brick-extension.nt` (unchanged) |
| others | `extensions/<module>.ttl` | `dist/<module>.nt` |

Every module uses the revision 1 serializer: distinct triples, sorted by byte,
SHA-256 in a sidecar. A module's header imports the `core` ontology IRI, except
in `binding`, which does not extend `core`. As today, no tool of ours follows an
import. One that does will reach the union, which contains `core`.

**Each module has its own version.** This has to change first. Today:

- the [release steps][ci] set `core`'s `owl:versionInfo` to the tag's version;
- the checker compares that value with [a constant][version];
- [Pages][pages] refuses a tag whose version differs.

So every ontology release, even one that adds only a Modbus term, would change
the `core` digest. Instead, a tag `vX.Y.Z` releases the repository, and each
module's version follows its own triples. The gate compares every module with the
last release:

- **What is compared.** Every triple except the header's `owl:versionInfo`. If any
  differs, header text included, the version must be greater in SemVer order. If
  none differs, the version must be the same, so a pull request that takes a
  change back also takes the version back. A refusal names the expected version.
  A value that is not SemVer is refused.
- **The last release** is the highest release tag merged into `origin/main`,
  leaving out prereleases. `development` does not contain a release commit until
  it is synced, so the nearest tag behind `development` can be an older one. The
  gate fails when it finds no such tag.
- **A new module** starts at `0.1.0`. Removing a module is refused. `v0.1.0` has no
  manifest, so `core`'s version there is read from its consumer file.

There are no maintenance branches before 1.0. A fix to a module waits for the
next release, so a `core` change is not merged while such a fix is wanted.

**A release manifest joins them.** `dist/modules.json`, generated and checked
by the gate. `release` is the newest version heading in `CHANGELOG.md`, which the
release steps already write. Pages checks the tag against it, not against the
`core` header.

```json
{
  "revision": 1,
  "release": "0.2.0",
  "upstream_sha256": "dfb1581137c848adb44279575894de342746dbd76ecd87c9a37f189a56634af6",
  "modules": {
    "core": {
      "iri": "https://w3id.org/open-control/brick",
      "namespace": "https://w3id.org/open-control/brick#",
      "version": "0.1.0",
      "path": "dist/brick-extension.nt",
      "sha256": "7a210a0df063cc3592bd677dbee8e8ba16a061a5fd23c2e2b182d798b8933ee7",
      "migration": {
        "path": "dist/core.migration.json",
        "sha256": "<digest of that file>"
      }
    },
    "operations": {
      "iri": "https://w3id.org/open-control/operations",
      "namespace": "https://w3id.org/open-control/brick#",
      "version": "0.1.0",
      "path": "dist/operations.nt",
      "sha256": "<digest of that file>",
      "migration": {
        "path": "dist/operations.migration.json",
        "sha256": "<digest of that file>"
      }
    }
  },
  "alignments": {}
}
```

- `upstream_sha256` is the digest of `pins/upstream.json`. A host compares it for
  equality; the versions of Brick and QUDT are in that file.
- `migration` is the module's record (§5). It is outside the digest that a
  consumer pins.
- `alignments` lists the optional graphs of §7 by path, version and digest. Each
  has its own header and follows the same version rule.
- There is one `core` digest, in the `core` entry. The gate checks every module
  against the `core` of the same commit, so a second copy per module could only
  repeat it or be wrong.

**What to cite.** A graph that uses a module cites the module's ontology IRI and
its `owl:versionInfo`. Across release tags the version moves exactly when the
triples do, so the pair names one set of triples. Between releases, `development`
can change a module twice under one new version, so nobody pins an untagged
commit. The digest proves the triples. The release tag says where the file came
from; two releases can carry the same module version.

## 4. The pin rule

**Settled:** exact equality, with no ranges. **Proposed:** the rest.

1. **`core` reaches a host through the library.** A host does not pin `core`
   itself: it uses the digest in the library's pin record, which the engine's
   binder must also accept.
2. **A host pins the other modules at one ontology tag**, by path and digest
   from `dist/modules.json`. It does not mix tags. It may pin a subset, such as
   `operations` without `binding`, because no module depends on another (§5).
3. **The `core` digests must be equal.** A host refuses a tag whose `core` digest
   is not the one its library pin carries. It compares `upstream_sha256` with the
   library's `upstream_manifest_sha256` in the same way.
4. The `core` digest is in the manifest, not in a module's triples. A `core`
   release then leaves the digest of an untouched module alone. The host records
   the tag's `core` digest in its own lock, so that a later library pin is
   checked against it.

`binding` is outside rule 3, because it does not extend `core`. The library's
tools pin it directly.

**What this does and does not give a host.** While `core` stands still, a host
can take any new tag with no library or engine release. After `core` changes,
it cannot: every later tag extends the new `core`, so the host stays on the last
tag that matches until its library and engine pins advance. The engine binder
accepts one `core` digest, [compiled in][wire], so today that also takes an engine
release ([engine #1145](https://github.com/jscott3201/open-control-engine/issues/1145)
asks to make the index an input).

**`core` will change.** "Unchanged" in #38 means unchanged by this work and by
the other modules. The next `core` release carries the reworded derivation
functions ([#35](https://github.com/jscott3201/open-control-ontology/issues/35)),
scheduled occupancy and time to next occupancy, and the library and engine pins
advance once for all of them. Demand level joins if its names are settled by
then; it does not hold the release. Later `core` changes are batched the same way.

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
| Relation with the domain `brick:Equipment`, `brick:Entity` or `brick:Collection` | Accepted |
| Class under `brick:Entity` with a Brick tag and an `xsd:integer` rank | Accepted |
| Subclass of `ref:ExternalReference` or `rec:Event` | Refused under `core`'s rules: a parent must be a `brick:` class. A module's rules may list either; `operations` lists `rec:Event` |
| Datatype property with the domain `ref:ExternalReference` | Refused |
| Relation with the range `brick:Equipment`, `brick:Point` or `rec:Agent` | Refused under `core`'s rules; `operations` lists all three |
| Relation with the domain `rec:Space`, the deprecated `brick:Location`, or two domains | Refused |
| Named individual of an `oco:` class that is not `oco:DerivationFunction` | Refused |
| Class under `brick:Automation_Collection` or `brick:Entity` without a Brick tag | Refused |
| `xsd:unsignedByte` property | Refused: the datatype list is closed |
| Class with no parent | Refused |
| Term outside the `oco:` namespace | Refused |
| Shape with a blank node | Refused |
| `core` header with another version, or a header for a second ontology IRI | Refused |

So the schedule class can already be the range of a relation, which corrects the
review comment of 2026-12-19 on #36. Neither `rec:Space` nor the deprecated
`brick:Location` can be its domain. These probes ran the declaration checks only,
not Shifty or pySHACL.

**Built: rules per module, never for `core`**
([#41](https://github.com/jscott3201/open-control-ontology/issues/41)).
`binding`'s rule set comes with that module.

- **Parents, domains and ranges.** Each module lists the upstream classes it may
  extend or point at: `ref:ExternalReference` for `references`; named `rec:` and
  `brick:` classes for `operations`. Alias, retirement, cycle and disjointness
  checks still apply.
- **Individuals.** A module may declare named individuals of a class it declares
  itself. Each has a label and a definition, and the check that a value names a
  declared individual applies to them. The six fault case states need this. A
  host's claim levels do not: they stay in the host's files.
- **Tags.** The checker now requires Brick tags on every class, except one directly
  below `brick:Class` such as `oco:DerivationFunction`. Outside `core` they stay
  required below `brick:Point` and `brick:Equipment` and become optional elsewhere,
  because Brick has no tag for a case, a claim or a program. This changes the
  checker's class rules; `core` keeps today's.
- **Shapes.** A shape may target only what its own module declares: a class, by
  `sh:targetClass` or because the class is a shape itself, or a relation, by
  `sh:targetSubjectsOf` or `sh:targetObjectsOf`. Every other target is refused,
  so that loading a module never makes a graph invalid that does not use the
  module's terms.
- **Header.** Each module has one header, with its own IRI and version, and the
  import of §3.
- **`core` is loaded** when a module's declarations are checked, so that a module
  can use a `core` term as a parent, domain or range.
- **`binding` has its own rule set.** Its classes have no Brick parent and no
  tags. Labels, definitions, domains and ranges are required as everywhere.
- **Blank nodes and lists stay banned** in shipped files. `ref:BACnetReference`
  uses both. A new reference class uses property shapes with their own IRIs.
- **Validation.** The data for a module's passes is Brick, QUDT, `core` and that
  module. Each local class needs a conforming fixture, as now. Shifty is
  [not promoted](brick-extension.md), so both validators run on every module.

**Open, in #36's issue:** how the schedule relation covers spaces and equipment.
One relation with the domain `brick:Entity` is accepted today, but it would
type every governed `rec:Space` as a `brick:Entity`, which Brick does not say. The
other choice is one relation for each, with `rec:Space` as an allowed domain.

**Modules do not depend on each other.** Each extends `core` only, and `binding`
extends nothing. A module that needs a term from another is a sign that the term
belongs in `core` or that the two are one module.

**Built: migration records**
([#34](https://github.com/jscott3201/open-control-ontology/issues/34)). One
`dist/<module>.migration.json` per module, outside the pinned digest, with its
own checksum in the manifest. It tells a site that stores our IRIs what to change
when it advances its pin. The lead decided these rules on 2026-12-19:

- **A record belongs to a module version, not to a release.** It covers one step:
  `from` is the module's version in the release before the change, and `to` is its
  version now. A module that does not differ from the last release carries that
  release's record, byte for byte. Tagging a release therefore cannot make
  `development` fail. A module's first version has `from: null` and empty lists.
  So does `core` 0.1.0, because `v0.1.0` has no records.
- **It has four lists**, always present and sorted:

  | List | Entry | Meaning |
  | --- | --- | --- |
  | `renamed` | `from`, `to` | The same meaning under a new IRI, and the same kind of term. A program can replace the IRI |
  | `replaced` | `from`, `to` | Another term to use instead. Its meaning differs, so a person checks each use |
  | `moved` | `iri`, `to` (a module's name) | The same IRI, now declared by that module. No stored data changes |
  | `retired` | `iri` | No successor |

- **They cover every term that a module declares:** classes, relations and
  individuals. Shapes do not count, because a site's data does not name a shape.
- **The gate finds the removed terms** by comparing with the last release (§3)
  across all modules. Each needs exactly one entry, in the record of the module
  that it left, and any other entry is refused. The target of `renamed` and
  `replaced` must exist now: a term of a module, or a class of the pinned
  `Brick.ttl` that is neither retired nor an alias. A moved term must be declared
  by the module that the entry names. Added terms are not listed: they need no
  action.
- **A term keeps its kind.** The gate refuses a released IRI that is now another
  kind of term, in any module: the new term needs a new IRI.
- **An author writes the entries.** The write command sets `from`, `to` and the
  order, and leaves out the last release's entries when a new step starts. It
  refuses any other wrong entry instead of removing it. The
  [steps](../ci.md#migration-records) say how to write one.
- **Brick's own changes stay out.** `upstream_sha256` shows that the Brick pin
  moved, and `pins/upstream.json` at each tag names the Brick version. The
  [README](../../README.md#advance-your-pin) says how to follow Brick's own
  deprecations.

## 6. Moving the library's vocabulary into `binding`

**Settled:** the move comes after `operations`, `affordances` and the Haystack
references, because no host reads this vocabulary. The namespace is reserved now.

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

**Settled:** the library's SHACL file stays in the library, because it states the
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
  ship with a library release.
- **A shape BuildingMOTIF can load.** It [turns a shape into a template][motif]
  when the shape is both a `sh:NodeShape` and an `owl:Class`, and takes parameter
  names from `sh:name`. Generated templates carry both. This is from its
  documentation; no template has been loaded yet.
- A host may build its own proposals from every row, confirmed or not, when a
  person accepts each one. Those stay in the host, as templates for one site do.

## 8. Follow-up issues

The order of the modules is settled; the rest of the table is proposed. Each row
is one issue or more, cut once this note merges.

| # | Where | Issue | Needs |
| --- | --- | --- | --- |
| 1 | Ontology | The groundwork, with no new terms, in four pull requests: (a) module versions, `dist/modules.json`, Pages and the release steps; (b) rules, fixtures and qualification per module; (c) the union file; (d) migration records (#34). Built in #40, #41, #42 and #34 | This note |
| 2 | Ontology | `operations`, first part: fault case, schedule and the governing relation (#36), then command claim | 1a, 1b |
| 3 | Ontology | Submit the redirect (#10), by the owner | 1c and 2, released |
| 4 | Ontology | One `core` release: #35, scheduled occupancy, time to next occupancy | 1 and 2, released |
| 5 | Library and engine | Advance both `core` pins together | 4 |
| 6 | Ontology | `operations`, second part: control program, demand group and the other demand terms (#37) | 2 |
| 7 | Ontology | `affordances` | 1 |
| 8 | Ontology | `references` for Haystack, and the Haystack alignment graph | 1 |
| 9 | Ontology, then library | `binding` (§6) | 1 |
| 10 | Library | Equipment templates from confirmed rows | Confirmed dictionaries |

**Rows 1 and 2 are released before row 4 merges**, command claim included. That
release still carries today's `core`, so a host can take `operations` at once. If
the new `core` went out with it, §4 would make the host wait for the library and
engine pins. Nothing mechanical prevents that today, so rows 1 and 2 have this
acceptance check: `extensions/brick_extension_oco.ttl`, `dist/brick-extension.nt`
and its sidecar are byte-identical to `v0.1.0`, and the manifest's `core` digest
is the one in §3. Whatever is released after row 4 carries the new `core`.

**Row 1 also touches** the Pages contract in `tools/check/src/workflow/pages.rs`,
which mirrors the workflow and changes with it; the header check and its tests;
the gate's lists of tracked files and its qualification step; `checks/classes.ttl`
and the fixture trees; `docs/ci.md`; the README; and the revision 1 design.

Modbus references wait for a host that reads Modbus.

## 9. Decisions

All by the owner on 2026-12-19, recorded on #38.

| Question | Decision |
| --- | --- |
| What is in `core`? | A term a library rule, routine or dictionary names (§1) |
| Namespaces | One `oco:` namespace, and a separate one for `binding` (§2) |
| How closely must `core` match for a host? | Exactly (§4) |
| The w3id redirect | After the module files and the union file, submitted once (§2) |
| Which module first? | `operations`, then `affordances`, then Haystack `references` (§8) |
| Fault case states | A small shared set of six (§1) |
| Claim levels | A class here; each host names its own (§1) |
| The library's vocabulary | Moves last; its SHACL file stays in the library (§6) |

[onto]: https://github.com/jscott3201/open-control-ontology/tree/69f4feb0afba2a3eb02f8770b69559b767944542
[lib]: https://github.com/jscott3201/open-control-library/tree/86cc2ac70026b9238ac1c1bc148e842393d8ab84
[eng]: https://github.com/jscott3201/open-control-engine/tree/707105d97a377f7f99a5bb253816fb2c4bc07d16
[ci]: https://github.com/jscott3201/open-control-ontology/blob/69f4feb0afba2a3eb02f8770b69559b767944542/docs/ci.md#release
[version]: https://github.com/jscott3201/open-control-ontology/blob/69f4feb0afba2a3eb02f8770b69559b767944542/tools/check/src/bin/pins/extension.rs#L226
[pages]: https://github.com/jscott3201/open-control-ontology/blob/69f4feb0afba2a3eb02f8770b69559b767944542/.github/workflows/pages.yml
[wire]: https://github.com/jscott3201/open-control-engine/blob/707105d97a377f7f99a5bb253816fb2c4bc07d16/crates/leverage/oce-bind/src/wire.rs#L391
[registry]: https://github.com/jscott3201/open-control-engine/blob/707105d97a377f7f99a5bb253816fb2c4bc07d16/crates/leverage/oce-registry/src/index.rs#L219
[motif]: https://buildingmotif.readthedocs.io/en/latest/explanations/shapes-and-templates.html
