//! Index verified Brick and QUDT terms; traverse named superclasses iteratively.

use super::*;
use oxrdf::Triple;

type Names = BTreeSet<String>;
pub(super) type Edges = BTreeMap<String, Names>;

#[derive(Default)]
pub(crate) struct Brick {
    occupied: Names,
    classes: Names,
    shapes: Names,
    aliases: Names,
    retired: Names,
    retired_quantities: Names,
    pub(super) tags: Names,
    pub(super) substances: Names,
    pub(super) quantities: Names,
    parents: Edges,
    disjoint: Vec<Names>,
    disjoint_sets: Names,
    members: BTreeMap<String, String>,
    first: BTreeMap<String, String>,
    rest: BTreeMap<String, String>,
}

fn is_true(value: &Term) -> bool {
    matches!(value, Term::Literal(l)
        if l.datatype().as_str() == "http://www.w3.org/2001/XMLSchema#boolean"
            && matches!(l.value(), "true" | "1"))
}

impl Brick {
    pub(crate) fn index_quantity(&mut self, t: Triple) {
        let NamedOrBlankNode::NamedNode(subject) = t.subject else {
            return;
        };
        let s = subject.as_str();
        // Either graph can declare retirement before or after the type.
        if t.predicate.as_str() == "http://qudt.org/schema/qudt/deprecated" && is_true(&t.object) {
            self.retired_quantities.insert(s.into());
            self.quantities.remove(s);
        } else if t.predicate.as_str() == TYPE
            && named(&t.object) == Some("http://qudt.org/schema/qudt/QuantityKind")
            && !self.retired_quantities.contains(s)
        {
            self.quantities.insert(s.into());
        }
    }

    pub(crate) fn index(&mut self, t: Triple) {
        let p = t.predicate.as_str();
        let s = match &t.subject {
            NamedOrBlankNode::NamedNode(n) => {
                if let Some(local) = n.as_str().strip_prefix(iri!(brick, "")) {
                    self.occupied.insert(local.into());
                }
                n.as_str()
            }
            // Anonymous nodes participate only in disjoint sets and their lists.
            NamedOrBlankNode::BlankNode(b)
                if [iri!(rdf, "first"), iri!(rdf, "rest"), iri!(owl, "members")].contains(&p)
                    || (p == TYPE && named(&t.object) == Some(iri!(owl, "AllDisjointClasses"))) =>
            {
                b.as_str()
            }
            NamedOrBlankNode::BlankNode(_) => return,
        };
        let o = named(&t.object);
        if p == TYPE {
            if o == Some(iri!(owl, "AllDisjointClasses")) {
                self.disjoint_sets.insert(s.into());
            } else if o == Some(iri!(owl, "Class")) || o == Some(iri!(rdfs, "Class")) {
                self.classes.insert(s.into());
            } else if o == Some(terms::SHAPE) {
                self.shapes.insert(s.into());
            } else if o == Some(iri!(brick, "Tag")) {
                self.tags.insert(s.into());
            } else if o == Some(iri!(brick, "Substance")) && !self.retired.contains(s) {
                self.substances.insert(s.into());
            }
        } else if p == iri!(brick, "aliasOf") {
            self.aliases.insert(s.into());
        } else if p == iri!(brick, "deprecation")
            || (p == iri!(owl, "deprecated") && is_true(&t.object))
        {
            // Brick.ttl 5699–5705 explicitly derives the latter from the former.
            self.retired.insert(s.into());
            self.substances.remove(s);
        } else if [PARENT, iri!(owl, "equivalentClass")].contains(&p) {
            if let Some(o) = o {
                self.parents.entry(s.into()).or_default().insert(o.into());
                if p != PARENT {
                    self.parents.entry(o.into()).or_default().insert(s.into());
                }
            }
        } else if p == iri!(owl, "disjointWith") {
            if let Some(o) = o {
                self.disjoint.push(Names::from([s.into(), o.into()]));
            }
        } else if p == iri!(rdf, "first") {
            if let Some(o) = o {
                self.first.insert(s.into(), o.into());
            }
        } else if p == iri!(owl, "members") || p == iri!(rdf, "rest") {
            let id = match &t.object {
                Term::NamedNode(n) => n.as_str(),
                Term::BlankNode(b) => b.as_str(),
                _ => return,
            };
            if p == iri!(owl, "members") {
                self.members.insert(s.into(), id.into());
            } else {
                self.rest.insert(s.into(), id.into());
            }
        }
    }

