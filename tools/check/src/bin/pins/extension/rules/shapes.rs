//! What a shape outside `core` may target and name, and the upstream classes that
//! stay as they are.

use super::tests::{class, core, expect, individual, lint, module, oco, property};
use crate::extension::Lint;

/// One term of each kind, for the shapes to target and name.
fn terms() -> String {
    class("Thing", "brick:Entity", "")
        + &class("Phase", "brick:Entity", "")
        + &individual("open", "oco:Phase")
        + &property("Object", "oco:Thing", "oco:Phase")
        + &property("Datatype", "oco:Thing", "xsd:integer").replace("oco:probe", "oco:number")
        + &holder("Named", "NodeShape", "sh:nodeKind sh:IRI")
        + &holder(
            "Sized",
            "PropertyShape ; sh:path brick:hasPart",
            "sh:maxCount 1",
        )
}

fn holder(name: &str, kind: &str, more: &str) -> String {
    format!(
        "@prefix bsh: <https://brickschema.org/schema/BrickShape#> .
         oco:{name} a sh:{kind} ; skos:definition \"Definition\"@en ; {more} .\n"
    )
}

/// The same statement on each kind of shape that a module can declare.
fn holders(more: &str) -> [String; 3] {
    [
        holder("Probe", "NodeShape", more),
        holder("Probe", "PropertyShape ; sh:path brick:hasPart", more),
        class("Probe", "brick:Entity", &format!(" ; {more}")),
    ]
}

#[test]
fn a_target_is_a_class_or_a_relation_of_the_module() {
    for target in [
        "sh:targetClass oco:Thing",
        "sh:targetSubjectsOf oco:probe",
        "sh:targetSubjectsOf oco:number",
        "sh:targetObjectsOf oco:probe",
        "sh:targetObjectsOf oco:number",
        "sh:targetClass oco:Thing, oco:Phase ; sh:targetSubjectsOf oco:probe",
    ] {
        for body in holders(target) {
            expect(module(&(terms() + &body)), None, &body);
        }
    }
    for (p, values) in [
        (
            "targetClass",
            &[
                "brick:Equipment",
                "rec:Event",
                "oco:SoftwareSignal",
                "oco:probe",
                "oco:open",
                "oco:Named",
                "oco:Missing",
                "<urn:site:class>",
                "\"oco:Thing\"",
            ][..],
        ),
        (
            "targetSubjectsOf",
            &["brick:hasPoint", "oco:inputClass", "oco:Thing", "rdf:type"],
        ),
        (
            "targetObjectsOf",
            &["brick:hasPoint", "oco:inputClass", "oco:Thing", "rdf:type"],
        ),
        // Every other kind of target, even on a term of the module.
        ("targetNode", &["oco:Thing", "brick:Fan", "\"value\""]),
        ("target", &["oco:Named"]),
        ("targetWhere", &["oco:Named"]),
    ] {
        for value in values {
            for more in ["", "sh:targetClass oco:Thing ; "] {
                let target = format!("{more}sh:{p} {value}");
                for body in holders(&target) {
                    let found = lint(module(&(terms() + &body)));
                    let Some(Lint::Target(text)) = found else {
                        panic!("{found:?}: {body}");
                    };
                    assert!(text.starts_with(&format!("sh:{p} ")), "{text}: {body}");
                }
                // `core` keeps what it has.
                let body = holder("Probe", "NodeShape", &format!("sh:{p} brick:Fan"));
                expect(core(&body), None, &body);
            }
        }
    }
}

/// A class that is a node shape targets its instances, so the only such classes
/// are the module's own, and nothing else becomes a class below them.
#[test]
fn an_implicit_target_is_a_class_of_the_module() {
    let thing = class("Thing", "brick:Entity", " ; sh:property oco:Probe");
    let shape = "sh:path brick:hasPart ; sh:maxCount 1";
    let thing = thing + &holder("Probe", "PropertyShape", shape);
    expect(module(&thing), None, &thing);
    for (more, why) in [
        (
            "brick:Equipment a sh:NodeShape ; sh:property oco:Probe .",
            Lint::UnreviewedEdge,
        ),
        (
            "rec:Event a sh:NodeShape ; sh:property oco:Probe .",
            Lint::Declaration,
        ),
        (
            "oco:SoftwareSignal sh:property oco:Probe .",
            Lint::Repeated("core", "synthetic"),
        ),
        ("brick:Equipment rdfs:subClassOf oco:Thing .", Lint::Parent),
        ("rec:Event rdfs:subClassOf oco:Thing .", Lint::Declaration),
        (
            "oco:Thing owl:equivalentClass brick:Equipment .",
            Lint::Declaration,
        ),
    ] {
        assert_eq!(lint(module(&(thing.clone() + more))), Some(why), "{more}");
    }
}

