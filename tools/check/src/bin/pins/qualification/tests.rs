use super::*;
use oxrdf::NamedNodeRef;
use std::collections::HashSet;

// Follow only asserted types and upward subclass edges, including zero hops.
fn instance_types<'a>(g: &'a Graph, instance: &str) -> HashSet<&'a str> {
    let mut pending: Vec<_> = g
        .objects_for_subject_predicate(NamedNodeRef::new(instance).unwrap(), RDF_TYPE)
        .collect();
    let mut types = HashSet::new();
    while let Some(term) = pending.pop() {
        if let TermRef::NamedNode(class) = term
            && types.insert(class.as_str())
        {
            pending.extend(g.objects_for_subject_predicate(class, RDFS_SUBCLASSOF));
        }
    }
    types
}

fn instance_graph(case: &str, extra: &str) -> Loaded {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let verified = super::super::verify(&root).unwrap();
    let extension = extension::run(&root, &verified.brick, extension::Mode::Check).unwrap();
    let mut input = Inputs::default();
    input.add(&verified.sources[0]).unwrap();
    input.add(&extension).unwrap();
    input
        .add(&std::fs::read(root.join(format!("tests/instances/{case}.ttl"))).unwrap())
        .unwrap();
    input.add(extra.as_bytes()).unwrap();
    load(&input.data()).unwrap()
}

#[test]
fn demand_override_matches_ancestors_but_not_the_reverse() {
    let data = instance_graph("demand-override", "");
    let demand = instance_types(&data.graph, "urn:test:demand");
    let generic = instance_types(&data.graph, "urn:test:generic");
    let child = "https://w3id.org/open-control/brick#Demand_Override_Status";
    assert!(demand.contains(child));
    assert!(!generic.contains(child));
    for ancestor in ["Overridden_Status", "Status", "Point"] {
        let iri = format!("https://brickschema.org/schema/Brick#{ancestor}");
        assert!(demand.contains(iri.as_str()), "{ancestor}");
        assert!(generic.contains(iri.as_str()), "{ancestor}");
    }
}

#[test]
fn measured_points_match_their_brick_parents_but_not_the_reverse() {
    const BRICK: &str = "https://brickschema.org/schema/Brick#";
    let cases = [
        ("vfd_bypass_status", "Bypass_Status", "Status", "Status"),
        ("chiller_load", "Chiller_Load_Sensor", "Sensor", "Sensor"),
        (
            "comp_discharge_temp",
            "Compressor_Discharge_Refrigerant_Temperature_Sensor",
            "Temperature_Sensor",
            "Sensor",
        ),
        ("defrost_status", "Defrost_Status", "Status", "Status"),
        (
            "boiler_firing_rate",
            "Firing_Rate_Sensor",
            "Sensor",
            "Sensor",
        ),
        (
            "erv_frost_prot",
            "Frost_Protection_Status",
            "Status",
            "Status",
        ),
        (
            "liquid_temp",
            "Liquid_Line_Refrigerant_Temperature_Sensor",
            "Temperature_Sensor",
            "Sensor",
        ),
        (
            "suction_temp",
            "Suction_Refrigerant_Temperature_Sensor",
            "Temperature_Sensor",
            "Sensor",
        ),
        (
            "rht_coil_entering_temp",
            "Reheat_Coil_Entering_Air_Temperature_Sensor",
            "Air_Temperature_Sensor",
            "Sensor",
        ),
        (
            "rht_coil_leaving_temp",
            "Reheat_Coil_Leaving_Air_Temperature_Sensor",
            "Air_Temperature_Sensor",
            "Sensor",
        ),
        (
            "erv_oa_leaving_temp",
            "Recovery_Leaving_Outside_Air_Temperature_Sensor",
            "Air_Temperature_Sensor",
            "Sensor",
        ),
        (
            "cond_leaving_temp",
            "Condenser_Leaving_Air_Temperature_Sensor",
            "Air_Temperature_Sensor",
            "Sensor",
        ),
        (
            "primary_entering_temp",
            "Primary_Entering_Water_Temperature_Sensor",
            "Entering_Water_Temperature_Sensor",
            "Sensor",
        ),
        (
            "primary_leaving_temp",
            "Primary_Leaving_Water_Temperature_Sensor",
            "Leaving_Water_Temperature_Sensor",
            "Sensor",
        ),
        (
            "primary_flow",
            "Primary_Water_Flow_Sensor",
            "Entering_Water_Flow_Sensor",
            "Sensor",
        ),
        (
            "secondary_entering_temp",
            "Secondary_Entering_Water_Temperature_Sensor",
            "Entering_Water_Temperature_Sensor",
            "Sensor",
        ),
        (
            "secondary_leaving_temp",
            "Secondary_Leaving_Water_Temperature_Sensor",
            "Leaving_Water_Temperature_Sensor",
            "Sensor",
        ),
        (
            "secondary_flow",
            "Secondary_Water_Flow_Sensor",
            "Entering_Water_Flow_Sensor",
            "Sensor",
        ),
    ];
    let mut generic = String::new();
    for (_, _, parent, _) in cases {
        generic.push_str(&format!("<urn:generic:{parent}> a <{BRICK}{parent}> .\n"));
    }
    let data = instance_graph("measured", &generic);
    for (point, child, parent, kind) in cases {
        let types = instance_types(&data.graph, &format!("urn:test:{point}"));
        let generic = instance_types(&data.graph, &format!("urn:generic:{parent}"));
        let class = format!("{OCO}{child}");
        assert!(types.contains(class.as_str()), "{point}");
        assert!(
            !generic.contains(class.as_str()),
            "{parent} matches {child}"
        );
        for ancestor in [parent, kind, "Point"] {
            let iri = format!("{BRICK}{ancestor}");
            assert!(types.contains(iri.as_str()), "{child} missing {ancestor}");
            assert!(
                generic.contains(iri.as_str()),
                "{parent} missing {ancestor}"
            );
        }
    }
}

