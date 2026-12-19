//! Declaration roles, metadata, references and measured versus computed points.

use super::*;

const CLASS: &str = iri!(owl, "Class");
const SHAPE: &str = iri!(sh, "NodeShape");
const OBJECT: &str = iri!(owl, "ObjectProperty");
const DATA: &str = iri!(owl, "DatatypeProperty");
const INDIVIDUAL: &str = iri!(owl, "NamedIndividual");
const FUNCTION: &str = iri!(oco, "DerivationFunction");
const INPUT: &str = iri!(oco, "inputClass");
const USES: &str = iri!(oco, "derivationFunction");
const DOMAIN: &str = iri!(rdfs, "domain");
const RANGE: &str = iri!(rdfs, "range");
const TAG: &str = iri!(brick, "hasAssociatedTag");
const QUANTITY: &str = iri!(brick, "hasQuantity");
const SUBSTANCE: &str = iri!(brick, "hasSubstance");
const LINK_TYPES: [&str; 4] = [
    OBJECT,
    iri!(owl, "AsymmetricProperty"),
    iri!(owl, "IrreflexiveProperty"),
    iri!(brick, "Relationship"),
];

fn class(graph: &Graph, brick: &Brick, s: &str) -> bool {
    graph.get(s).is_some_and(|n| n.is(CLASS)) || brick.live(s).is_ok()
}

fn metadata(s: &str, n: &Node) -> Result<(), Error> {
    if !n.english(LABEL) {
        return fail(s, Lint::Label);
    }
    if !n.english(DEFINITION) {
        return fail(s, Lint::Definition);
    }
    Ok(())
}

fn class_name(s: &str, name: &str, brick: &Brick) -> Result<(), Error> {
    if name.len() > 64 {
        return fail(s, Lint::Length);
    }
    if !name.split('_').all(|word| {
        word.starts_with(|c: char| c.is_ascii_uppercase())
            && word.bytes().all(|c| c.is_ascii_alphanumeric())
    }) {
        return fail(s, Lint::Name);
    }
    if brick.collision(name) {
        return fail(s, Lint::Collision);
    }
    Ok(())
}

fn property(s: &str, n: &Node, graph: &Graph, brick: &Brick) -> Result<(), Error> {
    if !n
        .one(DOMAIN)
        .and_then(named)
        .is_some_and(|d| class(graph, brick, d))
    {
        return fail(s, Lint::Domain);
    }
    let Some(range) = n.one(RANGE).and_then(named) else {
        return fail(s, Lint::Range);
    };
    if n.is(OBJECT) {
        if range != iri!(brick, "Class")
            && !(range.starts_with(iri!(oco, "")) && class(graph, brick, range))
        {
            return fail(s, Lint::Range);
        }
    } else if !range
        .strip_prefix("http://www.w3.org/2001/XMLSchema#")
        .is_some_and(|x| {
            matches!(
                x,
                "string"
                    | "boolean"
                    | "integer"
                    | "decimal"
                    | "float"
                    | "double"
                    | "dateTime"
                    | "date"
                    | "duration"
                    | "anyURI"
                    | "nonNegativeInteger"
                    | "positiveInteger"
                    | "int"
                    | "long"
            )
        })
    {
        return fail(s, Lint::Range);
    }
    Ok(())
}

