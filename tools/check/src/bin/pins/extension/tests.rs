//! Exercise the full parser and lints. Only synthetic edge cases use a miniature Brick.

use super::modules::CORE;
use super::*;
use std::sync::OnceLock;

const PREFIXES: &str = r#"
@prefix oco: <https://w3id.org/open-control/brick#> .
@prefix brick: <https://brickschema.org/schema/Brick#> .
@prefix tag: <https://brickschema.org/schema/BrickTag#> .
@prefix owl: <http://www.w3.org/2002/07/owl#> .
@prefix sh: <http://www.w3.org/ns/shacl#> .
@prefix skos: <http://www.w3.org/2004/02/skos/core#> .
@prefix rdf: <http://www.w3.org/1999/02/22-rdf-syntax-ns#> .
@prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .
@prefix xsd: <http://www.w3.org/2001/XMLSchema#> .
@prefix dc: <http://purl.org/dc/terms/> .
"#;

const HEADER: &str = r#"
<https://w3id.org/open-control/brick> a owl:Ontology ;
 owl:imports <https://brickschema.org/schema/1.5/Brick> ;
 owl:versionInfo "0.1.0" ; rdfs:label "Test"@en ;
 dc:creator "Creator" ; dc:description "Fixture"@en ;
 dc:license <https://spdx.org/licenses/MIT.html>, <https://spdx.org/licenses/Apache-2.0.html> .
"#;

pub(crate) fn header_fixture() -> String {
    format!("{PREFIXES}{HEADER}")
}

pub(crate) fn brick() -> &'static Brick {
    static VERIFIED: OnceLock<Brick> = OnceLock::new();
    VERIFIED.get_or_init(|| {
        super::super::verify(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .as_path(),
        )
        .unwrap()
        .brick
    })
}

fn build(source: &[u8], brick: &Brick) -> Result<Vec<u8>, Error> {
    match super::build(vec![(&CORE, source.to_vec())], brick) {
        Ok(built) => Ok(built[0].document.bytes.clone()),
        Err(Error::In(_, error)) => Err(*error),
        Err(error) => Err(error),
    }
}

/// `core` alone, as the hierarchy and term rules see it.
fn scope<'a>(own: &'a Graph, brick: &'a Brick) -> Scope<'a> {
    Scope {
        module: &CORE,
        own,
        imported: None,
        brick,
    }
}

fn check(body: &str) -> Result<Vec<u8>, Error> {
    build(format!("{PREFIXES}{HEADER}{body}").as_bytes(), brick())
}

fn reject(body: &str, why: Lint) {
    match check(body) {
        Err(Error::Lint(_, actual)) => assert_eq!(actual, why),
        other => panic!("expected {why:?}, got {other:?}"),
    }
}

pub(crate) fn class(name: &str, parent: &str) -> String {
    format!(
        r#"oco:{name} a owl:Class, sh:NodeShape ; rdfs:label "Label"@en ;
        skos:definition "Definition"@en ; brick:hasAssociatedTag tag:Point ;
        rdfs:subClassOf {parent} .
    "#
    )
}

pub(crate) fn measured() -> String {
    class("Sample_Status", "brick:Overridden_Status")
}

#[test]
fn header_alone_round_trips_without_prefix_dependencies() {
    let bytes = check("").unwrap();
    assert_eq!(bytes.split_inclusive(|b| *b == b'\n').count(), 8);
    assert_eq!(build(&bytes, brick()).unwrap(), bytes);
}

#[test]
fn byte_golden_sorts_escaped_utf8_lines_and_deduplicates() {
    let a = r#"<urn:s> <urn:p> "é\n\"test\"" ."#;
    let b = r#"<urn:s> <urn:p> "Z" ."#;
    let c = r#"<urn:s> <urn:p> "Hello"@en-US ."#;
    let d = r#"<urn:s> <urn:p> "42"^^<http://www.w3.org/2001/XMLSchema#integer> ."#;
    let expected = format!("{d}\n<urn:s> <urn:p> \"Hello\"@en-us .\n{b}\n{a}\n");
    for input in [
        format!("{a}\n{b}\n{a}\n{c}\n{d}"),
        format!("{d}\n{c}\n{b}\n{a}"),
    ] {
        assert_eq!(parse(input.as_bytes()).unwrap().1, expected.as_bytes());
    }
    let body = measured();
    assert_eq!(
        check(&body).unwrap(),
        check(&format!("{body}{body}")).unwrap()
    );
}