fn tag(name: &str) -> String {
    format!("<https://brickschema.org/schema/BrickTag#{name}>")
}

#[test]
fn demand_override_declares_exact_tags() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let declarations =
        graph(&std::fs::read(root.join("extensions/brick_extension_oco.ttl")).unwrap()).unwrap();
    let class =
        NamedNodeRef::new("https://w3id.org/open-control/brick#Demand_Override_Status").unwrap();
    let predicate =
        NamedNodeRef::new("https://brickschema.org/schema/Brick#hasAssociatedTag").unwrap();
    let tags = declarations
        .objects_for_subject_predicate(class, predicate)
        .map(|term| term.to_string())
        .collect::<Names>();
    assert_eq!(
        tags,
        Names::from(["Demand", "Overridden", "Point", "Status"].map(tag))
    );
}

#[test]
fn downstream_tag_rule_infers_demand_only_for_the_specialization() {
    use shifty_engine::{CompiledShapes, SessionData, SessionOptions};

    // Isolate Brick's SPARQL rule from inherited triple rules. This session
    // and its inferred graph never feed either qualification pass.
    let mut shapes = instance_graph("demand-override", "");
    let data = shapes.graph.clone();
    let owner =
        NamedNodeRef::new("https://brickschema.org/schema/BrickShape#TagInferenceRule").unwrap();
    shapes.graph = shapes
        .graph
        .iter()
        .filter(|t| t.predicate != SH_RULE || t.subject == NamedOrBlankNodeRef::NamedNode(owner))
        .map(|t| t.into_owned())
        .collect();
    assert_eq!(shapes.graph.triples_for_predicate(SH_RULE).count(), 1);
    let has_tag = NamedNodeRef::new("https://brickschema.org/schema/Brick#hasTag").unwrap();
    let point = NamedNodeRef::new("urn:test:demand").unwrap();
    assert!(
        data.objects_for_subject_predicate(point, has_tag)
            .next()
            .is_none()
    );
    let compiled = CompiledShapes::compile(shapes).unwrap();
    let session = compiled
        .session(
            SessionData::Separate(data),
            SessionOptions {
                inference: true,
                graph_mode: Data,
                ..Default::default()
            },
        )
        .unwrap();
    let tags = |subject: &str| {
        session
            .inferred()
            .iter()
            .map(|t| t.as_ref())
            .filter(|t| {
                t.predicate == has_tag
                    && t.subject
                        == NamedOrBlankNodeRef::NamedNode(NamedNodeRef::new(subject).unwrap())
            })
            .map(|t| t.object.to_string())
            .collect::<Names>()
    };
    assert_eq!(
        tags("urn:test:demand"),
        Names::from(["Demand", "Overridden", "Point", "Status"].map(tag))
    );
    assert_eq!(
        tags("urn:test:generic"),
        Names::from(["Overridden", "Point", "Status"].map(tag))
    );
}

