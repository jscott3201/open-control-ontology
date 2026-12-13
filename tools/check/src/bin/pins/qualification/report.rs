//! Canonical top-level result multisets, independent of report-local blank IDs.

use super::{Error, Graph};
use oxrdf::{NamedNodeRef, NamedOrBlankNodeRef as Node, TermRef as Term, vocab::xsd};
use serde::Deserialize;
use shifty_parse::vocab::*;
use std::collections::BTreeSet;

#[derive(Debug, Deserialize, Eq, PartialEq, Ord, PartialOrd)]
#[serde(deny_unknown_fields)]
pub(super) struct Key {
    focus: String,
    pub(super) path: Option<String>,
    pub component: String,
    pub(super) shape: String,
    severity: String,
    pub(super) value: Option<String>,
}

#[derive(Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub(super) struct Report {
    pub conforms: bool,
    pub results: Vec<Key>,
}

fn node(t: Term<'_>) -> Result<Node<'_>, Error> {
    match t {
        Term::NamedNode(n) => Ok(n.into()),
        Term::BlankNode(n) => Ok(n.into()),
        _ => Err(Error::Report(t.to_string())),
    }
}

fn optional<'g>(g: &'g Graph, s: Node<'_>, p: NamedNodeRef<'_>) -> Result<Option<Term<'g>>, Error> {
    let mut values = g.objects_for_subject_predicate(s, p);
    let value = values.next();
    if values.next().is_some() {
        return Err(Error::Report(p.to_string()));
    }
    Ok(value)
}

fn one<'g>(g: &'g Graph, s: Node<'_>, p: NamedNodeRef<'_>) -> Result<Term<'g>, Error> {
    optional(g, s, p)?.ok_or_else(|| Error::Report(p.to_string()))
}

fn path(g: &Graph, term: Term<'_>, depth: usize) -> Result<String, Error> {
    if depth > 32 {
        return Err(Error::Report("recursive path".into()));
    }
    if term.is_named_node() {
        return Ok(term.to_string());
    }
    let id = node(term)?;
    let mut parts = g.triples_for_subject(id);
    let first = parts
        .next()
        .ok_or_else(|| Error::Report("empty path".into()))?;
    if parts.next().is_none() {
        for (p, name) in [
            (SH_INVERSE_PATH, "inverse"),
            (SH_ZERO_OR_MORE_PATH, "zeroOrMore"),
            (SH_ONE_OR_MORE_PATH, "oneOrMore"),
            (SH_ZERO_OR_ONE_PATH, "zeroOrOne"),
        ] {
            if first.predicate == p {
                return Ok(format!("{name}({})", path(g, first.object, depth + 1)?));
            }
        }
    }
    let alt = optional(g, id, SH_ALTERNATIVE_PATH)?;
    let mut current = alt.unwrap_or(term);
    let mut children = Vec::new();
    while current != Term::NamedNode(RDF_NIL) {
        if children.len() >= 256 {
            return Err(Error::Report("cyclic or long path".into()));
        }
        let cell = node(current)?;
        children.push(path(g, one(g, cell, RDF_FIRST)?, depth + 1)?);
        current = one(g, cell, RDF_REST)?;
    }
    if children.len() < 2 {
        return Err(Error::Report("short path list".into()));
    }
    let kind = if alt.is_some() {
        children.sort();
        "alternative"
    } else {
        "sequence"
    };
    Ok(format!("{kind}({})", children.join(",")))
}

// Preserve RDF list order through first/rest. Ignore presentation metadata
// only for shape keys; values retain their entire rooted description.
fn signature<'a>(
    g: &'a Graph,
    mut term: Term<'a>,
    shape: bool,
    budget: &mut usize,
    depth: usize,
) -> Result<String, Error> {
    // Stream ordinary two-triple list cells in sorted predicate order. List
    // length consumes the shared budget, not the nested-description depth.
    let mut prefix = String::new();
    let mut cells = 0;
    while term.is_blank_node() {
        if depth > 64 || *budget == 0 {
            return Err(Error::Report("recursive or large blank node".into()));
        }
        *budget -= 1;
        let id = node(term)?;
        if g.triples_for_subject(id).take(3).count() != 2 {
            break;
        }
        let (Some(first), Some(rest)) = (optional(g, id, RDF_FIRST)?, optional(g, id, RDF_REST)?)
        else {
            break;
        };
        let item = signature(g, first, shape, budget, depth + 1)?;
        prefix.push_str(&format!("[{RDF_FIRST} {item}; {RDF_REST} "));
        cells += 1;
        term = rest;
    }
    let tail = if term.is_blank_node() {
        properties_signature(g, term, shape, budget, depth)?
    } else {
        term.to_string()
    };
    if cells == 0 {
        return Ok(tail);
    }
    prefix.push_str(&tail);
    prefix.push_str(&"]".repeat(cells));
    Ok(prefix)
}

