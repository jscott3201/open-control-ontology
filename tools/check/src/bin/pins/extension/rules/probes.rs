//! The probe table of docs/design/modules.md, section 5: one test row for each
//! row of the note, with the result for `core` and for a module.

use super::tests::{DECLARATION, TAG, Why, class, core, expect, individual, module, property};
use crate::extension::modules::{CORE, tests::ONE};
use crate::extension::synthetic::tree;
use crate::extension::tests::{SHIPPED, brick};
use crate::extension::{Mode, build, run};
use std::fs;

const NOTE: &str = include_str!("../../../../../../../docs/design/modules.md");

/// More Turtle, what `core` says and what the synthetic module says.
type Probe = (String, Why, Why);
const PARENT: Why = Some("expected a parent path to a declared Brick class");
const DOMAIN: Why = Some("expected a single declared domain class");
const RANGE: Why = Some("expected a declared range matching the property kind");
const BLANK: Why = Some("blank nodes are forbidden");

/// Each row of the note's table, with its probes.
fn probes() -> Vec<(&'static str, Vec<Probe>)> {
    let relation = |domain: &str, range: &str| property("Object", domain, range);
    let number = |domain: &str| property("Datatype", domain, "xsd:integer");
    let state = class("Probe", "brick:Entity", TAG);
    vec![
        (
            "Subclass of `brick:Automation_Collection`",
            vec![(
                class("Probe", "brick:Automation_Collection", TAG),
                None,
                None,
            )],
        ),
        (
            "`oco:` class under `brick:Entity`, and a relation with that class as its range",
            vec![(
                state.clone() + &relation("brick:Equipment", "oco:Probe"),
                None,
                None,
            )],
        ),
        (
            "Datatype property with a Brick domain",
            vec![(number("brick:Equipment"), None, None)],
        ),
        (
            "Property shape with its own IRI",
            vec![(
                "oco:Probe a sh:PropertyShape ; sh:path brick:hasTag ; skos:definition \"Definition\"@en ."
                    .into(),
                None,
                None,
            )],
        ),
        (
            "Relation with the domain `brick:Equipment`, `brick:Entity` or `brick:Collection`",
            ["brick:Equipment", "brick:Entity", "brick:Collection"]
                .map(|domain| (relation(domain, "brick:Class"), None, None))
                .into(),
        ),
        (
            "Class under `brick:Entity` with a Brick tag and an `xsd:integer` rank",
            vec![(state.clone() + &number("oco:Probe"), None, None)],
        ),
        (
            "Subclass of `ref:ExternalReference` or `rec:Event`",
            ["ref:ExternalReference", "rec:Event"]
                .map(|parent| (class("Probe", parent, TAG), PARENT, None))
                .into(),
        ),
        (
            "Datatype property with the domain `ref:ExternalReference`",
            vec![(number("ref:ExternalReference"), DOMAIN, None)],
        ),
        (
            "Relation with the range `brick:Equipment`, `brick:Point` or `rec:Agent`",
            ["brick:Equipment", "brick:Point", "rec:Agent"]
                .map(|range| (relation("brick:Equipment", range), RANGE, None))
                .into(),
        ),
        (
            "Relation with the domain `rec:Space`, the deprecated `brick:Location`, or two domains",
            vec![
                (
                    relation("rec:Space", "brick:Class"),
                    DOMAIN,
                    Some("domain https://w3id.org/rec#Space is no class of this module"),
                ),
                (
                    relation("brick:Location", "brick:Class"),
                    DOMAIN,
                    Some("domain https://brickschema.org/schema/Brick#Location is no class"),
                ),
                (
                    relation("brick:Equipment, brick:Entity", "brick:Class"),
                    DOMAIN,
                    DOMAIN,
                ),
            ],
        ),
        (
            "Named individual of an `oco:` class that is not `oco:DerivationFunction`",
            vec![(
                state.clone() + &individual("probe", "oco:Probe"),
                Some("expected a named individual of the declared oco:DerivationFunction class"),
                None,
            )],
        ),
        (
            "Class under `brick:Automation_Collection` or `brick:Entity` without a Brick tag",
            ["brick:Automation_Collection", "brick:Entity"]
                .map(|parent| {
                    (
                        class("Probe", parent, ""),
                        Some("expected one or more brick:hasAssociatedTag links"),
                        None,
                    )
                })
                .into(),
        ),
        (
            "`xsd:unsignedByte` property",
            vec![(
                property("Datatype", "brick:Equipment", "xsd:unsignedByte"),
                RANGE,
                RANGE,
            )],
        ),
        (
            "Class with no parent",
            vec![(
                state.replace("rdfs:subClassOf brick:Entity ;", ""),
                PARENT,
                PARENT,
            )],
        ),
        (
            "Term outside the `oco:` namespace",
            vec![
                (
                    state.replace("oco:Probe", "<urn:probe>"),
                    DECLARATION,
                    DECLARATION,
                ),
                (
                    state.replace("oco:Probe", "<https://w3id.org/open-control/binding#Probe>"),
                    DECLARATION,
                    DECLARATION,
                ),
            ],
        ),
        (
            "Shape with a blank node",
            vec![(
                "oco:Probe a sh:NodeShape ; sh:property [ sh:path brick:hasTag ] .".into(),
                BLANK,
                BLANK,
            )],
        ),
        (
            "`core` header with another version, or a header for a second ontology IRI",
            vec![
                (
                    "<https://w3id.org/open-control/brick> a owl:Ontology ; owl:versionInfo \"0.2.0\" ."
                        .into(),
                    Some("expected one plain owl:versionInfo"),
                    DECLARATION,
                ),
                (
                    "<https://w3id.org/open-control/second> a owl:Ontology ; owl:versionInfo \"0.1.0\" ."
                        .into(),
                    DECLARATION,
                    DECLARATION,
                ),
            ],
        ),
    ]
}

#[test]
fn each_probe_of_the_note_has_its_result() {
    let table = NOTE.split_once("| Probe | Result |\n| --- | --- |\n");
    let rows = table.unwrap().1.lines().map_while(|line| {
        let (probe, result) = line.strip_prefix("| ")?.split_once(" | ")?;
        Some((probe, result.starts_with("Accepted")))
    });
    let probes = probes();
    let tested = probes.iter().map(|(row, cases)| {
        let accepted = cases.iter().all(|(_, why, _)| why.is_none());
        (*row, accepted)
    });
    assert_eq!(rows.collect::<Vec<_>>(), tested.collect::<Vec<_>>());
    for (body, in_core, in_module) in probes.iter().flat_map(|(_, cases)| cases) {
        expect(core(body), *in_core, body);
        expect(module(body), *in_module, body);
    }
}

/// The first probe of the table's last row, by itself. Since #40 the version
/// rule refuses it and not the header, because a change may raise the version.
#[test]
fn another_version_of_the_same_core_is_refused_by_the_version_rule() {
    let repo = tree();
    let (before, rest) = SHIPPED.split_once("owl:versionInfo \"").unwrap();
    let (_, after) = rest.split_once('"').unwrap();
    let changed = format!("{before}owl:versionInfo \"99.0.0\"{after}");
    build(vec![(&CORE, changed.clone().into_bytes())], brick()).unwrap();
    fs::write(repo.root.join(CORE.source), changed).unwrap();
    expect(
        run(&repo.root, brick(), Mode::Check, ONE),
        Some("module core: same triples as v1.2.3: expected owl:versionInfo "),
        "core 99.0.0",
    );
}
