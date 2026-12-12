//! Offline parity check. Both validators consume the same serialized Turtle.

use super::{PinError, extension, read_file};
use oxrdf::{Graph, NamedNodeRef, NamedOrBlankNodeRef, TermRef, vocab::xsd};
use oxttl::TurtleParser;
use shifty_engine::ValidationGraphMode::Data;
use shifty_parse::vocab::*;
use std::collections::HashSet;
use std::io::Write;
use std::path::Path;
use std::process::Command;

#[derive(Debug, thiserror::Error)]
pub(super) enum Error {
    #[error("usage: pins [--check-extension|--write-extension|--qualify scratch-directory]")]
    Usage,
    #[error(transparent)]
    Pins(#[from] PinError),
    #[error(transparent)]
    Extension(#[from] extension::Error),
    #[error("SHACL scratch files or pySHACL invocation: {0}")]
    Io(#[from] std::io::Error),
    #[error("invalid SHACL input or report: {0}")]
    Turtle(#[from] oxttl::TurtleParseError),
    #[error("Shifty: {0}")]
    Shifty(String),
    #[error("missing, ambiguous or unsupported SHACL report field: {0}")]
    Report(String),
    #[error("{0}: {1}")]
    Comparison(String, String),
}

#[derive(Debug, Eq, PartialEq, Ord, PartialOrd)]
struct Key {
    focus: String,
    path: Option<String>,
    component: String,
    shape: String,
}

#[derive(Debug, Eq, PartialEq)]
struct Report {
    conforms: bool,
    results: Vec<Key>,
}

fn graph(bytes: &[u8]) -> Result<Graph, Error> {
    Ok(TurtleParser::new()
        .for_reader(bytes)
        .collect::<Result<_, _>>()?)
}

fn node(term: TermRef<'_>) -> Result<NamedOrBlankNodeRef<'_>, Error> {
    match term {
        TermRef::NamedNode(n) => Ok(n.into()),
        TermRef::BlankNode(n) => Ok(n.into()),
        _ => Err(Error::Report(term.to_string())),
    }
}

fn normalize(g: &Graph) -> Result<Report, Error> {
    let mut roots = g.subjects_for_predicate_object(RDF_TYPE, SH_VALIDATION_REPORT);
    let (Some(root), None) = (roots.next(), roots.next()) else {
        return Err(Error::Report("ValidationReport".into()));
    };
    let mut flags = g.objects_for_subject_predicate(root, SH_CONFORMS);
    let conforms = match (flags.next(), flags.next()) {
        (Some(TermRef::Literal(l)), None) if l.datatype() == xsd::BOOLEAN => match l.value() {
            "true" | "1" => true,
            "false" | "0" => false,
            _ => return Err(Error::Report(l.to_string())),
        },
        _ => return Err(Error::Report("conforms".into())),
    };
    let mut results = Vec::new();
    for term in g.objects_for_subject_predicate(root, SH_RESULT) {
        let id = node(term)?;
        if !g
            .objects_for_subject_predicate(id, RDF_TYPE)
            .any(|t| t == TermRef::NamedNode(SH_VALIDATION_RESULT))
        {
            return Err(Error::Report("ValidationResult".into()));
        }
        let field = |p: NamedNodeRef<'_>| {
            let mut values = g.objects_for_subject_predicate(id, p);
            match (values.next(), values.next()) {
                (Some(TermRef::NamedNode(n)), None) => Ok(n.as_str().to_owned()),
                _ => Err(Error::Report(p.to_string())),
            }
        };
        // All fixture keys are named IRIs. Never compare parser-local blank IDs.
        results.push(Key {
            focus: field(SH_FOCUS_NODE)?,
            path: g
                .objects_for_subject_predicate(id, SH_RESULT_PATH)
                .next()
                .map(|_| field(SH_RESULT_PATH))
                .transpose()?,
            component: field(SH_SOURCE_CONSTRAINT_COMPONENT)?,
            shape: field(SH_SOURCE_SHAPE)?,
        });
    }
    if conforms != results.is_empty() {
        return Err(Error::Report("conforms contradicts results".into()));
    }
    results.sort();
    Ok(Report { conforms, results })
}

fn shifty(data: &[u8], shapes: &[u8]) -> Result<Report, Error> {
    let load = |bytes: &[u8]| {
        shifty_parse::load_turtle(bytes, None).map_err(|e| Error::Shifty(e.to_string()))
    };
    let data = load(data)?;
    let shapes = load(shapes)?;
    let parsed = shifty_parse::parse_loaded(&shapes);
    if let Some(diagnostic) = parsed.diagnostics.first() {
        return Err(Error::Shifty(diagnostic.to_string()));
    }
    let outcome =
        shifty_engine::validate_graphs_with_mode(&data.graph, &shapes.graph, &parsed.schema, Data)
            .map_err(|e| Error::Shifty(e.to_string()))?;
    // Algebra reasons have internal paths. Request RDF provenance in the same
    // mode and verify that it describes the typed outcome's focus nodes.
    let rdf = shifty_engine::validate_report_graphs_with_mode(&shapes, &data.graph, Data)
        .map_err(|e| Error::Shifty(e.to_string()))?;
    let focuses = outcome
        .violations
        .iter()
        .map(|v| &v.focus)
        .collect::<HashSet<_>>();
    if rdf.conforms != outcome.conforms || focuses != rdf.results.iter().map(|r| &r.focus).collect()
    {
        return Err(Error::Shifty(
            "typed outcome disagrees with RDF report".into(),
        ));
    }
    normalize(&shifty_engine::report_to_graph(&rdf))
}

fn compare(
    dir: &Path,
    case: &str,
    data: &[u8],
    shapes: &[u8],
    expected: &[Key],
) -> Result<(), Error> {
    let data_path = dir.join("data.ttl");
    let shapes_path = dir.join("shapes.ttl");
    std::fs::write(&data_path, data)?;
    std::fs::write(&shapes_path, shapes)?;
    let output = Command::new("pyshacl")
        .args(["-i", "none", "-s"])
        .arg(shapes_path)
        .args(["-f", "turtle"])
        .arg(data_path)
        .output()?;
    let oracle = graph(&output.stdout)
        .and_then(|g| normalize(&g))
        .map_err(|e| {
            Error::Comparison(
                case.into(),
                format!("pySHACL: {e}; {}", String::from_utf8_lossy(&output.stderr)),
            )
        })?;
    let candidate = shifty(data, shapes)
        .map_err(|e| Error::Comparison(case.into(), format!("{e}; pySHACL: {oracle:?}")))?;
    if candidate != oracle {
        return Err(Error::Comparison(
            case.into(),
            format!(
                "validator disagreement; Shifty {candidate:?}; authoritative pySHACL {oracle:?}"
            ),
        ));
    }
    if oracle.results != expected {
        return Err(Error::Comparison(
            case.into(),
            format!("expected {expected:?}, both reported {oracle:?}"),
        ));
    }
    println!(
        "{case}: Shifty = pySHACL; conforms={}, {} results",
        oracle.conforms,
        oracle.results.len()
    );
    Ok(())
}

fn targets(checks: &[u8], extension: &[u8]) -> Result<Vec<u8>, Error> {
    let g = graph(extension)?;
    let mut shapes = checks.to_vec();
    for class in g.subjects_for_predicate_object(RDF_TYPE, OWL_CLASS) {
        if let NamedOrBlankNodeRef::NamedNode(n) = class
            && n.as_str()
                .starts_with("https://w3id.org/open-control/brick#")
        {
            writeln!(
                shapes,
                "\n<urn:oco:check:Class> <http://www.w3.org/ns/shacl#targetNode> {n} ."
            )?;
        }
    }
    Ok(shapes)
}

pub(super) fn run(dir: &Path, sources: &[Vec<u8>; 3], extension: &[u8]) -> Result<(), Error> {
    std::fs::create_dir(dir)?;
    let [brick, unit, quantity] = sources;
    // Each pinned document parses standalone, uses only anonymous []/list
    // nodes and has no base. E is blank-free. Reject new labelled blank nodes
    // rather than allowing a later source to capture a previous source's ID.
    if sources.iter().any(|s| s.windows(2).any(|w| w == b"_:")) {
        return Err(Error::Comparison(
            "closure".into(),
            "labelled blank nodes in pin".into(),
        ));
    }
    let shapes = [brick.as_slice(), b"\n", extension].concat();
    let base = [shapes.as_slice(), b"\n", unit, b"\n", quantity, b"\n"].concat();
    let read = |path: &str| read_file(Path::new(path), 1024 * 1024, None);
    let checks = read("checks/classes.ttl")?;
    compare(
        dir,
        "declarations",
        &base,
        &targets(&checks, extension)?,
        &[],
    )?;
    let metadata = read("tests/declarations/metadata.ttl")?;
    let missing = |path: &str, name: &str| Key {
        focus: "https://w3id.org/open-control/brick#Incomplete_Sensor".into(),
        path: Some(path.into()),
        component: "http://www.w3.org/ns/shacl#QualifiedMinCountConstraintComponent".into(),
        shape: format!("urn:oco:check:{name}"),
    };
    compare(
        dir,
        "metadata",
        &[base.as_slice(), &metadata].concat(),
        &targets(&checks, &[extension, &metadata].concat())?,
        &[
            missing("http://www.w3.org/2000/01/rdf-schema#label", "Label"),
            missing(
                "http://www.w3.org/2004/02/skos/core#definition",
                "Definition",
            ),
        ],
    )?;
    let wrong = Key {
        focus: "urn:test:sensor".into(),
        path: Some("https://brickschema.org/schema/Brick#hasUnit".into()),
        component: "http://www.w3.org/ns/shacl#ClassConstraintComponent".into(),
        shape: "https://brickschema.org/schema/BrickShape#hasUnitShape".into(),
    };
    for (case, expected) in [("valid", &[][..]), ("wrong-unit", &[wrong][..])] {
        let fixture = read(&format!("tests/instances/{case}.ttl"))?;
        compare(
            dir,
            case,
            &[base.as_slice(), &fixture].concat(),
            &shapes,
            expected,
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(body: &str) -> Result<Report, Error> {
        let ttl = format!("@prefix sh: <http://www.w3.org/ns/shacl#> .\n{body}");
        normalize(&graph(ttl.as_bytes())?)
    }

    #[test]
    fn order_messages_and_blank_result_ids_do_not_change_keys() {
        let original = r#"
            [] a sh:ValidationReport ; sh:conforms false ; sh:result _:a, _:b .
            _:a a sh:ValidationResult ; sh:focusNode <urn:a> ; sh:resultPath <urn:p> ;
                sh:sourceConstraintComponent sh:ClassConstraintComponent ; sh:sourceShape <urn:s> .
            _:b a sh:ValidationResult ; sh:focusNode <urn:b> ; sh:resultMessage "one" ;
                sh:sourceConstraintComponent sh:NodeKindConstraintComponent ; sh:sourceShape <urn:t> ."#;
        let baseline = report(original).unwrap();
        assert_eq!(baseline.results.len(), 2);
        assert_eq!(baseline.results[1].path, None);
        let renamed = original
            .replace("_:a, _:b", "_:b, _:a")
            .replace("_:a", "_:z")
            .replace("\"one\"", "\"two\"");
        assert_eq!(baseline, report(&renamed).unwrap());
        for part in ["urn:a", "urn:p", "ClassConstraintComponent", "urn:s"] {
            assert_ne!(
                baseline,
                report(&original.replace(part, "urn:different")).unwrap()
            );
        }
    }

    #[test]
    fn incomplete_or_contradictory_reports_fail_closed() {
        for body in [
            "",
            "[] a sh:ValidationReport .",
            "[] a sh:ValidationReport ; sh:conforms true, false .",
            "[] a sh:ValidationReport ; sh:conforms false .",
            "[] a sh:ValidationReport ; sh:conforms false ; sh:result [ a sh:ValidationResult ] .",
            "[] a sh:ValidationReport ; sh:conforms true . [] a sh:ValidationReport ; sh:conforms true .",
        ] {
            assert!(matches!(report(body), Err(Error::Report(_))), "{body}");
        }
    }

    #[test]
    fn targets_are_local_classes_only() {
        let data = br#"@prefix owl: <http://www.w3.org/2002/07/owl#> .
            @prefix oco: <https://w3id.org/open-control/brick#> .
            oco:A a owl:Class . oco:B a owl:Class . oco:C a owl:ObjectProperty .
            <urn:foreign> a owl:Class ."#;
        let shapes = graph(&targets(b"", data).unwrap()).unwrap();
        assert_eq!(shapes.triples_for_predicate(SH_TARGET_NODE).count(), 2);
    }
}
