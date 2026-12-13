//! Offline parity on identical, source-scoped N-Triples inputs.

use super::{PinError, extension, read_file};
use inputs::Inputs;
use oxrdf::{Graph, NamedOrBlankNodeRef, TermRef};
use oxttl::TurtleParser;
use report::{Origin, Report, normalize};
use shifty_engine::ValidationGraphMode::Data;
use shifty_parse::{Loaded, vocab::*};
use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

#[path = "qualification/inputs.rs"]
mod inputs;
#[path = "qualification/oracle.rs"]
mod oracle;
#[path = "qualification/report.rs"]
mod report;
#[cfg(test)]
#[path = "qualification/tests.rs"]
mod tests;

#[derive(Debug, thiserror::Error)]
pub(super) enum Error {
    #[error("BASE directives are forbidden in qualification inputs")]
    Base,
    #[error("expanded SHACL input exceeds 64 MiB")]
    Size,
    #[error("usage: pins [--check-extension|--write-extension|--qualify scratch-directory]")]
    Usage,
    #[error(transparent)]
    Pins(#[from] PinError),
    #[error(transparent)]
    Extension(#[from] extension::Error),
    #[error("SHACL scratch files or pySHACL invocation: {0}")]
    Io(#[from] std::io::Error),
    #[error("pySHACL stream exceeded {0} bytes")]
    Output(usize),
    #[error("pySHACL exceeded {0:?}")]
    Timeout(Duration),
    #[error("pySHACL stream unavailable")]
    Pipe,
    #[error("invalid SHACL input or report: {0}")]
    Turtle(#[from] oxttl::TurtleParseError),
    #[error("Shifty: {0}")]
    Shifty(String),
    #[error("missing, ambiguous or unsupported SHACL report field: {0}")]
    Report(String),
    #[error("{0}: {1}")]
    Comparison(String, String),
    #[error("positive fixture coverage differs from declared classes: {0:?}")]
    Coverage(Names),
    #[error("missing top-level component failures: {0:?}")]
    Components(Names),
    #[error("expected report: {0}")]
    Expected(#[from] serde_json::Error),
}

fn graph(bytes: &[u8]) -> Result<Graph, Error> {
    Ok(TurtleParser::new()
        .for_reader(bytes)
        .collect::<Result<_, _>>()?)
}

fn load(bytes: &[u8]) -> Result<Loaded, Error> {
    shifty_parse::load_ntriples(bytes).map_err(|e| Error::Shifty(e.to_string()))
}

fn consistent_foci<'a>(
    typed: impl IntoIterator<Item = (&'a oxrdf::Term, usize)>,
    reported: impl IntoIterator<Item = (&'a oxrdf::Term, &'a str)>,
) -> bool {
    let mut counts = std::collections::HashMap::new();
    for (focus, reasons) in typed {
        if reasons == 0 {
            return false;
        }
        counts.entry(focus).or_insert((0, 0, false)).0 += reasons;
    }
    for (focus, component) in reported {
        let Some((_, results, node)) = counts.get_mut(focus) else {
            return false;
        };
        *results += 1;
        *node |= component == "http://www.w3.org/ns/shacl#NodeConstraintComponent";
    }
    // sh:node folds multiple failing conjuncts into one result per value.
    counts.values().all(|&(reasons, results, node)| {
        results > 0 && reasons >= results && (node || reasons == results)
    })
}

fn shifty(data: &Loaded, shapes: &Loaded) -> Result<Report, Error> {
    let parsed = shifty_parse::parse_loaded(shapes);
    if let Some(diagnostic) = parsed.diagnostics.first() {
        return Err(Error::Shifty(diagnostic.to_string()));
    }
    let outcome =
        shifty_engine::validate_graphs_with_mode(&data.graph, &shapes.graph, &parsed.schema, Data)
            .map_err(|e| Error::Shifty(e.to_string()))?;
    // Algebra reasons describe internal paths, not RDF source shapes. Only
    // the RDF report supplies the keys compared with the oracle.
    let rdf = shifty_engine::validate_report_graphs_with_mode(shapes, &data.graph, Data)
        .map_err(|e| Error::Shifty(e.to_string()))?;
    if outcome.conforms != rdf.conforms
        || !consistent_foci(
            outcome
                .violations
                .iter()
                .map(|v| (&v.focus, v.reasons.len())),
            rdf.results.iter().map(|r| (&r.focus, r.component.as_str())),
        )
    {
        return Err(Error::Shifty(format!(
            "typed outcome and RDF report disagree: typed {} {:?}, RDF {} {:?}",
            outcome.conforms,
            outcome
                .violations
                .iter()
                .map(|v| (v.focus.to_string(), v.reasons.len()))
                .collect::<Vec<_>>(),
            rdf.conforms,
            rdf.results
                .iter()
                .map(|r| (r.focus.to_string(), r.component.as_str()))
                .collect::<Vec<_>>()
        )));
    }
    normalize(
        &shifty_engine::report_to_graph(&rdf),
        &shapes.graph,
        &data.graph,
        Origin::Shifty,
    )
}

fn read(path: &str) -> Result<Vec<u8>, Error> {
    Ok(read_file(Path::new(path), 1024 * 1024, None)?)
}

const OCO: &str = "https://w3id.org/open-control/brick#";
const SH: &str = "http://www.w3.org/ns/shacl#";
type Names = BTreeSet<String>;

// Follow only asserted types and upward subclass edges, including zero hops.
fn instance_types<'a>(g: &'a Graph, instance: NamedOrBlankNodeRef<'_>) -> BTreeSet<&'a str> {
    let mut pending: Vec<_> = g
        .objects_for_subject_predicate(instance, RDF_TYPE)
        .collect();
    let mut types = BTreeSet::new();
    while let Some(term) = pending.pop() {
        if let TermRef::NamedNode(class) = term
            && types.insert(class.as_str())
        {
            pending.extend(g.objects_for_subject_predicate(class, RDFS_SUBCLASSOF));
        }
    }
    types
}

fn local_classes(g: &Graph) -> Names {
    g.subjects_for_predicate_object(RDF_TYPE, OWL_CLASS)
        .filter_map(|n| match n {
            NamedOrBlankNodeRef::NamedNode(n) if n.as_str().starts_with(OCO) => Some(n.to_string()),
            _ => None,
        })
        .collect()
}

#[derive(Default)]
struct Coverage {
    inventory: Names,
    failures: Names,
    classes: Names,
    positive: Names,
}

impl Coverage {
    fn inventory(&mut self, g: &Graph) {
        for t in g {
            let Some(p) = t.predicate.as_str().strip_prefix(SH) else {
                continue;
            };
            let name = match p {
                "sparql" => "SPARQL".into(),
                "class" | "datatype" | "nodeKind" | "hasValue" | "in" | "languageIn"
                | "pattern" | "minCount" | "maxCount" | "minInclusive" | "maxInclusive"
                | "minExclusive" | "maxExclusive" | "minLength" | "maxLength" | "not" | "or"
                | "node" | "qualifiedMinCount" | "qualifiedMaxCount" | "and" | "xone"
                | "equals" | "disjoint" | "closed" | "uniqueLang" | "lessThan"
                | "lessThanOrEquals" => format!("{}{}", p[..1].to_uppercase(), &p[1..]),
                _ => continue,
            };
            self.inventory.insert(name);
        }
    }

    fn record(&mut self, r: &Report, fixture: Option<&Graph>) {
        for k in &r.results {
            if let Some(name) = k
                .component
                .strip_prefix(SH)
                .and_then(|s| s.strip_suffix("ConstraintComponent"))
            {
                self.failures.insert(name.to_owned());
            }
        }
        if r.conforms
            && let Some(g) = fixture
        {
            for t in g.triples_for_predicate(RDF_TYPE) {
                if let TermRef::NamedNode(n) = t.object
                    && self.classes.contains(&n.to_string())
                {
                    self.positive.insert(n.to_string());
                }
            }
        }
    }

    fn finish(&self) -> Result<(), Error> {
        let covered = self
            .inventory
            .intersection(&self.failures)
            .collect::<Vec<_>>();
        println!(
            "Parity coverage: {}/{} components {covered:?}",
            covered.len(),
            self.inventory.len()
        );
        println!(
            "Missing components: {:?}",
            self.inventory
                .difference(&self.failures)
                .collect::<Vec<_>>()
        );
        println!(
            "Positive oco: classes: {}/{}; missing: {:?}",
            self.positive.len(),
            self.classes.len(),
            self.classes.difference(&self.positive).collect::<Vec<_>>()
        );
        if self.classes != self.positive {
            return Err(Error::Coverage(
                self.classes
                    .symmetric_difference(&self.positive)
                    .cloned()
                    .collect(),
            ));
        }
        if covered.len() != self.inventory.len() {
            return Err(Error::Components(
                self.inventory.difference(&self.failures).cloned().collect(),
            ));
        }
        Ok(())
    }
}

fn compare(dir: &Path, case: &str, inputs: &Inputs, shapes: &[u8]) -> Result<Report, Error> {
    // The gate creates a private temporary directory and trusts processes
    // running as the same user not to replace files while pySHACL reads them.
    let data = inputs.data();
    let data_path = dir.join("data.nt");
    let shapes_path = dir.join("shapes.nt");
    std::fs::write(&data_path, &data)?;
    std::fs::write(&shapes_path, shapes)?;
    let [stdout, stderr] = oracle::capture(
        Command::new("pyshacl")
            .args(["-i", "none", "-a", "-s"])
            .arg(shapes_path)
            .args(["-f", "nt"])
            .arg(data_path),
        Duration::from_secs(60),
        4 * 1024 * 1024,
    )?;
    let shapes = load(shapes)?;
    let data = load(&data)?;
    let oracle = graph(&stdout)
        .and_then(|g| normalize(&g, &shapes.graph, &data.graph, Origin::Python))
        .map_err(|e| {
            Error::Comparison(
                case.into(),
                format!("pySHACL: {e}; {}", String::from_utf8_lossy(&stderr)),
            )
        })?;
    let candidate = shifty(&data, &shapes)
        .map_err(|e| Error::Comparison(case.into(), format!("{e}; pySHACL: {oracle:?}")))?;
    if candidate != oracle {
        return Err(Error::Comparison(
            case.into(),
            format!("Shifty {candidate:?}; authoritative pySHACL {oracle:?}"),
        ));
    }
    let expected: Report = serde_json::from_slice(&read(&format!("tests/expected/{case}.json"))?)?;
    if oracle != expected {
        return Err(Error::Comparison(
            case.into(),
            format!("expected {expected:?}; both reported {oracle:?}"),
        ));
    }
    println!(
        "{case}: Shifty = pySHACL; conforms={}, {} results",
        oracle.conforms,
        oracle.results.len()
    );
    Ok(oracle)
}

fn targets(checks: &[u8], classes: &Names, invalid: bool) -> Result<Vec<u8>, Error> {
    let mut shapes = Inputs::default();
    shapes.add(checks)?;
    if invalid {
        // Also exercise the nested language constraint as a top-level result.
        shapes
            .add(format!("<urn:oco:check:English> {SH_TARGET_NODE} \"Exemple\"@fr .").as_bytes())?;
    }
    for class in classes {
        shapes.add(format!("<urn:oco:check:Class> {SH_TARGET_NODE} {class} .").as_bytes())?;
    }
    Ok(shapes.shapes())
}

// Target the pinned constraints directly: a failure inside sh:node or
// sh:or alone cannot qualify the component that caused it.
fn boundary_targets(shapes: &[u8]) -> Result<Vec<u8>, Error> {
    let g = graph(shapes)?;
    let mut properties = g.triples_for_predicate(SH_MIN_LENGTH);
    let (Some(property), None) = (properties.next(), properties.next()) else {
        return Err(Error::Report(
            "expected one Brick minLength property".into(),
        ));
    };
    let mut targeted = shapes.to_vec();
    targeted.extend_from_slice(format!(
        "<https://brickschema.org/schema/BrickShape#AzimuthShape> {SH_TARGET_OBJECTS_OF} <https://brickschema.org/schema/Brick#azimuth> .\n\
         <https://brickschema.org/schema/BrickShape#ResolutionShape> {SH_TARGET_OBJECTS_OF} <https://brickschema.org/schema/Brick#resolution> .\n\
         <urn:oco:check:ObjectName> {SH_TARGET_SUBJECTS_OF} <http://data.ashrae.org/bacnet/object-name> .\n\
         <urn:oco:check:ObjectName> {SH_PROPERTY} {} .\n", property.subject
    ).as_bytes());
    Ok(targeted)
}

pub(super) fn run(dir: &Path, sources: &[Vec<u8>; 3], extension: &[u8]) -> Result<(), Error> {
    std::fs::create_dir(dir)?;
    let mut base = Inputs::default();
    base.add(&sources[0])?;
    base.add(extension)?;
    let shapes = base.shapes();
    for input in &sources[1..] {
        base.add(input)?;
    }
    let checks = read("checks/classes.ttl")?;
    let mut coverage = Coverage {
        classes: local_classes(&graph(extension)?),
        ..Coverage::default()
    };
    coverage.inventory(&graph(&shapes)?);
    coverage.inventory(&graph(&checks)?);
    for case in ["declarations", "derived", "metadata", "invalid"] {
        let mut data = base.clone();
        let mut classes = coverage.classes.clone();
        if case != "declarations" {
            let extra = read(&format!("tests/declarations/{case}.ttl"))?;
            data.add(&extra)?;
            classes.extend(local_classes(&graph(&extra)?));
            if case == "invalid" {
                classes.insert(format!("<{OCO}Untyped>"));
                classes.insert("\"literal target\"".into());
            }
        }
        let report = compare(
            dir,
            case,
            &data,
            &targets(&checks, &classes, case == "invalid")?,
        )?;
        coverage.record(&report, None);
    }
    let targeted = boundary_targets(&shapes)?;
    for case in [
        "reading-value",
        "reading-time",
        "bounds",
        "out-of-bounds",
        "valid",
        "signals",
        "measured",
        "equipment",
        "wrong-observation",
        "demand-override",
        "demand-override-multiple-values",
        "wrong-unit",
        "orphan",
        "quantity",
        "disjoint",
        "decks",
        "sparql",
    ] {
        let fixture = read(&format!("tests/instances/{case}.ttl"))?;
        let mut data = base.clone();
        data.add(&fixture)?;
        let active = if matches!(case, "bounds" | "out-of-bounds") {
            &targeted
        } else {
            &shapes
        };
        let report = compare(dir, case, &data, active)?;
        coverage.record(&report, Some(&graph(&fixture)?));
    }
    coverage.finish()
}