#[test]
fn missing_ontology() {
    assert!(matches!(
        build(PREFIXES.as_bytes(), brick()),
        Err(Error::Header("missing ontology"))
    ));
}

#[test]
fn core_imports_exactly_brick_1_5() {
    for import in [
        "<urn:other>",
        "<https://brickschema.org/schema/1.5/Brick>, <urn:other>",
    ] {
        let input = format!("{PREFIXES}{HEADER}")
            .replace("<https://brickschema.org/schema/1.5/Brick>", import);
        let error = build(input.as_bytes(), brick()).unwrap_err().to_string();
        assert!(error.contains("owl:imports, https://brickschema.org/schema/1.5/Brick"));
    }
}

macro_rules! header_case {
    ($test:ident,$from:literal,$to:literal,$reason:literal) => {
        #[test]
        fn $test() {
            let input = format!("{PREFIXES}{}", HEADER.replace($from, $to));
            let found = build(input.as_bytes(), brick());
            assert!(matches!(found, Err(Error::Header($reason))), "{found:?}");
        }
    };
}
header_case!(
    wrong_ontology_type,
    "owl:Ontology",
    "owl:Class",
    "owl:Ontology"
);
header_case!(wrong_licence, "MIT.html", "other", "MIT OR Apache-2.0");
header_case!(missing_creator, "dc:creator \"Creator\" ;", "", "metadata");
header_case!(
    missing_version,
    "owl:versionInfo \"0.1.0\" ;",
    "",
    "expected one plain owl:versionInfo"
);
header_case!(
    two_versions,
    "\"0.1.0\"",
    "\"0.1.0\", \"0.2.0\"",
    "expected one plain owl:versionInfo"
);
header_case!(
    tagged_version,
    "\"0.1.0\"",
    "\"0.1.0\"@en",
    "expected one plain owl:versionInfo"
);
header_case!(tagged_creator, "\"Creator\"", "\"Creator\"@en", "metadata");
header_case!(
    typed_version,
    "\"0.1.0\"",
    "\"0.1.0\"^^xsd:anyURI",
    "expected one plain owl:versionInfo"
);
header_case!(
    typed_creator,
    "\"Creator\"",
    "\"Creator\"^^xsd:anyURI",
    "metadata"
);

#[test]
fn base_directives_including_trailing_and_mixed_case() {
    for text in [
        "@base <https://example.org/> .",
        "BASE <urn:base>",
        "BaSe <urn:base>",
    ] {
        assert!(matches!(check(text), Err(Error::Base)));
    }
    check("# @base <urn:test> .\noco:Shape a sh:NodeShape ; sh:message \"BASE\" .").unwrap();
}

#[test]
fn relative_iris_are_syntax_errors() {
    for body in [
        "<relative> a owl:Class .",
        "@prefix x: <relative/> .",
        "oco:S a sh:NodeShape ; sh:path <x> .",
    ] {
        assert!(matches!(check(body), Err(Error::Syntax(_))));
    }
}

#[test]
fn blank_subject_and_object() {
    for body in ["_:s a sh:NodeShape .", "oco:S sh:property [] ."] {
        assert!(matches!(check(body), Err(Error::Blank)));
    }
}

#[test]
fn list_constraints_and_rules_are_forbidden_even_with_named_objects() {
    for predicate in [
        "or",
        "and",
        "in",
        "xone",
        "languageIn",
        "alternativePath",
        "ignoredProperties",
        "rule",
    ] {
        let body = format!("oco:S a sh:NodeShape ; sh:{predicate} oco:S .");
        assert!(
            matches!(check(&body),Err(Error::Forbidden(p)) if p==format!("http://www.w3.org/ns/shacl#{predicate}"))
        );
    }
    for p in ["first", "rest"] {
        assert!(matches!(
            check(&format!("oco:S rdf:{p} rdf:nil .")),
            Err(Error::Forbidden(_))
        ));
    }
}

#[test]
fn list_path_rejected_but_simple_path_allowed() {
    for path in ["()", "(brick:hasTag brick:hasTag)"] {
        assert!(matches!(
            check(&format!("oco:S a sh:PropertyShape ; sh:path {path} .")),
            Err(Error::Forbidden(_))
        ));
    }
    check("oco:S a sh:PropertyShape ; sh:path brick:hasTag .").unwrap();
}

