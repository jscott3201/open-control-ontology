//! What a module may declare and name: docs/design/modules.md, section 5. Each
//! module's own values are in its entry in `modules.rs`.

use super::modules::{CORE, Module};
use super::terms::{CLASS, DATA, OBJECT, PROPERTY_SHAPE, SHAPE};
use super::{Brick, Error, Graph, Lint, Node, fail, named};

#[cfg(test)]
#[path = "rules/probes.rs"]
mod probes;
#[cfg(test)]
#[path = "rules/shapes.rs"]
mod shapes;
#[cfg(test)]
#[path = "rules/tests.rs"]
mod tests;

/// One module's rule set. The alias, retirement, cycle and disjointness checks,
/// the kind suffixes, the datatype list and the ban on blank nodes have no entry
/// here, because they are the same for every module. `binding` will need more
/// choices than these: it has no import, and its classes have no parent.
#[derive(Debug)]
pub(crate) struct Rules {
    /// The one ontology the header imports. Nothing is fetched: if it is another
    /// module, that module's graph is loaded beside this one.
    pub(super) import: &'static str,
    pub(super) parents: Classes,
    pub(super) domains: Classes,
    pub(super) ranges: Classes,
    pub(super) individuals: Individuals,
    pub(super) tags: Tags,
    /// The shape in `checks/classes.ttl` that states these rules for a class.
    pub(crate) shape: &'static str,
}

/// The upstream classes a module may use in one role. Its own classes and those
/// of the module it imports are always allowed.
#[derive(Debug)]
pub(super) enum Classes {
    /// Any `brick:` class that is neither retired nor an alias.
    Brick,
    /// These, from any namespace in the pinned `Brick.ttl`. One that is missing
    /// there, retired or an alias is still refused.
    Listed(&'static [&'static str]),
}

#[derive(Debug)]
pub(super) enum Individuals {
    /// Of this class only, once the module declares it.
    Of(&'static str),
    /// Of any class the module itself declares.
    #[allow(dead_code, reason = "no shipped module has to use it")]
    OwnClasses,
}

impl Individuals {
    pub(super) fn lint(&self) -> Lint {
        match self {
            Self::Of(_) => Lint::FunctionType,
            Self::OwnClasses => Lint::Individual,
        }
    }
}

/// Where a class needs a Brick tag. A tag that is given must always exist.
#[derive(Debug)]
pub(super) enum Tags {
    /// Everywhere but in a registry: a class under `brick:Class` that is no
    /// point, equipment, location, measurable or collection.
    ExceptRegistries,
    /// Below `brick:Point` and `brick:Equipment`.
    #[allow(dead_code, reason = "no shipped module has to use it")]
    PointsAndEquipment,
}

/// The terms one module may name: its own and those of the module it imports.
#[derive(Clone, Copy)]
pub(super) struct Scope<'a> {
    pub(super) module: &'static Module,
    pub(super) own: &'a Graph,
    pub(super) imported: Option<&'a Graph>,
    pub(super) brick: &'a Brick,
}

impl<'a> Scope<'a> {
    pub(super) fn get(&self, iri: &str) -> Option<&'a Node> {
        self.own
            .get(iri)
            .or_else(|| self.imported.and_then(|graph| graph.get(iri)))
    }

    /// A class of this module or of the one it imports.
    pub(super) fn declares_class(&self, iri: &str) -> bool {
        self.get(iri).is_some_and(|n| n.is(CLASS))
    }

    /// `role` is the use of `class` by `subject`, for the message.
    pub(super) fn allow(
        &self,
        subject: &str,
        role: &'static str,
        classes: &Classes,
        class: &str,
    ) -> Result<(), Error> {
        if self.declares_class(class) {
            return Ok(());
        }
        let found = match classes {
            Classes::Brick => self.brick.live(class),
            Classes::Listed(list) if list.contains(&class) => self.brick.usable(class),
            Classes::Listed(_) => return fail(subject, Lint::Unlisted(role, class.into())),
        };
        found.map_err(|lint| Error::Lint(class.into(), lint))
    }
}

