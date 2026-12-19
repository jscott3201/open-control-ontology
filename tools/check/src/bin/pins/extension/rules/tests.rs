//! What a module may declare beside `core`, and each refusal that keeps it there.

use super::*;
use crate::extension::synthetic::SYNTHETIC;
use crate::extension::tests::{SHIPPED, brick, header_fixture};
use crate::extension::{Built, MODULES, build};

const MODULE: &str = include_str!("../../../../../tests/modules/synthetic/extension.ttl");

type Checked = Result<Vec<Built>, Error>;

/// The shipped `core` with more Turtle.
pub(super) fn core(body: &str) -> Checked {
    let source = format!("{SHIPPED}{REC}{body}");
    build(vec![(&CORE, source.into_bytes())], brick())
}

const REC: &str = "
@prefix rec: <https://w3id.org/rec#> .
@prefix ref: <https://brickschema.org/schema/Brick/ref#> .
@prefix xsd: <http://www.w3.org/2001/XMLSchema#> .
";

/// `module` beside the shipped `core`. Each term gets its `rdfs:isDefinedBy`.
fn beside(module: &'static Module, body: &str) -> Checked {
    let source = header_fixture()
        .replace(&format!("<{}>", CORE.iri), &format!("<{}>", module.iri))
        .replace(CORE.rules.import, module.rules.import)
        + REC
        + &body.replace(
            "skos:definition",
            &format!("rdfs:isDefinedBy <{}> ; skos:definition", module.iri),
        );
    let core = (&CORE, SHIPPED.as_bytes().to_vec());
    build(vec![core, (module, source.into_bytes())], brick())
}

pub(super) fn module(body: &str) -> Checked {
    beside(&SYNTHETIC, body)
}

pub(super) fn lint(checked: Checked) -> Option<Lint> {
    match checked {
        Ok(_) => None,
        Err(Error::In(_, error)) => lint(Err(*error)),
        Err(Error::Lint(_, lint)) => Some(lint),
        Err(error) => panic!("{error}"),
    }
}

pub(super) const TAG: &str = " ; brick:hasAssociatedTag tag:Point";

pub(super) fn class(name: &str, parent: &str, more: &str) -> String {
    format!(
        "oco:{name} a owl:Class, sh:NodeShape ; rdfs:subClassOf {parent}{more} ;
         rdfs:label \"Label\"@en ; skos:definition \"Definition\"@en .\n"
    )
}

pub(super) fn property(kind: &str, domain: &str, range: &str) -> String {
    format!(
        "oco:probe a owl:{kind}Property ; rdfs:domain {domain} ; rdfs:range {range} ;
         rdfs:label \"Label\"@en ; skos:definition \"Definition\"@en .\n"
    )
}

pub(super) fn individual(name: &str, class: &str) -> String {
    format!(
        "oco:{name} a owl:NamedIndividual, {class} ;
         rdfs:label \"Label\"@en ; skos:definition \"Definition\"@en .\n"
    )
}

/// The message of a refusal, or None where the probe is accepted.
pub(super) type Why = Option<&'static str>;
pub(super) const DECLARATION: Why = Some("expected a local declaration");

#[track_caller]
pub(super) fn expect(checked: Checked, why: Why, probe: &str) {
    match (checked, why) {
        (Ok(_), None) => {}
        (Err(error), Some(why)) if error.to_string().contains(why) => {}
        (Ok(_), Some(why)) => panic!("accepted, expected {why:?}: {probe}"),
        (Err(error), why) => panic!("{error}, expected {why:?}: {probe}"),
    }
}

/// What the other tests change one thing in.
#[test]
fn synthetic_module_is_accepted_beside_core_only() {
    let core = (&CORE, SHIPPED.as_bytes().to_vec());
    let synthetic = || (&SYNTHETIC, MODULE.as_bytes().to_vec());
    build(vec![core.clone(), synthetic()], brick()).unwrap();
    build(vec![synthetic(), core], brick()).unwrap();
    // Without `core`, its term is unknown.
    assert_eq!(
        lint(build(vec![synthetic()], brick())),
        Some(Lint::Unlisted("parent", oco("SoftwareSignal")))
    );
}