#[test]
fn expanded_output_is_bounded_even_with_repeated_triples() {
    let input = format!(
        "@prefix x: <urn:{}> .\n{}",
        "a".repeat(8192),
        "x:s x:p x:o .\n".repeat(400)
    );
    assert!(matches!(parse(input.as_bytes()), Err(Error::Limit)));
}

macro_rules! mutate {
    ($test:ident,$fixture:expr,$from:literal,$to:literal,$why:ident) => {
        #[test]
        fn $test() {
            reject(&$fixture.replacen($from, $to, 1), Lint::$why);
        }
    };
}
mutate!(
    missing_class_type,
    measured(),
    "owl:Class, ",
    "",
    Declaration
);
mutate!(
    missing_shape_type,
    measured(),
    ", sh:NodeShape",
    "",
    Declaration
);
mutate!(
    missing_label,
    measured(),
    "rdfs:label \"Label\"@en ;",
    "",
    Label
);
mutate!(blank_label, measured(), "Label", "  ", Label);
mutate!(foreign_label, measured(), "@en", "@fr", Label);
mutate!(
    missing_definition,
    measured(),
    "skos:definition \"Definition\"@en ;",
    "",
    Definition
);
mutate!(blank_definition, measured(), "Definition", " ", Definition);
mutate!(
    foreign_definition,
    measured(),
    "\"Definition\"@en",
    "\"Definition\"@fr",
    Definition
);
mutate!(
    missing_tag,
    measured(),
    "brick:hasAssociatedTag tag:Point ;",
    "",
    Tag
);
mutate!(
    unknown_tag,
    measured(),
    "tag:Point",
    "tag:Point, tag:Missing",
    Tag
);
mutate!(
    missing_parent,
    measured(),
    ";\n        rdfs:subClassOf brick:Overridden_Status",
    "",
    Parent
);
mutate!(
    unknown_parent,
    measured(),
    "brick:Overridden_Status",
    "brick:Missing",
    Parent
);
mutate!(
    second_parent_unknown,
    measured(),
    "brick:Overridden_Status",
    "brick:Status, oco:Missing",
    Parent
);
mutate!(
    deprecated_parent,
    measured(),
    "brick:Overridden_Status",
    "brick:Acceleration_Time",
    Deprecated
);
mutate!(
    alias_parent,
    measured(),
    "brick:Overridden_Status",
    "brick:Discharge_Air_Temperature_Sensor",
    Alias
);
mutate!(
    inherited_disjointness,
    measured(),
    "brick:Overridden_Status",
    "brick:Overridden_Status, brick:Sensor",
    Disjoint
);
mutate!(
    wrong_point_kind,
    measured(),
    "Sample_Status",
    "Sample_Sensor",
    Suffix
);
mutate!(
    missing_point_kind,
    measured(),
    "Sample_Status",
    "Sample",
    Suffix
);
mutate!(
    lowercase_word,
    measured(),
    "Sample_Status",
    "sample_Status",
    Name
);
mutate!(
    double_separator,
    measured(),
    "Sample_Status",
    "Sample__Status",
    Name
);
mutate!(
    live_name_collision,
    measured(),
    "Sample_Status",
    "Overridden_Status",
    Collision
);
mutate!(
    alias_collision,
    measured(),
    "Sample_Status",
    "Discharge_Air_Temperature_Sensor",
    Collision
);
mutate!(
    retired_collision,
    measured(),
    "Sample_Status",
    "Acceleration_Time",
    Collision
);
mutate!(
    external_declaration,
    measured(),
    "oco:Sample_Status",
    "<urn:external>",
    Declaration
);

#[test]
fn name_byte_boundary() {
    check(&class(&"X".repeat(64), "brick:Equipment")).unwrap();
    reject(&class(&"X".repeat(65), "brick:Equipment"), Lint::Length);
}

#[test]
fn indirect_point_and_cycle() {
    check(&(measured() + &class("Child_Status", "oco:Sample_Status"))).unwrap();
    reject(
        &(measured() + &class("Child", "oco:Sample_Status")),
        Lint::Suffix,
    );
    reject(
        &(class("First", "oco:Second") + &class("Second", "oco:First, brick:Equipment")),
        Lint::Cycle,
    );
}

fn fixture_brick(body: &str) -> Brick {
    let mut b = Brick::default();
    for t in TurtleParser::new().for_slice(format!("{PREFIXES}{body}").as_bytes()) {
        b.index(t.unwrap());
    }
    b
}