fn ttl(body: &str) -> Graph {
    graph(format!("@prefix sh: <{SH}> .\n{body}").as_bytes()).unwrap()
}

fn report(body: &str) -> Result<Report, Error> {
    let g = ttl(body);
    normalize(&g, &g, &g, Origin::Python)
}

const RESULT: &str = r#"[] a sh:ValidationReport ; sh:conforms false ; sh:result _:a .
_:a a sh:ValidationResult ; sh:focusNode <urn:f> ; sh:resultPath <urn:p> ;
    sh:resultSeverity sh:Violation ; sh:value "one"@en ;
    sh:sourceConstraintComponent sh:ClassConstraintComponent ; sh:sourceShape <urn:s> ."#;

#[test]
fn all_fields_and_multiplicity_matter_but_messages_and_ids_do_not() {
    let baseline = report(RESULT).unwrap();
    for part in [
        "urn:f",
        "urn:p",
        "Violation",
        "\"one\"",
        "@en",
        "ClassConstraintComponent",
        "urn:s",
    ] {
        assert_ne!(
            baseline,
            report(&RESULT.replace(
                part,
                match part {
                    "@en" => "@fr",
                    "\"one\"" => "\"two\"",
                    s if s.starts_with("urn:") => "urn:other",
                    _ => "Other",
                }
            ))
            .unwrap(),
            "{part}"
        );
    }
    let renamed = RESULT
        .replace("_:a", "_:b")
        .replace("sh:value", "sh:resultMessage \"msg\" ; sh:value");
    assert_eq!(baseline, report(&renamed).unwrap());
    let both = format!(
        "{}\n{}",
        RESULT.replace("sh:result _:a", "sh:result _:b, _:a"),
        renamed.lines().skip(1).collect::<Vec<_>>().join("\n")
    );
    let twice = report(&both).unwrap();
    assert_eq!(twice.results.len(), 2);
    assert_eq!(twice.results[0], twice.results[1]);
    assert_ne!(baseline, twice);
    let absent = report(
        &RESULT
            .replace("sh:resultPath <urn:p> ;", "")
            .replace("sh:value \"one\"@en ;", ""),
    )
    .unwrap();
    assert_eq!(absent.results[0].value, None);
    assert_eq!(absent.results[0].path, None);
}

#[test]
fn malformed_reports_fail_closed() {
    for body in [
        "",
        "[] a sh:ValidationReport .",
        "[] a sh:ValidationReport ; sh:conforms false .",
        "[] a sh:ValidationReport ; sh:conforms true, false .",
        "[] a sh:ValidationReport ; sh:conforms true . [] a sh:ValidationReport ; sh:conforms true .",
        &RESULT.replace("sh:resultSeverity sh:Violation ;", ""),
        &RESULT.replace("false", "true"),
        &RESULT.replace("sh:Violation", "sh:Violation, sh:Warning"),
        &RESULT.replace("<urn:p>", "[ sh:inversePath _:loop ]"),
    ] {
        assert!(matches!(report(body), Err(Error::Report(_))), "{body}");
    }
}

#[test]
fn complex_paths_preserve_sequence_and_canonicalize_alternatives() {
    let expr = "([ sh:inversePath <urn:a> ] [ sh:alternativePath ( <urn:c> <urn:b> ) ] [ sh:zeroOrMorePath <urn:d> ] [ sh:oneOrMorePath <urn:e> ] [ sh:zeroOrOnePath <urn:f> ])";
    let r = report(&RESULT.replace("<urn:p>", expr)).unwrap();
    assert_eq!(
        r.results[0].path.as_deref(),
        Some(
            "sequence(inverse(<urn:a>),alternative(<urn:b>,<urn:c>),zeroOrMore(<urn:d>),oneOrMore(<urn:e>),zeroOrOne(<urn:f>))"
        )
    );
}