pub(super) fn oco(name: &str) -> String {
    format!("{}{name}", iri!(oco, ""))
}

#[test]
fn core_terms_are_parents_domains_ranges_and_values() {
    for body in [
        class("Probe", "oco:SoftwareSignal", TAG),
        class("Probe_Status", "oco:Demand_Override_Status", TAG),
        property("Datatype", "oco:SoftwareSignal", "xsd:integer"),
        property("Object", "brick:Equipment", "oco:SoftwareSignal"),
        // The domain is an ancestor in `core` of the class that has the value.
        property("Object", "oco:SoftwareSignal", "oco:DerivationFunction")
            + &class(
                "Probe",
                "oco:SoftwareSignal",
                &format!("{TAG} ; oco:probe oco:MaximumValue"),
            ),
        // The links of a derived class and their targets are all in `core`.
        class(
            "Probe",
            "oco:DerivedAggregate",
            &format!(
                "{TAG} ; oco:inputClass brick:Sensor ; oco:derivationFunction oco:MaximumValue"
            ),
        ),
    ] {
        expect(module(&body), None, &body);
    }
    for (body, why) in [
        (class("Probe", "oco:DerivedAggregate", TAG), Lint::Inputs),
        // The kind of a point follows its ancestors through `core`.
        (
            class("Probe", "oco:Demand_Override_Status", TAG),
            Lint::Suffix,
        ),
        (
            class("Probe_Status", "oco:SoftwareSignal", TAG),
            Lint::Suffix,
        ),
        (
            class("Probe", "oco:MaximumValue", ""),
            Lint::Unlisted("parent", oco("MaximumValue")),
        ),
        (
            class("Probe", "brick:Entity", "; rdfs:comment oco:Missing"),
            Lint::Dangling,
        ),
    ] {
        assert_eq!(lint(module(&body)), Some(why), "{body}");
    }
}

#[test]
fn upstream_classes_outside_the_list_are_refused_in_each_role() {
    const SPACE: &str = "https://w3id.org/rec#Space";
    for (role, body) in [
        ("parent", class("Probe", "rec:Space", "")),
        ("domain", property("Datatype", "rec:Space", "xsd:integer")),
        ("range", property("Object", "brick:Entity", "rec:Space")),
    ] {
        assert_eq!(
            lint(module(&body)),
            Some(Lint::Unlisted(role, SPACE.into()))
        );
    }
    // Each role has its own list, and a live Brick class is no exception.
    for (role, body, class) in [
        ("parent", class("Probe", "brick:Point", TAG), "Point"),
        (
            "domain",
            property("Datatype", "brick:Point", "xsd:integer"),
            "Point",
        ),
        (
            "range",
            property("Object", "brick:Entity", "brick:Entity"),
            "Entity",
        ),
    ] {
        let class = format!("{}{class}", iri!(brick, ""));
        assert_eq!(lint(module(&body)), Some(Lint::Unlisted(role, class)));
    }
}

/// Lists a retired class, an alias, a class that does not exist, `rec:Space`
/// and two disjoint classes.
const LISTED: Classes = Classes::Listed(&[
    iri!(brick, "Location"),
    iri!(brick, "Discharge_Air_Temperature_Sensor"),
    iri!(brick, "Missing"),
    iri!(brick, "Sensor"),
    iri!(brick, "Status"),
    "https://w3id.org/rec#Space",
]);
const LAX: Module = Module {
    rules: Rules {
        parents: LISTED,
        domains: LISTED,
        ranges: LISTED,
        ..SYNTHETIC.rules
    },
    ..SYNTHETIC
};