#[test]
fn deprecation_link_alone_retires_a_class() {
    let b = fixture_brick("brick:Old a owl:Class ; brick:deprecation [] .");
    assert_eq!(b.live(iri!(brick, "Old")), Err(Lint::Deprecated));
}

#[test]
fn reviewed_edges_need_live_endpoints_and_new_information() {
    let a = iri!(brick, "A");
    let b = iri!(brick, "B");
    let edge = parse(format!("{PREFIXES}brick:A rdfs:subClassOf brick:B .").as_bytes())
        .unwrap()
        .0;
    let verify = |extra: &str| {
        let base = fixture_brick(&format!(
            "brick:A a owl:Class . brick:B a owl:Class . {extra}"
        ));
        hierarchy::check(&scope(&edge, &base), &[(a, b)])
    };
    verify("").unwrap();
    verify("brick:A owl:equivalentClass brick:A_Alias .").unwrap();
    assert!(matches!(
        verify(
            "brick:A owl:equivalentClass brick:A_Alias . brick:A_Alias rdfs:subClassOf brick:B ."
        ),
        Err(Error::Lint(_, Lint::RedundantEdge))
    ));
    assert!(matches!(
        verify("brick:B owl:deprecated true ."),
        Err(Error::Lint(_, Lint::Deprecated))
    ));
    assert!(matches!(
        verify("brick:A rdfs:subClassOf brick:B ."),
        Err(Error::Lint(_, Lint::RedundantEdge))
    ));
    assert!(matches!(
        verify("brick:B rdfs:subClassOf brick:A ."),
        Err(Error::Lint(_, Lint::Cycle))
    ));
    assert!(matches!(
        verify("brick:A owl:equivalentClass brick:C . brick:C owl:disjointWith brick:B ."),
        Err(Error::Lint(_, Lint::Disjoint))
    ));
    assert!(matches!(
        verify("[] a owl:AllDisjointClasses ; owl:members (brick:A brick:B) ."),
        Err(Error::Lint(_, Lint::Disjoint))
    ));
    reject(
        "brick:Chilled_Water_Valve rdfs:subClassOf brick:Cooling_Valve .",
        Lint::UnreviewedEdge,
    );
}

pub(crate) const PROPERTY: &str = r#"
oco:limit a owl:DatatypeProperty ; rdfs:domain brick:Status ; rdfs:range xsd:integer ;
    rdfs:label "Limit"@en ; skos:definition "Limit value"@en .
"#;
mutate!(property_label, PROPERTY, "Limit\"@en", "Limit\"@fr", Label);
mutate!(
    property_definition,
    PROPERTY,
    "Limit value",
    " ",
    Definition
);
mutate!(
    unknown_domain,
    PROPERTY,
    "brick:Status",
    "brick:Missing",
    Domain
);
mutate!(
    wrong_datatype_range,
    PROPERTY,
    "xsd:integer",
    "brick:Status",
    Range
);
mutate!(
    unknown_datatype,
    PROPERTY,
    "xsd:integer",
    "xsd:unknown",
    Range
);
mutate!(
    wrong_object_range,
    PROPERTY,
    "owl:DatatypeProperty",
    "owl:ObjectProperty",
    Range
);
mutate!(
    conflicting_roles,
    PROPERTY,
    "owl:DatatypeProperty",
    "owl:DatatypeProperty, owl:ObjectProperty",
    ConflictingTypes
);

#[test]
fn typed_property_values_and_dangling_links() {
    let source = measured() + PROPERTY;
    reject(
        &(source.replace("domain brick:Status", "domain brick:Equipment")
            + "oco:Sample_Status oco:limit 3 ."),
        Lint::Domain,
    );
    check(&(source.clone() + "oco:Sample_Status oco:limit 3 .")).unwrap();
    reject(
        &(source + "oco:Sample_Status oco:limit \"3\" ."),
        Lint::Value,
    );
    reject(
        &(measured() + "oco:Sample_Status oco:missing 3 ."),
        Lint::Dangling,
    );
    reject(
        "oco:S a sh:NodeShape ; sh:property oco:Unknown .",
        Lint::Dangling,
    );
}

pub(crate) const SHIPPED: &str =
    include_str!("../../../../../../extensions/brick_extension_oco.ttl");
const DERIVED: &str = include_str!("../../../../../../tests/declarations/derived.ttl");