    /// A class of the pinned `Brick.ttl`, whatever its namespace, that is neither
    /// retired nor an alias.
    pub(super) fn usable(&self, s: &str) -> Result<(), Lint> {
        if self.retired.contains(s) {
            return Err(Lint::Deprecated);
        }
        if self.aliases.contains(s) {
            return Err(Lint::Alias);
        }
        if !self.classes.contains(s) {
            return Err(Lint::Parent);
        }
        Ok(())
    }

    pub(super) fn has_class(&self, s: &str) -> bool {
        self.classes.contains(s)
    }

    /// A node shape of the pinned `Brick.ttl`. If it is a class too, as most are,
    /// it must be usable.
    pub(super) fn shape(&self, s: &str) -> Result<(), Lint> {
        if self.shapes.contains(s) && !self.has_class(s) {
            return Ok(());
        }
        self.usable(s)
    }

    pub(super) fn live(&self, s: &str) -> Result<(), Lint> {
        self.usable(s)?;
        if !s.starts_with(iri!(brick, "")) {
            return Err(Lint::Parent);
        }
        Ok(())
    }

    pub(super) fn collision(&self, local: &str) -> bool {
        self.occupied.contains(local)
    }

    fn conflicts(&self, ancestors: &Names) -> bool {
        if self.disjoint.iter().any(|pair| pair.is_subset(ancestors)) {
            return true;
        }
        self.disjoint_sets
            .iter()
            .filter_map(|set| self.members.get(set))
            .any(|head| {
                let mut seen = HashSet::new();
                let mut hits = HashSet::new();
                let mut cursor = head;
                while seen.insert(cursor) {
                    if let Some(item) = self.first.get(cursor)
                        && ancestors.contains(item)
                    {
                        hits.insert(item);
                    }
                    let Some(next) = self.rest.get(cursor) else {
                        break;
                    };
                    cursor = next;
                }
                hits.len() > 1
            })
    }
}

fn ancestors(start: &str, edges: &Edges) -> Names {
    let mut todo = vec![start];
    let mut seen = Names::new();
    while let Some(s) = todo.pop() {
        if seen.insert(s.into()) {
            todo.extend(edges.get(s).into_iter().flatten().map(String::as_str));
        }
    }
    seen
}

// Each entry requires a domain rationale here in review. The valve edge is deferred.
const REVIEWED: &[(&str, &str)] = &[];

pub(super) fn validate(scope: &Scope) -> Result<Edges, Error> {
    check(scope, REVIEWED)
}