fn properties_signature(
    g: &Graph,
    term: Term<'_>,
    shape: bool,
    budget: &mut usize,
    depth: usize,
) -> Result<String, Error> {
    let mut properties = Vec::new();
    for t in g.triples_for_subject(node(term)?) {
        let p = t.predicate;
        if shape
            && (p == SH_MESSAGE
                || matches!(
                    p.as_str(),
                    "http://www.w3.org/ns/shacl#name"
                        | "http://www.w3.org/ns/shacl#description"
                        | "http://www.w3.org/2004/02/skos/core#definition"
                ))
        {
            continue;
        }
        let value = if shape && p == SH_PATH {
            path(g, t.object, 0)?
        } else {
            signature(g, t.object, shape, budget, depth + 1)?
        };
        properties.push(format!("{p} {value}"));
    }
    if properties.is_empty() {
        return Err(Error::Report("unresolved blank node".into()));
    }
    properties.sort();
    Ok(format!("[{}]", properties.join("; ")))
}

fn owners(
    g: &Graph,
    shape: Term<'_>,
    depth: usize,
    names: &mut BTreeSet<String>,
) -> Result<(), Error> {
    if depth > 32 {
        return Err(Error::Report("recursive shape ownership".into()));
    }
    for p in [SH_PROPERTY, SH_NODE] {
        for parent in g.subjects_for_predicate_object(p, shape) {
            match parent {
                Node::NamedNode(n) => {
                    names.insert(n.to_string());
                }
                Node::BlankNode(n) => owners(g, n.into(), depth + 1, names)?,
            }
        }
    }
    Ok(())
}

fn owned(g: &Graph, shape: Term<'_>, description: &str) -> Result<String, Error> {
    let mut names = BTreeSet::new();
    owners(g, shape, 0, &mut names)?;
    if names.is_empty() {
        return Err(Error::Report(format!("no owner: {description}")));
    }
    Ok(format!(
        "{} {description}",
        names.into_iter().collect::<Vec<_>>().join(",")
    ))
}

pub(super) enum Origin {
    Shifty,
    Python,
}