#[test]
fn retirement_before_type_cannot_reintroduce_a_measurement() {
    let mut b = fixture_brick(
        "brick:Old brick:deprecation [] ; a brick:Substance .
         brick:Live owl:deprecated false ; a brick:Substance .",
    );
    assert_eq!(b.substances, BTreeSet::from([iri!(brick, "Live").into()]));
    let quantities = br#"@prefix qudt: <http://qudt.org/schema/qudt/> .
        <urn:old> qudt:deprecated "1"^^<http://www.w3.org/2001/XMLSchema#boolean> ; a qudt:QuantityKind .
        <urn:live> qudt:deprecated false ; a qudt:QuantityKind ."#;
    for t in TurtleParser::new().for_slice(quantities) {
        b.index_quantity(t.unwrap());
    }
    assert_eq!(b.quantities, BTreeSet::from(["urn:live".into()]));
}

#[test]
fn class_measurements_require_typed_objects_from_the_correct_pin() {
    let sensor = class("Sample_Sensor", "brick:Sensor");
    let ratio = "<http://qudt.org/vocab/quantitykind/DimensionlessRatio>";
    check(&format!("{sensor} oco:Sample_Sensor brick:hasQuantity {ratio} ; brick:hasSubstance brick:Refrigerant .")).unwrap();
    for link in [
        "brick:hasQuantity <http://qudt.org/vocab/quantitykind/UnlistedTestQuantity>",
        "brick:hasQuantity <http://qudt.org/vocab/quantitykind/ComplexPower>",
        "brick:hasQuantity <http://qudt.org/vocab/unit/PERCENT>",
        "brick:hasQuantity \"DimensionlessRatio\"",
        "brick:hasSubstance brick:Water, brick:Sensor",
        "brick:hasSubstance brick:Discharge_Water",
        "brick:hasSubstance \"Refrigerant\"",
    ] {
        let predicate = if link.starts_with("brick:hasQuantity") {
            iri!(brick, "hasQuantity")
        } else {
            iri!(brick, "hasSubstance")
        };
        reject(
            &format!("{sensor} oco:Sample_Sensor {link} ."),
            Lint::Measurement(predicate.into()),
        );
    }
    for link in [
        format!("brick:hasQuantity {ratio}"),
        "brick:hasSubstance brick:Water".into(),
    ] {
        reject(
            &format!("oco:Example a sh:NodeShape ; {link} ."),
            Lint::Declaration,
        );
    }
}

#[test]
fn class_predicates_have_no_domain_or_range() {
    let (graph, _) = parse(SHIPPED.as_bytes()).unwrap();
    let predicates: BTreeSet<_> = graph
        .values()
        .filter(|n| n.is(iri!(owl, "Class")))
        .flat_map(|n| n.0.keys().map(String::as_str))
        .collect();
    for p in [iri!(oco, "inputClass"), iri!(oco, "derivationFunction")] {
        assert!(predicates.contains(p));
    }
    for p in &predicates {
        if let Some(n) = graph.get(*p) {
            assert!(!n.0.contains_key(iri!(rdfs, "domain")), "{p}");
            assert!(!n.0.contains_key(iri!(rdfs, "range")), "{p}");
        }
    }
    let pinned = include_bytes!("../../../../../../third_party/Brick.ttl");
    for triple in TurtleParser::new().for_slice(pinned) {
        let t = triple.unwrap();
        if let NamedOrBlankNode::NamedNode(s) = &t.subject
            && predicates.contains(s.as_str())
        {
            assert!(
                !matches!(
                    t.predicate.as_str(),
                    iri!(rdfs, "domain") | iri!(rdfs, "range")
                ),
                "{t}"
            );
        }
    }
}