fn declaration(s: &str, name: &str, n: &Node, graph: &Graph, brick: &Brick) -> Result<(), Error> {
    let roles = [CLASS, OBJECT, DATA, INDIVIDUAL, iri!(sh, "PropertyShape")];
    let count = roles.iter().filter(|ty| n.is(ty)).count();
    if count > 1 || (n.is(SHAPE) && !n.is(CLASS) && count > 0) {
        return fail(s, Lint::ConflictingTypes);
    }
    if [INPUT, USES].contains(&s) {
        // RDFS domains and ranges would type the linked class IRIs as instances.
        if n.0.contains_key(DOMAIN)
            || n.0.contains_key(RANGE)
            || n.values(TYPE).count() != LINK_TYPES.len()
            || !LINK_TYPES.iter().all(|ty| n.is(ty))
        {
            return fail(s, Lint::LinkDeclaration);
        }
        return metadata(s, n);
    }
    if n.is(CLASS) || n.0.contains_key(PARENT) || n.0.contains_key(TAG) {
        if !n.is(CLASS) || !n.is(SHAPE) {
            return fail(s, Lint::Declaration);
        }
        class_name(s, name, brick)?;
        metadata(s, n)?;
        if !n
            .values(TAG)
            .all(|t| named(t).is_some_and(|tag| brick.tags.contains(tag)))
        {
            return fail(s, Lint::Tag);
        }
    } else if n.is(OBJECT) || n.is(DATA) {
        metadata(s, n)?;
        property(s, n, graph, brick)?;
    } else if n.is(INDIVIDUAL) || n.is(FUNCTION) {
        if !n.is(INDIVIDUAL)
            || !n.is(FUNCTION)
            || !graph.get(FUNCTION).is_some_and(|ty| ty.is(CLASS))
        {
            return fail(s, Lint::FunctionType);
        }
        metadata(s, n)?;
    } else if !n.is(SHAPE) && !n.is(iri!(sh, "PropertyShape")) {
        return fail(s, Lint::Declaration);
    }
    if n.values(TYPE).any(|t| {
        !named(t).is_some_and(|ty| {
            roles.contains(&ty) || ty == SHAPE || (ty == FUNCTION && n.is(INDIVIDUAL))
        })
    }) {
        return fail(s, Lint::ConflictingTypes);
    }
    Ok(())
}

fn references(
    s: &str,
    n: &Node,
    graph: &Graph,
    brick: &Brick,
    resolved: &hierarchy::Edges,
) -> Result<(), Error> {
    for (p, values) in &n.0 {
        if p.starts_with(iri!(oco, "")) {
            let Some(prop) = graph.get(p) else {
                return fail(p, Lint::Dangling);
            };
            if [INPUT, USES].contains(&p.as_str()) {
                // Class targets and cardinalities were checked during the hierarchy walk.
                if !n.is(CLASS)
                    || s == iri!(oco, "DerivedSignal")
                    || !resolved
                        .get(s)
                        .is_some_and(|a| a.contains(iri!(oco, "DerivedSignal")))
                {
                    return fail(s, Lint::LinkSubject);
                }
                continue;
            }
            let Some(range) = prop.one(RANGE).and_then(named) else {
                return fail(p, Lint::Value);
            };
            let Some(domain) = prop.one(DOMAIN).and_then(named) else {
                return fail(p, Lint::Domain);
            };
            let inherits = |id: &str| {
                resolved
                    .get(id)
                    .is_some_and(|parents| parents.contains(domain))
            };
            if !inherits(s)
                && !(n.is(INDIVIDUAL)
                    && n.values(TYPE)
                        .filter_map(named)
                        .any(|ty| ty == domain || inherits(ty)))
            {
                return fail(s, Lint::Domain);
            }
            for v in values {
                let valid = match v {
                    Term::Literal(l) => prop.is(DATA) && l.datatype().as_str() == range,
                    Term::NamedNode(o) => {
                        prop.is(OBJECT)
                            && if range == iri!(brick, "Class") {
                                class(graph, brick, o.as_str())
                            } else {
                                o.as_str().starts_with(iri!(oco, ""))
                                    && graph.get(o.as_str()).is_some_and(|target| {
                                        target.is(INDIVIDUAL) && target.is(range)
                                    })
                            }
                    }
                    _ => false,
                };
                if !valid {
                    return fail(s, Lint::Value);
                }
            }
        } else if n.is(CLASS) && [QUANTITY, SUBSTANCE].contains(&p.as_str()) {
            let allowed = if p == QUANTITY {
                &brick.quantities
            } else {
                &brick.substances
            };
            if !values
                .iter()
                .all(|v| named(v).is_some_and(|iri| allowed.contains(iri)))
            {
                return fail(s, Lint::Measurement(p.clone()));
            }
        } else if ![
            TYPE,
            LABEL,
            DEFINITION,
            iri!(rdfs, "comment"),
            iri!(rdfs, "isDefinedBy"),
        ]
        .contains(&p.as_str())
            && !(n.is(CLASS) && [PARENT, TAG].contains(&p.as_str()))
            && !((n.is(OBJECT) || n.is(DATA)) && [DOMAIN, RANGE].contains(&p.as_str()))
            && !((n.is(SHAPE) || n.is(iri!(sh, "PropertyShape"))) && p.starts_with(iri!(sh, "")))
        {
            return fail(s, Lint::Declaration);
        }
        for o in values.iter().filter_map(named) {
            if o.starts_with(iri!(oco, "")) && !graph.contains_key(o) {
                return fail(o, Lint::Dangling);
            }
        }
    }
    Ok(())
}