#[test]
fn a_listed_class_must_still_be_usable() {
    for (listed, why) in [
        ("brick:Location", Some(Lint::Deprecated)),
        ("brick:Discharge_Air_Temperature_Sensor", Some(Lint::Alias)),
        ("brick:Missing", Some(Lint::Parent)),
        ("rec:Space", None),
    ] {
        for body in [
            class("Probe", listed, ""),
            property("Datatype", listed, "xsd:integer"),
            property("Object", "rec:Space", listed),
        ] {
            assert_eq!(lint(beside(&LAX, &body)), why, "{body}");
        }
    }
    for parents in [
        "brick:Status, brick:Sensor",
        "oco:Demand_Override_Status, brick:Sensor",
    ] {
        let body = class("Probe_Status", parents, TAG);
        assert_eq!(lint(beside(&LAX, &body)), Some(Lint::Disjoint));
    }
    let cycle = class("First", "oco:Second", "") + &class("Second", "oco:First, brick:Entity", "");
    assert_eq!(lint(module(&cycle)), Some(Lint::Cycle));
}

#[test]
fn the_lists_of_every_module_name_usable_classes() {
    for module in MODULES.iter().chain([&SYNTHETIC]) {
        let rules = &module.rules;
        for classes in [&rules.parents, &rules.domains, &rules.ranges] {
            if let Classes::Listed(list) = classes {
                for class in *list {
                    assert_eq!(brick().usable(class), Ok(()), "{}: {class}", module.name);
                }
            }
        }
    }
}

#[test]
fn tags_are_required_below_points_and_equipment_only() {
    for (parent, required) in [
        ("brick:Equipment", true),
        ("oco:SoftwareSignal", true),
        ("oco:Energy_Recovery_Device", true),
        ("oco:Parent", true),
        ("brick:Automation_Collection", false),
        ("brick:Entity", false),
        ("rec:Event", false),
        ("ref:ExternalReference", false),
    ] {
        let base = class("Parent", "brick:Equipment", TAG);
        let body = |more| base.clone() + &class("Probe", parent, more);
        let why = required.then_some(Lint::Tag);
        assert_eq!(lint(module(&body(""))), why, "{parent}");
        assert_eq!(lint(module(&body(TAG))), None, "{parent}");
        let unknown = body(" ; brick:hasAssociatedTag tag:Missing");
        assert_eq!(lint(module(&unknown)), Some(Lint::Tag), "{parent}");
    }
}

#[test]
fn individuals_belong_to_one_class_of_their_own_module() {
    let phase = class("Phase", "brick:Entity", "");
    let other = class("Other", "brick:Entity", "");
    let open = individual("open", "oco:Phase");
    let check = |body: &str| lint(module(&(phase.clone() + &other + body)));
    assert_eq!(check(&open), None);
    for (from, to, why) in [
        ("oco:Phase", "oco:DerivationFunction", Lint::Individual),
        ("oco:Phase", "oco:Missing", Lint::Individual),
        ("oco:Phase", "brick:Equipment", Lint::Individual),
        (", oco:Phase", "", Lint::Individual),
        ("oco:Phase", "oco:Phase, oco:Other", Lint::Individual),
        ("owl:NamedIndividual, ", "", Lint::Individual),
        (
            "oco:Phase",
            "oco:Phase, brick:Equipment",
            Lint::ConflictingTypes,
        ),
        ("rdfs:label \"Label\"@en ;", "", Lint::Label),
        ("\"Definition\"@en", "\"Definition\"@fr", Lint::Definition),
    ] {
        assert_eq!(check(&open.replace(from, to)), Some(why), "{to}");
    }
    // `core` keeps to its one registry.
    assert_eq!(
        lint(core(&(class("Phase", "brick:Entity", TAG) + &open))),
        Some(Lint::FunctionType)
    );
}

#[test]
fn a_value_names_a_declared_individual_of_the_range() {
    let terms = class("Phase", "brick:Entity", "")
        + &class("Other", "brick:Entity", "")
        + &individual("open", "oco:Phase")
        + &individual("other", "oco:Other")
        + &property("Object", "oco:Phase", "oco:Phase");
    for (value, why) in [
        ("oco:open", None),
        ("oco:other", Some(Lint::Value)),
        ("oco:Phase", Some(Lint::Value)),
        ("oco:MaximumValue", Some(Lint::Value)),
        ("oco:missing", Some(Lint::Value)),
        ("brick:Equipment", Some(Lint::Value)),
        ("<urn:site:open>", Some(Lint::Value)),
        ("\"open\"", Some(Lint::Value)),
    ] {
        let body = terms.clone() + &format!("oco:open oco:probe {value} .");
        assert_eq!(lint(module(&body)), why, "{value}");
    }
}