#[test]
fn check_four_against_shipped_registry() {
    let source = SHIPPED;
    let fixture = DERIVED;
    let valid = format!("{source}\n{fixture}");
    build(valid.as_bytes(), brick()).unwrap();

    for (from, to, expected) in [
        (
            "oco:inputClass brick:Temperature_Sensor, oco:SoftwareSignal ;",
            "",
            Lint::Inputs,
        ),
        (
            "oco:derivationFunction oco:MaximumValue",
            "oco:derivationFunction oco:DerivedAggregate",
            Lint::Function,
        ),
        (
            "oco:derivationFunction oco:MaximumValue",
            "",
            Lint::Function,
        ),
        (
            "oco:derivationFunction oco:MaximumValue",
            "oco:derivationFunction oco:MaximumValue, oco:ActiveMemberCount",
            Lint::Function,
        ),
        (
            "brick:Temperature_Sensor",
            "oco:ActiveMemberCount",
            Lint::Inputs,
        ),
        (
            "oco:MaximumValue",
            "oco:UntypedFunction . oco:UntypedFunction a owl:NamedIndividual",
            Lint::FunctionType,
        ),
        (
            "oco:Fixture_Maximum",
            "oco:Fixture_Maximum_Sensor",
            Lint::Suffix,
        ),
    ] {
        let invalid = format!("{source}\n{}", fixture.replace(from, to));
        assert!(
            matches!(build(invalid.as_bytes(), brick()), Err(Error::Lint(_, actual)) if actual == expected),
            "{from}: expected {expected:?}"
        );
    }
}

#[test]
fn class_links_require_strict_derived_descendants() {
    for (subject, link) in [
        ("SoftwareSignal", "oco:inputClass brick:Temperature_Sensor"),
        ("DerivedSignal", "oco:derivationFunction oco:MaximumValue"),
    ] {
        let source = format!("{SHIPPED}\noco:{subject} {link} .");
        assert!(
            matches!(build(source.as_bytes(), brick()), Err(Error::Lint(s, Lint::LinkSubject)) if s == format!("{}{subject}", iri!(oco, "")))
        );
    }
}

#[test]
fn registry_members_require_both_metadata_fields() {
    for (field, expected) in [(LABEL, Lint::Label), (DEFINITION, Lint::Definition)] {
        let (mut graph, _) = parse(SHIPPED.as_bytes()).unwrap();
        let member = iri!(oco, "MaximumValue");
        graph.get_mut(member).unwrap().0.remove(field);
        assert!(
            matches!(terms::validate(&scope(&graph, brick())), Err(Error::Lint(s, actual)) if s == member && actual == expected)
        );
    }
}

#[test]
fn only_registry_classes_can_omit_tags() {
    let untagged =
        |parent: &str| class("Example", parent).replace("brick:hasAssociatedTag tag:Point ;", "");
    check(&untagged("brick:Class")).unwrap();
    for parent in ["brick:Point", "brick:Equipment", "brick:Sensor"] {
        reject(&untagged(&format!("brick:Class, {parent}")), Lint::Tag);
    }
    reject(
        &(class("SoftwareSignal", "brick:Point") + &untagged("brick:Class, oco:SoftwareSignal")),
        Lint::Tag,
    );
    reject(&untagged("brick:Equipment"), Lint::Tag);
    reject(&untagged("brick:Measurable"), Lint::Tag);
    reject(&untagged("brick:Collection"), Lint::Tag);
    reject(&untagged("brick:Entity"), Lint::Tag);
    reject(
        &(class("SoftwareSignal", "brick:Point") + &untagged("oco:SoftwareSignal")),
        Lint::Tag,
    );
    reject(
        &class("Example", "brick:Class").replace("tag:Point", "tag:Unknown"),
        Lint::Tag,
    );
}

#[test]
fn class_links_reject_instance_axioms_and_missing_types() {
    for link in ["oco:inputClass", "oco:derivationFunction"] {
        for axiom in ["rdfs:domain oco:DerivedSignal", "rdfs:range brick:Class"] {
            reject(
                &(derived() + &format!("{link} {axiom} .")),
                Lint::LinkDeclaration,
            );
        }
    }
    reject(
        &derived().replace("owl:AsymmetricProperty, ", ""),
        Lint::LinkDeclaration,
    );
}

fn derived() -> String {
    class("SoftwareSignal", "brick:Point")
        + &class("DerivedSignal", "oco:SoftwareSignal")
        + &class("DerivedAggregate", "oco:DerivedSignal")
        + &class("Expected_Pump_Power", "oco:DerivedAggregate")
        + &class("DerivationFunction", "brick:Class")
        + r#"
    oco:inputClass a owl:AsymmetricProperty, owl:IrreflexiveProperty, owl:ObjectProperty, brick:Relationship ;
        rdfs:label "Input"@en ; skos:definition "Source class"@en .
    oco:derivationFunction a owl:AsymmetricProperty, owl:IrreflexiveProperty, owl:ObjectProperty, brick:Relationship ;
        rdfs:label "Function"@en ; skos:definition "Calculation"@en .
    oco:mean a owl:NamedIndividual, oco:DerivationFunction ;
        rdfs:label "Mean"@en ; skos:definition "Average"@en .
    oco:Expected_Pump_Power oco:inputClass brick:Sensor ; oco:derivationFunction oco:mean .
    "#
}