pub(super) fn class_rules(
    s: &str,
    ancestors: &BTreeSet<String>,
    graph: &Graph,
    brick: &Brick,
) -> Result<(), Error> {
    const KINDS: [&str; 7] = [
        "Sensor",
        "Status",
        "Setpoint",
        "Command",
        "Parameter",
        "Alarm",
        "Limit",
    ];
    let suffix = s
        .rsplit_once('_')
        .map(|(_, kind)| kind)
        .filter(|kind| KINDS.contains(kind));
    let inherits = |kind: &str| ancestors.contains(&format!("{}{kind}", iri!(brick, "")));
    let n = &graph[s];
    let registry = inherits("Class")
        && !["Point", "Equipment", "Location", "Measurable", "Collection"]
            .into_iter()
            .any(inherits);
    if !registry && !n.0.contains_key(TAG) {
        return fail(s, Lint::Tag);
    }
    if s == iri!(oco, "SoftwareSignal") || ancestors.contains(iri!(oco, "SoftwareSignal")) {
        if suffix.is_some() || KINDS.into_iter().any(inherits) {
            return fail(s, Lint::Suffix);
        }
    } else if (ancestors.contains(iri!(brick, "Point")) || suffix.is_some())
        && !suffix.is_some_and(inherits)
    {
        return fail(s, Lint::Suffix);
    }

    if ancestors.contains(iri!(oco, "DerivedSignal")) {
        let concrete = s != iri!(oco, "DerivedAggregate");
        if (concrete && !n.0.contains_key(INPUT))
            || !n
                .values(INPUT)
                .all(|i| named(i).is_some_and(|id| class(graph, brick, id)))
        {
            return fail(s, Lint::Inputs);
        }
        if (concrete || n.0.contains_key(USES))
            && !n
                .one(USES)
                .and_then(named)
                .and_then(|id| graph.get(id))
                .is_some_and(|f| f.is(FUNCTION) && f.is(INDIVIDUAL))
        {
            return fail(s, Lint::Function);
        }
    }
    Ok(())
}

pub(super) fn validate(graph: &Graph, brick: &Brick, ontology: &str) -> Result<(), Error> {
    for (s, n) in graph {
        if s == ontology || s.starts_with(iri!(brick, "")) {
            continue;
        }
        let Some(name) = s
            .strip_prefix(iri!(oco, ""))
            .filter(|name| !name.is_empty())
        else {
            return fail(s, Lint::Declaration);
        };
        declaration(s, name, n, graph, brick)?;
    }
    let resolved = hierarchy::validate(graph, brick)?;
    for (s, n) in graph {
        if s.starts_with(iri!(oco, "")) {
            references(s, n, graph, brick, &resolved)?;
        }
    }
    Ok(())
}