/// `graph` is `module`'s, and `iri` one of the terms it declares.
fn declares(module: &Module, graph: &Graph, iri: &str) -> bool {
    iri.starts_with(module.namespace) && graph.contains_key(iri)
}

/// Keep the modules apart: a term is declared once, and a module names no term
/// of a module it does not import.
pub(super) fn separate(graphs: &[(&'static Module, &Graph)]) -> Result<(), Error> {
    for (i, (module, graph)) in graphs.iter().enumerate() {
        for (other, theirs) in &graphs[i + 1..] {
            if let Some(s) = graph.keys().find(|s| {
                declares(module, graph, s.as_str()) && declares(other, theirs, s.as_str())
            }) {
                return fail(s, Lint::Repeated(module.name, other.name));
            }
        }
    }
    for (module, graph) in graphs {
        for (other, theirs) in graphs {
            if other.iri == module.iri || other.iri == module.rules.import {
                continue;
            }
            for (s, n) in *graph {
                for (p, values) in &n.0 {
                    let objects = values.iter().filter_map(named);
                    if let Some(term) = std::iter::once(p.as_str())
                        .chain(objects)
                        .find(|iri| declares(other, theirs, iri))
                    {
                        let lint = Lint::Foreign(module.name, term.into(), other.name);
                        return fail(s, lint);
                    }
                }
            }
        }
    }
    Ok(())
}

/// The rules that apply to each term outside `core`, whose bytes and revision 1
/// rules stay as they are.
pub(super) fn outside_core(scope: &Scope, s: &str, name: &str, n: &Node) -> Result<(), Error> {
    let module = scope.module;
    if module.iri == CORE.iri {
        return Ok(());
    }
    if scope.brick.collision(name) {
        return fail(s, Lint::Repeated(module.name, "Brick"));
    }
    if n.one(iri!(rdfs, "isDefinedBy")).and_then(named) != Some(module.iri) {
        return fail(s, Lint::DefinedBy(module.iri));
    }
    shape(scope, s, n)
}

/// What a shape targets and which classes it names. A target is a class or a
/// relation that the module declares, so loading the module cannot make a graph
/// invalid that uses none of its terms. A class that is a shape too is an implicit
/// target, and `terms::validate` takes declarations in the module's own names only.
fn shape(scope: &Scope, s: &str, n: &Node) -> Result<(), Error> {
    let own = |iri: &str, types: &[&str]| {
        let term = scope.own.get(iri);
        term.is_some_and(|n| types.iter().any(|ty| n.is(ty)))
    };
    let is_shape = |n: &Node| n.is(SHAPE) || n.is(PROPERTY_SHAPE);
    for (p, values) in &n.0 {
        let Some(p) = p.strip_prefix(iri!(sh, "")) else {
            continue;
        };
        for value in values {
            let iri = named(value).unwrap_or_default();
            let found = match p {
                "targetClass" if own(iri, &[CLASS]) => Ok(()),
                "targetSubjectsOf" | "targetObjectsOf" if own(iri, &[OBJECT, DATA]) => Ok(()),
                _ if p.starts_with("target") => {
                    return fail(s, Lint::Target(format!("sh:{p} {value}")));
                }
                "class" if scope.declares_class(iri) => Ok(()),
                "class" => scope.brick.usable(iri),
                "node" | "not" | "qualifiedValueShape" if scope.get(iri).is_some_and(is_shape) => {
                    Ok(())
                }
                "node" | "not" | "qualifiedValueShape" => scope.brick.shape(iri),
                _ if scope.brick.has_class(iri) => scope.brick.usable(iri),
                _ => Ok(()),
            };
            found.map_err(|lint| match lint {
                Lint::Parent => Error::Lint(s.into(), Lint::Unknown(format!("sh:{p} {value}"))),
                lint => Error::Lint(iri.into(), lint),
            })?;
        }
    }
    Ok(())
}