#[test]
fn a_header_has_the_iri_and_the_import_of_its_module() {
    let check = |from: &str, to: &str| {
        let source = MODULE.replace(from, to);
        assert_ne!(source, MODULE);
        let core = (&CORE, SHIPPED.as_bytes().to_vec());
        build(vec![core, (&SYNTHETIC, source.into_bytes())], brick())
    };
    const IMPORT: &str = "owl:imports <https://w3id.org/open-control/brick> ;";
    const BRICK: &str = "<https://brickschema.org/schema/1.5/Brick>";
    for import in [
        String::new(),
        format!("owl:imports {BRICK} ;"),
        IMPORT.replace(" ;", &format!(", {BRICK} ;")),
        "owl:imports <https://w3id.org/open-control/synthetic> ;".into(),
    ] {
        let why = "extensions/synthetic.ttl: invalid ontology header: expected exactly one owl:imports, https://w3id.org/open-control/brick";
        expect(check(IMPORT, &import), Some(why), &import);
    }
    let core = "<https://w3id.org/open-control/brick> a owl:Ontology ;";
    let header = "<https://w3id.org/open-control/synthetic> a owl:Ontology ;";
    expect(
        check(header, core),
        Some("invalid ontology header: missing ontology"),
        core,
    );
    let second = format!("{core} owl:versionInfo \"0.1.0\" .\n{header}");
    expect(check(header, &second), DECLARATION, &second);
}

#[test]
fn terms_outside_core_name_their_module() {
    let link = "rdfs:isDefinedBy <https://w3id.org/open-control/synthetic>";
    let core_link = "rdfs:isDefinedBy <https://w3id.org/open-control/brick>";
    for probe in [
        class("Probe", "brick:Entity", ""),
        property("Datatype", "brick:Entity", "xsd:integer"),
        class("Phase", "brick:Entity", "") + &individual("open", "oco:Phase"),
        "oco:Probe a sh:PropertyShape ; sh:path brick:hasTag ; skos:definition \"D\"@en .".into(),
    ] {
        let source = header_fixture()
            .replace(&format!("<{}>", CORE.iri), &format!("<{}>", SYNTHETIC.iri))
            .replace(CORE.rules.import, CORE.iri)
            + REC
            + &probe;
        let with = |links: &str| {
            let source = source.replace("skos:definition", &format!("{links} skos:definition"));
            let core = (&CORE, SHIPPED.as_bytes().to_vec());
            lint(build(
                vec![core, (&SYNTHETIC, source.into_bytes())],
                brick(),
            ))
        };
        let why = Some(Lint::DefinedBy(SYNTHETIC.iri));
        assert_eq!(with(&format!("{link} ;")), None, "{probe}");
        assert_eq!(with(""), why, "{probe}");
        assert_eq!(with(&format!("{core_link} ;")), why, "{probe}");
        assert_eq!(with(&format!("{link} ; {core_link} ;")), why, "{probe}");
    }
}

#[test]
fn a_name_of_brick_is_refused_for_every_kind_of_term() {
    for (body, name) in [
        (class("Zone_Air", "brick:Entity", ""), "Zone_Air"),
        (
            property("Datatype", "brick:Entity", "xsd:integer").replace("oco:probe", "oco:hasTag"),
            "hasTag",
        ),
        (
            class("Phase", "brick:Entity", "") + &individual("Volume", "oco:Phase"),
            "Volume",
        ),
    ] {
        let why = format!(
            "extensions/synthetic.ttl: {}: declared by both synthetic and Brick",
            oco(name)
        );
        let error = module(&body).unwrap_err().to_string();
        assert!(error.starts_with(&why), "{error}");
    }
    // Revision 1 compares class names only, and `core` keeps that.
    let relation = property("Datatype", "brick:Entity", "xsd:integer");
    expect(core(&relation.replace("oco:probe", "oco:hasTag")), None, "");
}