#[test]
fn anonymous_decks_match_across_graphs_without_collapsing() {
    let shapes = ttl("<urn:owner> sh:property _:hot, _:cold .
        _:hot sh:path <urn:p> ; sh:qualifiedValueShape [ sh:class <urn:Hot> ] .
        _:cold sh:path <urn:p> ; sh:qualifiedValueShape [ sh:class <urn:Cold> ] .");
    let candidate = |id| {
        normalize(
            &ttl(&RESULT.replace("<urn:s>", id)),
            &shapes,
            &shapes,
            Origin::Shifty,
        )
        .unwrap()
    };
    let python = ttl(&RESULT.replace(
        "<urn:s>",
        "[ sh:qualifiedValueShape [ sh:class <urn:Hot> ] ; sh:path <urn:p> ]",
    ));
    assert_eq!(
        candidate("_:hot"),
        normalize(&python, &shapes, &shapes, Origin::Python).unwrap()
    );
    assert_ne!(candidate("_:hot"), candidate("_:cold"));
}

#[test]
fn isolate_documents_and_strip_only_rule_links_from_shapes() {
    let mut inputs = Inputs::default();
    inputs
        .add(b"_:id <urn:p> <urn:a> . _:id <http://www.w3.org/ns/shacl#rule> <urn:r> .")
        .unwrap();
    inputs.add(b"_:id <urn:p> <urn:b> .").unwrap();
    let data = load(&inputs.data()).unwrap();
    let shapes = load(&inputs.shapes()).unwrap();
    assert_eq!(data.graph.len(), 3);
    assert_eq!(shapes.graph.len(), 2);
    assert_eq!(
        shapes
            .graph
            .iter()
            .map(|t| t.subject.to_string())
            .collect::<Names>()
            .len(),
        2
    );
    assert!(matches!(
        inputs.add(b"@base <urn:base> ."),
        Err(Error::Base)
    ));
    assert!(inputs.add(b"<relative> <urn:p> <urn:b> .").is_err());
}

#[test]
fn only_local_classes_are_targeted_and_positive_coverage_needs_conformance() {
    let g = ttl(&format!(
        "<{OCO}A> a <http://www.w3.org/2002/07/owl#Class> .
        <urn:foreign> a <http://www.w3.org/2002/07/owl#Class> .
        <{OCO}B> a sh:NodeShape ."
    ));
    let mut coverage = Coverage {
        classes: local_classes(&g),
        ..Coverage::default()
    };
    let shapes = graph(&targets(b"", &coverage.classes, false).unwrap()).unwrap();
    assert_eq!(shapes.triples_for_predicate(SH_TARGET_NODE).count(), 1);
    coverage.inventory(&ttl("<urn:s> sh:class <urn:c> ; sh:minCount 1 ."));
    let instance = ttl(&format!("<urn:x> a <{OCO}A> ."));
    coverage.record(&report(RESULT).unwrap(), Some(&instance));
    assert!(coverage.positive.is_empty());
    assert_eq!(
        coverage
            .inventory
            .difference(&coverage.failures)
            .collect::<Vec<_>>(),
        ["MinCount"]
    );
    coverage.record(
        &report("[] a sh:ValidationReport ; sh:conforms true .").unwrap(),
        Some(&instance),
    );
    assert_eq!(coverage.positive, Names::from([format!("<{OCO}A>")]));
}

#[test]
fn shifty_reports_anonymous_property_and_rejects_parse_diagnostics() {
    let data = load(b"").unwrap();
    let run = |body: &str| {
        let mut inputs = Inputs::default();
        inputs
            .add(
                format!(
                    "@prefix sh: <{SH}> . <urn:S> a sh:NodeShape ; sh:targetNode <urn:x> ; {body} ."
                )
                .as_bytes(),
            )
            .unwrap();
        shifty(&data, &load(&inputs.shapes()).unwrap())
    };
    let r = run("sh:property [ sh:path <urn:p> ; sh:minCount 1 ]").unwrap();
    assert!(!r.conforms);
    assert!(r.results[0].shape.starts_with("<urn:S> "));
    assert!(
        matches!(run("sh:sparql [ sh:select \"SELECT $this WHERE { $this missing:p ?value }\" ]"),Err(Error::Shifty(msg)) if msg.contains("invalid SPARQL query"))
    );
}