#[test]
fn derived_names_and_non_point_classes_need_no_suffix() {
    check(&derived()).unwrap();
    check(&class("Sample_Equipment", "brick:Equipment")).unwrap();
}
mutate!(
    software_parent,
    derived(),
    "rdfs:subClassOf brick:Point",
    "rdfs:subClassOf brick:Equipment",
    SignalParent
);
mutate!(
    derived_parent,
    derived(),
    "rdfs:subClassOf oco:SoftwareSignal",
    "rdfs:subClassOf brick:Point",
    SignalParent
);
mutate!(
    aggregate_parent,
    derived(),
    "rdfs:subClassOf oco:DerivedSignal",
    "rdfs:subClassOf brick:Point",
    SignalParent
);
mutate!(
    missing_inputs,
    derived(),
    "oco:inputClass brick:Sensor ;",
    "",
    Inputs
);
mutate!(
    unknown_input,
    derived(),
    "brick:Sensor",
    "brick:Unknown",
    Inputs
);
mutate!(
    missing_function,
    derived(),
    "; oco:derivationFunction oco:mean",
    "",
    Function
);
mutate!(
    unknown_function,
    derived(),
    "oco:derivationFunction oco:mean",
    "oco:derivationFunction oco:missing",
    Function
);
mutate!(
    multiple_functions,
    derived(),
    "oco:derivationFunction oco:mean",
    r#"oco:derivationFunction oco:mean, oco:other .
    oco:other a owl:NamedIndividual, oco:DerivationFunction ;
        rdfs:label "Other"@en ; skos:definition "Another calculation"@en"#,
    Function
);
mutate!(
    unnamed_function,
    derived(),
    "owl:NamedIndividual, ",
    "",
    FunctionType
);
mutate!(
    untyped_function,
    derived(),
    ", oco:DerivationFunction",
    "",
    FunctionType
);
mutate!(
    function_label,
    derived(),
    "\"Mean\"@en",
    "\"Mean\"@fr",
    Label
);
mutate!(function_definition, derived(), "Average", " ", Definition);
mutate!(
    object_literal,
    derived(),
    "oco:inputClass brick:Sensor",
    "oco:inputClass \"Sensor\"",
    Inputs
);

#[test]
fn generic_point_does_not_prove_a_kind() {
    reject(&class("Bogus_Status", "brick:Point"), Lint::Suffix);
    reject(&class("Bogus_Status", "brick:Equipment"), Lint::Suffix);
}

#[test]
fn limit_needs_a_limit_ancestor() {
    check(&class("Sample_Limit", "brick:Limit")).unwrap();
    reject(&class("Sample_Limit", "brick:Parameter"), Lint::Suffix);
}

#[test]
fn software_signals_cannot_use_measured_suffixes() {
    for suffix in [
        "Sensor",
        "Status",
        "Setpoint",
        "Command",
        "Parameter",
        "Alarm",
        "Limit",
    ] {
        reject(
            &(class("SoftwareSignal", "brick:Point")
                + &class(&format!("Foo_{suffix}"), "oco:SoftwareSignal")),
            Lint::Suffix,
        );
    }
}

#[test]
fn valid_derivation_links_do_not_permit_a_status_suffix() {
    reject(
        &derived().replace("Expected_Pump_Power", "Expected_Pump_Status"),
        Lint::Suffix,
    );
}

#[test]
fn software_signals_cannot_inherit_status() {
    reject(
        &(class("SoftwareSignal", "brick:Point")
            + &class("Hybrid", "brick:Status, oco:SoftwareSignal")),
        Lint::Suffix,
    );
}

#[test]
fn software_signals_cannot_inherit_sensor() {
    reject(
        &(class("SoftwareSignal", "brick:Point")
            + &class("Plain_Value", "oco:SoftwareSignal, brick:Sensor")),
        Lint::Suffix,
    );
}

#[test]
fn non_derived_software_signals_are_not_measured() {
    check(
        &(class("SoftwareSignal", "brick:Point")
            + &class("Internal_Value", "oco:SoftwareSignal")
            + &class("Internal_Child", "oco:Internal_Value")),
    )
    .unwrap();
}