fn source(
    report: &Graph,
    shapes: &Graph,
    data: &Graph,
    focus: Term<'_>,
    term: Term<'_>,
    origin: &Origin,
) -> Result<String, Error> {
    if term.is_named_node() {
        return Ok(term.to_string());
    }
    if !term.is_blank_node() {
        return Err(Error::Report("sourceShape".into()));
    }
    // Shifty retains the Loaded graph's exact node, not a new report ID.
    if matches!(origin, Origin::Shifty) {
        return owned(shapes, term, &signature(shapes, term, true, &mut 4096, 0)?);
    }
    // pySHACL copies only outgoing triples. Recover ownership by matching the
    // whole description, never by the reported path alone.
    let description = signature(report, term, true, &mut 4096, 0)?;
    let mut matches = BTreeSet::new();
    let mut all_direct = true;
    let mut applicable = BTreeSet::new();
    let types = match focus {
        Term::NamedNode(point) => super::instance_types(data, point.into()),
        _ => BTreeSet::new(),
    };
    let reported_path = optional(report, node(term)?, SH_PATH)?
        .map(|t| path(report, t, 0))
        .transpose()?;
    for p in [SH_PROPERTY, SH_NODE] {
        for t in shapes
            .triples_for_predicate(p)
            .filter(|t| t.object.is_blank_node())
        {
            let candidate = optional(shapes, node(t.object)?, SH_PATH)?
                .map(|v| path(shapes, v, 0))
                .transpose()?;
            // Reject incompatible datatypes before descending into unrelated
            // long sh:in lists on the same path (notably brick:value).
            if candidate == reported_path
                && optional(shapes, node(t.object)?, SH_DATATYPE)?
                    == optional(report, node(term)?, SH_DATATYPE)?
                && optional(shapes, node(t.object)?, SH_IN)?.is_some()
                    == optional(report, node(term)?, SH_IN)?.is_some()
                && signature(shapes, t.object, true, &mut 4096, 0)? == description
            {
                let key = owned(shapes, t.object, &description)?;
                if p == SH_PROPERTY
                    && let Node::NamedNode(owner) = t.subject
                    && key == format!("{owner} {description}")
                    && shapes
                        .subjects_for_predicate_object(SH_PROPERTY, owner)
                        .next()
                        .is_none()
                    && ![owner.into(), node(t.object)?].into_iter().any(|subject| {
                        shapes.triples_for_subject(subject).any(|triple| {
                            triple
                                .predicate
                                .as_str()
                                .starts_with("http://www.w3.org/ns/shacl#target")
                        })
                    })
                {
                    if types.contains(owner.as_str())
                        && shapes
                            .objects_for_subject_predicate(owner, RDF_TYPE)
                            .any(|ty| {
                                ty == Term::NamedNode(OWL_CLASS)
                                    || ty == Term::NamedNode(RDFS_CLASS)
                            })
                    {
                        applicable.insert(key.clone());
                    }
                } else {
                    all_direct = false;
                }
                matches.insert(key);
            }
        }
    }
    // A node shape used only through sh:node (e.g. VirtualMeterShape)
    // cannot produce a top-level property result. A named owner reached via
    // sh:property can, so it blocks narrowing. With no explicit targets
    // require a unique implicit class target in the focus's type ancestry.
    if matches.len() > 1 && all_direct {
        matches = applicable;
    }
    if matches.len() != 1 {
        return Err(Error::Report(format!(
            "{} owners for {description}",
            matches.len()
        )));
    }
    matches.pop_first().ok_or(Error::Report(description))
}

pub(super) fn normalize(
    g: &Graph,
    shapes: &Graph,
    data: &Graph,
    origin: Origin,
) -> Result<Report, Error> {
    let mut roots = g.subjects_for_predicate_object(RDF_TYPE, SH_VALIDATION_REPORT);
    let (Some(root), None) = (roots.next(), roots.next()) else {
        return Err(Error::Report("ValidationReport".into()));
    };
    let conforms = match one(g, root, SH_CONFORMS)? {
        Term::Literal(l) if l.datatype() == xsd::BOOLEAN => match l.value() {
            "true" | "1" => true,
            "false" | "0" => false,
            _ => return Err(Error::Report(l.to_string())),
        },
        _ => return Err(Error::Report("conforms".into())),
    };
    let mut results = Vec::new();
    let paths = match origin {
        Origin::Shifty => shapes,
        Origin::Python => g,
    };
    let values = match origin {
        Origin::Shifty => data,
        Origin::Python => g,
    };
    for t in g.objects_for_subject_predicate(root, SH_RESULT) {
        let id = node(t)?;
        if !g
            .objects_for_subject_predicate(id, RDF_TYPE)
            .any(|v| v == Term::NamedNode(SH_VALIDATION_RESULT))
        {
            return Err(Error::Report("ValidationResult".into()));
        }
        let iri = |p: NamedNodeRef<'_>| match one(g, id, p)? {
            Term::NamedNode(n) => Ok(n.as_str().to_owned()),
            _ => Err(Error::Report(p.to_string())),
        };
        let focus = one(g, id, SH_FOCUS_NODE)?;
        results.push(Key {
            focus: signature(values, focus, false, &mut 4096, 0)?,
            path: optional(g, id, SH_RESULT_PATH)?
                .map(|v| path(paths, v, 0))
                .transpose()?,
            component: iri(SH_SOURCE_CONSTRAINT_COMPONENT)?,
            shape: source(
                g,
                shapes,
                data,
                focus,
                one(g, id, SH_SOURCE_SHAPE)?,
                &origin,
            )?,
            severity: iri(SH_RESULT_SEVERITY)?,
            value: optional(g, id, SH_VALUE)?
                .map(|v| signature(values, v, false, &mut 4096, 0))
                .transpose()?,
        });
    }
    if conforms != results.is_empty() {
        return Err(Error::Report("conforms contradicts results".into()));
    }
    results.sort();
    Ok(Report { conforms, results })
}
