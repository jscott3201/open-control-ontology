//! Declaration roles, metadata, references and measured versus computed points.

use super::rules::{Individuals, Tags};
use super::*;

pub(super) const CLASS: &str = iri!(owl, "Class");
pub(super) const SHAPE: &str = iri!(sh, "NodeShape");
pub(super) const PROPERTY_SHAPE: &str = iri!(sh, "PropertyShape");
pub(super) const OBJECT: &str = iri!(owl, "ObjectProperty");
pub(super) const DATA: &str = iri!(owl, "DatatypeProperty");
pub(super) const INDIVIDUAL: &str = iri!(owl, "NamedIndividual");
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

fn class(scope: &Scope, s: &str) -> bool {
    scope.declares_class(s) || scope.brick.live(s).is_ok()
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

fn property(s: &str, n: &Node, scope: &Scope) -> Result<(), Error> {
    let rules = &scope.module.rules;
    let Some(domain) = n.one(DOMAIN).and_then(named) else {
        return fail(s, Lint::Domain);
    };
    scope
        .allow(s, "domain", &rules.domains, domain)
        .or_else(|e| revision_1(scope, s, Lint::Domain, e))?;
    let Some(range) = n.one(RANGE).and_then(named) else {
        return fail(s, Lint::Range);
    };
    if n.is(OBJECT) {
        scope
            .allow(s, "range", &rules.ranges, range)
            .or_else(|e| revision_1(scope, s, Lint::Range, e))?;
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

/// `core` keeps its revision 1 messages. The others name the class at fault.
fn revision_1(scope: &Scope, s: &str, lint: Lint, error: Error) -> Result<(), Error> {
    if scope.module.iri == modules::CORE.iri {
        return fail(s, lint);
    }
    Err(error)
}

fn declaration(s: &str, name: &str, n: &Node, scope: &Scope) -> Result<(), Error> {
    let brick = scope.brick;
    // The types that make a term an individual. Whether this module declares
    // the class is checked below, so that a term with another gets its message.
    let individuals = &scope.module.rules.individuals;
    let instance_of = |ty: &str| match individuals {
        Individuals::Of(class) => ty == *class,
        Individuals::OwnClasses => scope.declares_class(ty),
    };
    let classes: Vec<_> = n
        .values(TYPE)
        .filter_map(named)
        .filter(|ty| instance_of(ty))
        .collect();
    let roles = [CLASS, OBJECT, DATA, INDIVIDUAL, PROPERTY_SHAPE];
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
        property(s, n, scope)?;
    } else if n.is(INDIVIDUAL) || !classes.is_empty() {
        let [class] = classes[..] else {
            return fail(s, individuals.lint());
        };
        if !n.is(INDIVIDUAL) || !scope.own.get(class).is_some_and(|ty| ty.is(CLASS)) {
            return fail(s, individuals.lint());
        }
        metadata(s, n)?;
    } else if !n.is(SHAPE) && !n.is(PROPERTY_SHAPE) {
        return fail(s, Lint::Declaration);
    }
    if n.values(TYPE).any(|t| {
        !named(t).is_some_and(|ty| {
            roles.contains(&ty) || ty == SHAPE || (classes.contains(&ty) && n.is(INDIVIDUAL))
        })
    }) {
        return fail(s, Lint::ConflictingTypes);
    }
    Ok(())
}

fn references(s: &str, n: &Node, scope: &Scope, resolved: &hierarchy::Edges) -> Result<(), Error> {
    let brick = scope.brick;
    let local = scope.module.namespace;
    for (p, values) in &n.0 {
        if p.starts_with(local) {
            let Some(prop) = scope.get(p) else {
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
                                class(scope, o.as_str())
                            } else {
                                o.as_str().starts_with(local)
                                    && scope.get(o.as_str()).is_some_and(|target| {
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
            && !((n.is(SHAPE) || n.is(PROPERTY_SHAPE)) && p.starts_with(iri!(sh, "")))
        {
            return fail(s, Lint::Declaration);
        }
        for o in values.iter().filter_map(named) {
            if o.starts_with(local) && scope.get(o).is_none() {
                return fail(o, Lint::Dangling);
            }
        }
    }
    Ok(())
}

pub(super) fn class_rules(
    s: &str,
    ancestors: &BTreeSet<String>,
    scope: &Scope,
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
    let n = &scope.own[s];
    let tagged = match scope.module.rules.tags {
        Tags::ExceptRegistries => {
            !inherits("Class")
                || ["Point", "Equipment", "Location", "Measurable", "Collection"]
                    .into_iter()
                    .any(inherits)
        }
        Tags::PointsAndEquipment => ["Point", "Equipment"].into_iter().any(inherits),
    };
    if tagged && !n.0.contains_key(TAG) {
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
                .all(|i| named(i).is_some_and(|id| class(scope, id)))
        {
            return fail(s, Lint::Inputs);
        }
        if (concrete || n.0.contains_key(USES))
            && !n
                .one(USES)
                .and_then(named)
                .and_then(|id| scope.get(id))
                .is_some_and(|f| f.is(FUNCTION) && f.is(INDIVIDUAL))
        {
            return fail(s, Lint::Function);
        }
    }
    Ok(())
}

pub(super) fn validate(scope: &Scope) -> Result<(), Error> {
    let local = scope.module.namespace;
    for (s, n) in scope.own {
        if s == scope.module.iri || s.starts_with(iri!(brick, "")) {
            continue;
        }
        let Some(name) = s.strip_prefix(local).filter(|name| !name.is_empty()) else {
            return fail(s, Lint::Declaration);
        };
        rules::outside_core(scope, s, name, n)?;
        declaration(s, name, n, scope)?;
    }
    let resolved = hierarchy::validate(scope)?;
    for (s, n) in scope.own {
        if s.starts_with(local) {
            references(s, n, scope, &resolved)?;
        }
    }
    Ok(())
}