#[test]
fn equivalence_cannot_reuse_the_reviewed_edge() {
    let edge =
        parse(format!("{PREFIXES}brick:Air_Handling_Unit rdfs:subClassOf brick:Fan .").as_bytes())
            .unwrap()
            .0;
    hierarchy::check(
        &scope(&edge, brick()),
        &[(iri!(brick, "Air_Handling_Unit"), iri!(brick, "Fan"))],
    )
    .unwrap();
}

#[test]
fn quantities_substances_and_properties_reserve_names() {
    for name in ["Volume", "Zone_Air"] {
        reject(&class(name, "brick:Equipment"), Lint::Collision);
    }
    assert!(brick().collision("hasTag"));
}

#[test]
fn domain_applies_to_individuals_and_their_type_ancestors() {
    reject(
        &(derived() + "oco:mean oco:inputClass brick:Sensor ."),
        Lint::LinkSubject,
    );
    for domain in ["oco:DerivationFunction", "brick:Class"] {
        check(&(derived() + &PROPERTY.replace("brick:Status", domain) + "oco:mean oco:limit 3 ."))
            .unwrap();
    }
}

#[test]
fn shapes_and_properties_cannot_bypass_domains() {
    for declaration in [
        "oco:S a sh:NodeShape ; oco:limit 3 .",
        "oco:limit oco:limit 3 .",
    ] {
        reject(&format!("{PROPERTY}{declaration}"), Lint::Domain);
    }
}

fn object_value(range: &str, value: &str) -> String {
    derived()
        + &PROPERTY
            .replace("owl:DatatypeProperty", "owl:ObjectProperty")
            .replace("brick:Status", "oco:DerivedSignal")
            .replace("xsd:integer", range)
        + &format!("oco:Expected_Pump_Power oco:limit {value} .")
}

#[test]
fn object_property_refuses_literals() {
    reject(&object_value("brick:Class", "\"Sensor\""), Lint::Value);
}

#[test]
fn object_property_refuses_wrong_individual_type() {
    reject(&object_value("oco:SoftwareSignal", "oco:mean"), Lint::Value);
}

#[test]
fn datatype_property_refuses_named_nodes() {
    reject(
        &(measured() + PROPERTY + "oco:Sample_Status oco:limit brick:Status ."),
        Lint::Value,
    );
}

#[test]
fn object_properties_exclude_brick_individuals() {
    for value in ["brick:Temperature", "brick:Volume"] {
        let err = check(&object_value("oco:DerivationFunction", value)).unwrap_err();
        assert!(matches!(err, Error::Lint(_, Lint::Value)));
        assert!(err.to_string().contains("not Brick individuals"));
    }
    reject(&object_value("brick:Quantity", "brick:Volume"), Lint::Range);
}

#[test]
fn named_complex_paths_are_forbidden() {
    for op in [
        "inversePath",
        "zeroOrMorePath",
        "oneOrMorePath",
        "zeroOrOnePath",
    ] {
        let body =
            format!("oco:S a sh:PropertyShape ; sh:path oco:P . oco:P sh:{op} brick:hasTag .");
        assert!(matches!(check(&body),Err(Error::Forbidden(p)) if p.ends_with(op)));
    }
}

#[test]
fn english_requires_exact_tag_and_nonblank_literal_companions() {
    reject(&measured().replace("@en", "@en-US"), Lint::Label);
    for bad in ["\" \"@fr", "brick:Status"] {
        reject(
            &(measured() + &format!("oco:Sample_Status skos:definition {bad} .")),
            Lint::Definition,
        );
    }
    check(&(measured() + "oco:Sample_Status rdfs:label \"Statut\"@fr .")).unwrap();
}

#[test]
fn only_boolean_true_retires_a_named_class() {
    for value in ["\"true\"", "\"1\"^^xsd:integer", "false"] {
        let b = fixture_brick(&format!("brick:A a owl:Class ; owl:deprecated {value} ."));
        assert_eq!(b.live(iri!(brick, "A")), Ok(()));
    }
    let b = fixture_brick(
        "brick:A a owl:Class ; owl:deprecated \"1\"^^xsd:boolean . _:anonymous a brick:Tag .",
    );
    assert_eq!(b.live(iri!(brick, "A")), Err(Lint::Deprecated));
    assert!(b.tags.is_empty());
}