pub(super) fn check(scope: &Scope, reviewed: &[(&str, &str)]) -> Result<Edges, Error> {
    let (graph, brick) = (scope.own, scope.brick);
    let mut edges = brick.parents.clone();
    // The imported module was checked under its own rules.
    for (s, node) in scope.imported.into_iter().flatten() {
        let parents = node.values(PARENT).filter_map(named).map(str::to_owned);
        edges.entry(s.clone()).or_default().extend(parents);
    }
    let mut additions = Vec::new();
    for (s, node) in graph {
        if s.starts_with(iri!(brick, "")) {
            brick.live(s).map_err(|e| Error::Lint(s.clone(), e))?;
            if node.0.len() != 1 || !node.0.contains_key(PARENT) {
                return fail(s, Lint::UnreviewedEdge);
            }
            for term in node.values(PARENT) {
                let Some(parent) = named(term) else {
                    return fail(s, Lint::Parent);
                };
                brick
                    .live(parent)
                    .map_err(|e| Error::Lint(parent.into(), e))?;
                if !reviewed.contains(&(s, parent)) {
                    return fail(s, Lint::UnreviewedEdge);
                }
                if ancestors(s, &edges).contains(parent) {
                    return fail(s, Lint::RedundantEdge);
                }
                if ancestors(parent, &edges).contains(s) {
                    return fail(s, Lint::Cycle);
                }
                edges.entry(s.clone()).or_default().insert(parent.into());
                additions.push((s, parent));
            }
        }
    }
    for (s, parent) in additions {
        for class in &brick.classes {
            let all = ancestors(class, &edges);
            if all.contains(s) && brick.conflicts(&all) {
                return fail(class, Lint::Disjoint);
            }
        }
        // Equivalence can lead back to s. Exclude this edge for the whole walk.
        if let Some(ps) = edges.get_mut(s) {
            ps.remove(parent);
        }
        if ancestors(s, &edges).contains(parent) {
            return fail(s, Lint::RedundantEdge);
        }
        edges.entry(s.clone()).or_default().insert(parent.into());
    }

    // Resolve parent dependencies without recursion, even on a cyclic input.
    let mut pending = Edges::new();
    let mut children = Edges::new();
    for (s, node) in graph {
        if !node.is(iri!(owl, "Class")) {
            continue;
        }
        let parents = pending.entry(s.clone()).or_default();
        for term in node.values(PARENT) {
            let Some(p) = named(term) else {
                return fail(s, Lint::Parent);
            };
            if !graph.get(p).is_some_and(|n| n.is(iri!(owl, "Class"))) {
                scope.allow(s, "parent", &scope.module.rules.parents, p)?;
            } else {
                children.entry(p.into()).or_default().insert(s.clone());
            }
            parents.insert(p.into());
        }
        if parents.is_empty() {
            return fail(s, Lint::Parent);
        }
        let required = match s.as_str() {
            iri!(oco, "SoftwareSignal") => Some(iri!(brick, "Point")),
            iri!(oco, "DerivedSignal") => Some(iri!(oco, "SoftwareSignal")),
            iri!(oco, "DerivedAggregate") => Some(iri!(oco, "DerivedSignal")),
            _ => None,
        };
        if required.is_some_and(|p| !parents.contains(p)) {
            return fail(s, Lint::SignalParent);
        }
    }
    let mut ready: Vec<_> = pending
        .iter()
        .filter(|(_, ps)| ps.iter().all(|p| !pending.contains_key(p)))
        .map(|(s, _)| s.clone())
        .collect();
    let domains: Names = graph
        .values()
        .filter_map(|n| {
            n.one(iri!(rdfs, "domain"))
                .and_then(named)
                .map(str::to_owned)
        })
        .collect();
    let mut resolved = Edges::new();
    while let Some(s) = ready.pop() {
        let Some(ps) = pending.remove(&s) else {
            continue;
        };
        let mut all = Names::new();
        for p in &ps {
            if let Some(known) = resolved.get(p) {
                all.extend(known.iter().cloned());
            } else {
                all.extend(ancestors(p, &edges));
            }
        }
        if brick.conflicts(&all) {
            return fail(&s, Lint::Disjoint);
        }
        terms::class_rules(&s, &all, scope)?;
        // Retain local ancestors only when used for a domain or derivation.
        if s == iri!(oco, "DerivedSignal")
            || s == iri!(oco, "SoftwareSignal")
            || domains.contains(&s)
        {
            all.insert(s.clone());
        }
        for child in children.get(&s).into_iter().flatten() {
            if pending
                .get(child)
                .is_some_and(|ps| ps.iter().all(|p| !pending.contains_key(p)))
            {
                ready.push(child.clone());
            }
        }
        resolved.insert(s, all);
    }
    if let Some((s, _)) = pending.first_key_value() {
        return fail(s, Lint::Cycle);
    }
    Ok(resolved)
}