const SECOND: Module = Module {
    name: "second",
    iri: "https://w3id.org/open-control/second",
    source: "extensions/second.ttl",
    output: "dist/second.nt",
    ..SYNTHETIC
};

/// `core`, the synthetic module and a second one with these terms.
fn three(body: &str) -> Checked {
    let source = MODULE.split_once("# An enumeration").unwrap().0.to_owned() + REC + body;
    let second = source
        .replace(
            "skos:definition",
            "rdfs:isDefinedBy <https://w3id.org/open-control/synthetic> ; skos:definition",
        )
        .replace(SYNTHETIC.iri, SECOND.iri);
    let sources = vec![
        (&CORE, SHIPPED.as_bytes().to_vec()),
        (&SYNTHETIC, MODULE.as_bytes().to_vec()),
        (&SECOND, second.into_bytes()),
    ];
    build(sources, brick())
}

#[test]
fn a_name_of_another_module_is_refused_for_every_kind_of_term() {
    let individuals = class("Phase", "brick:Entity", "");
    for (body, name, other) in [
        (
            class("SoftwareSignal", "brick:Entity", ""),
            "SoftwareSignal",
            "core",
        ),
        (
            class("Sample_Phase", "brick:Entity", ""),
            "Sample_Phase",
            "synthetic",
        ),
        (
            individuals.clone() + &individual("MaximumValue", "oco:Phase"),
            "MaximumValue",
            "core",
        ),
        (
            individuals + &individual("SampleOpen", "oco:Phase"),
            "SampleOpen",
            "synthetic",
        ),
        (
            property("Datatype", "brick:Entity", "xsd:integer")
                .replace("oco:probe", "oco:samplePhase"),
            "samplePhase",
            "synthetic",
        ),
        // More triples about a term are a declaration too.
        (
            "oco:inputClass rdfs:comment \"More\"@en .".into(),
            "inputClass",
            "core",
        ),
    ] {
        let error = three(&body).unwrap_err().to_string();
        let why = format!("{}: declared by both {other} and second", oco(name));
        assert!(error.starts_with(&why), "{error}");
    }
}

#[test]
fn a_term_of_a_module_that_is_not_imported_is_refused_in_each_role() {
    let own = class("Probe", "brick:Entity", "");
    expect(three(&own), None, &own);
    for (body, term) in [
        (class("Probe", "oco:Sample_Phase", ""), "Sample_Phase"),
        (
            property("Datatype", "oco:Sample_Event", "xsd:integer"),
            "Sample_Event",
        ),
        (
            property("Object", "brick:Entity", "oco:Sample_Phase"),
            "Sample_Phase",
        ),
        (individual("open", "oco:Sample_Phase"), "Sample_Phase"),
        (
            class("Probe", "brick:Entity", " ; oco:samplePhase \"open\""),
            "samplePhase",
        ),
        (
            class(
                "Probe",
                "brick:Entity",
                " ; sh:property oco:samplePhaseShape",
            ),
            "samplePhaseShape",
        ),
    ] {
        let error = three(&body).unwrap_err().to_string();
        let why = format!(
            "module second uses {}, a term of module synthetic",
            oco(term)
        );
        assert!(error.contains(&why), "{error}");
    }
    // `core` extends none of the modules that extend it.
    let extended = format!("{SHIPPED}{}", class("Probe", "oco:Sample_Phase", TAG));
    let sources = vec![
        (&CORE, extended.into_bytes()),
        (&SYNTHETIC, MODULE.as_bytes().to_vec()),
    ];
    let why = format!(
        "module core uses {}, a term of module synthetic",
        oco("Sample_Phase")
    );
    let error = build(sources, brick()).unwrap_err().to_string();
    assert!(error.contains(&why), "{error}");
}