#[test]
fn a_class_that_a_shape_names_exists_and_is_not_retired() {
    let unknown = |p: &str, iri: String| Some(Lint::Unknown(format!("sh:{p} {iri}")));
    let brick = |name: &str| format!("<https://brickschema.org/schema/Brick#{name}>");
    let area = "https://brickschema.org/schema/BrickShape#AreaShape";
    for p in ["class", "node", "not", "qualifiedValueShape"] {
        let class_only = |iri: String| {
            let why = unknown(p, format!("<{iri}>"));
            why.filter(|_| p == "class")
        };
        for (value, why) in [
            ("brick:Equipment", None),
            ("rec:Event", None),
            ("ref:ExternalReference", None),
            ("oco:SoftwareSignal", None),
            ("oco:Thing", None),
            ("brick:Location", Some(Lint::Deprecated)),
            ("brick:Discharge_Air_Temperature_Sensor", Some(Lint::Alias)),
            ("brick:NoSuch", unknown(p, brick("NoSuch"))),
            // A relation, an individual and a class that no pinned file declares.
            ("brick:hasPart", unknown(p, brick("hasPart"))),
            ("oco:probe", unknown(p, format!("<{}>", oco("probe")))),
            ("oco:open", unknown(p, format!("<{}>", oco("open")))),
            ("oco:Missing", unknown(p, format!("<{}>", oco("Missing")))),
            (
                "rec:NoSuch",
                unknown(p, "<https://w3id.org/rec#NoSuch>".into()),
            ),
            ("<urn:site:class>", unknown(p, "<urn:site:class>".into())),
            // A class that `Brick.ttl` uses but does not declare.
            (
                "<http://qudt.org/schema/qudt/QuantityKind>",
                unknown(p, "<http://qudt.org/schema/qudt/QuantityKind>".into()),
            ),
            (
                "\"brick:Equipment\"",
                unknown(p, "\"brick:Equipment\"".into()),
            ),
            // Shapes that are no class.
            ("oco:Named", class_only(oco("Named"))),
            ("oco:Sized", class_only(oco("Sized"))),
            ("bsh:AreaShape", class_only(area.into())),
        ] {
            for body in holders(&format!("sh:{p} {value}")) {
                assert_eq!(lint(module(&(terms() + &body))), why, "{body}");
            }
            if let Some(Lint::Unknown(_) | Lint::Deprecated | Lint::Alias) = why
                && !value.starts_with("oco:")
            {
                // `core` keeps what it has.
                let body = holder("Probe", "NodeShape", &format!("sh:{p} {value}"));
                expect(core(&body), None, &body);
            }
        }
    }
    // Elsewhere an IRI can name anything, but a retired class is still one.
    for (value, why) in [
        ("sh:hasValue brick:Equipment", None),
        ("sh:hasValue tag:Point", None),
        ("sh:hasValue brick:Location", Some(Lint::Deprecated)),
    ] {
        for body in holders(value) {
            assert_eq!(lint(module(&(terms() + &body))), why, "{body}");
        }
    }
}

/// `reviewed` in `hierarchy.rs` is empty, and no module adds to it.
#[test]
fn a_module_adds_nothing_to_a_brick_class() {
    for body in [
        "brick:Chilled_Water_Valve rdfs:subClassOf brick:Cooling_Valve .",
        "brick:Fan rdfs:comment \"More\"@en .",
        "brick:Fan rdfs:subClassOf brick:Entity ; rdfs:label \"Fan\"@en .",
    ] {
        assert_eq!(lint(module(body)), Some(Lint::UnreviewedEdge), "{body}");
    }
}
