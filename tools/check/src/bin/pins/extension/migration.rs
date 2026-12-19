//! One record per module of the terms it no longer declares, for a site that
//! stores their IRIs: docs/design/modules.md, section 5. An author writes the
//! entries. The check finds the removed terms, so none is missing or made up.

use super::modules::{Built, Module, Released, ReleasedModule, at, json};
use super::terms::{CLASS, DATA, INDIVIDUAL, OBJECT};
use super::{Brick, Error, Graph, Lint, MAX_OUTPUT};
use crate::{PinError, read_file};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::Path;

#[cfg(test)]
#[path = "migration/tests.rs"]
mod tests;

const REVISION: u32 = 1;

#[derive(Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Record {
    revision: u32,
    module: String,
    /// The module's version in the release before this step, or null if this is
    /// its first one.
    from: Option<String>,
    to: String,
    renamed: Vec<Successor>,
    replaced: Vec<Successor>,
    moved: Vec<Move>,
    retired: Vec<Retired>,
}

#[derive(Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(deny_unknown_fields)]
struct Successor {
    from: String,
    to: String,
}

#[derive(Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(deny_unknown_fields)]
struct Move {
    iri: String,
    /// The name of the module that declares the term now.
    to: String,
}

#[derive(Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(deny_unknown_fields)]
struct Retired {
    iri: String,
}

/// What is read from the last release's record, and no more, for the same reason
/// as its manifest.
#[derive(Deserialize)]
struct Lists {
    renamed: Vec<Successor>,
    replaced: Vec<Successor>,
    moved: Vec<Move>,
    retired: Vec<Retired>,
}

/// The list, the removed term and its `to`, which is empty in `retired`.
type Entry<'a> = (&'static str, &'a str, &'a str);

impl Record {
    fn entries(&self) -> Vec<Entry<'_>> {
        let renamed = self.renamed.iter().map(|e| ("renamed", &*e.from, &*e.to));
        let replaced = self.replaced.iter().map(|e| ("replaced", &*e.from, &*e.to));
        let moved = self.moved.iter().map(|e| ("moved", &*e.iri, &*e.to));
        let retired = self.retired.iter().map(|e| ("retired", &*e.iri, ""));
        renamed
            .chain(replaced)
            .chain(moved)
            .chain(retired)
            .collect()
    }

    /// Leave out what the last release already told a site. Those terms were gone
    /// before it, so none of them can be needed again.
    fn drop_released(&mut self, released: &Lists) {
        self.renamed.retain(|e| !released.renamed.contains(e));
        self.replaced.retain(|e| !released.replaced.contains(e));
        self.moved.retain(|e| !released.moved.contains(e));
        self.retired.retain(|e| !released.retired.contains(e));
    }

    fn sort(&mut self) {
        self.renamed.sort();
        self.replaced.sort();
        self.moved.sort();
        self.retired.sort();
    }
}

pub(super) fn path(module: &Module) -> String {
    format!("dist/{}.migration.json", module.name)
}

/// The terms a site's data can name, with their kinds. A shape is not one: data
/// does not refer to the shape that checks it.
fn terms(graph: &Graph) -> impl Iterator<Item = (&str, &'static str)> {
    const KINDS: [(&str, &str); 4] = [
        (CLASS, "class"),
        (OBJECT, "object property"),
        (DATA, "datatype property"),
        (INDIVIDUAL, "individual"),
    ];
    graph.iter().filter_map(|(iri, node)| {
        let (_, kind) = KINDS.into_iter().find(|(ty, _)| node.is(ty))?;
        Some((iri.as_str(), kind))
    })
}

/// Each term that a module declares now, with that module and its kind.
type Declared<'a> = BTreeMap<&'a str, (&'static str, &'static str)>;

/// The bytes each module's record must have, in the order of `built`.
pub(super) fn records(
    root: &Path,
    last: &Released,
    built: &[Built],
    brick: &Brick,
) -> Result<Vec<Vec<u8>>, Error> {
    let mut declared = Declared::new();
    for Built { module, document } in built {
        declared.extend(terms(&document.graph).map(|(iri, kind)| (iri, (module.name, kind))));
    }
    let records = built
        .iter()
        .map(|b| record(root, last, b, &declared, brick));
    records.collect()
}

fn record(
    root: &Path,
    last: &Released,
    Built { module, document }: &Built,
    declared: &Declared,
    brick: &Brick,
) -> Result<Vec<u8>, Error> {
    let (tag, path) = (&last.tag, path(module));
    let base = last.modules.get(module.name);
    let mut record = read(root, &path)?;
    if let Some(bytes) = base.and_then(|b| b.record.as_ref()) {
        let released = serde_json::from_slice(bytes).map_err(|e| at(tag, &path, Error::Record(e)));
        record.drop_released(&released?);
    }

    let refuse = |why| Error::Migration(path.clone(), why);
    let entries = record.entries();
    let base_terms = || base.into_iter().flat_map(|b| terms(&b.document.graph));
    // No list could tell a site that the IRI in its data is now another kind.
    for (iri, kind) in base_terms() {
        if let Some((now, new)) = declared.get(iri)
            && *new != kind
        {
            return Err(refuse(format!(
                "{iri} changed its kind since {tag}, from {kind} to {new} in module {now}; use a new IRI for the new term, and list the old one in \"replaced\""
            )));
        }
    }
    let removed: BTreeMap<_, _> = base_terms()
        .filter(|(iri, _)| declared.get(iri).is_none_or(|(now, _)| *now != module.name))
        .collect();
    if let Some((list, iri, _)) = entries.iter().find(|e| !removed.contains_key(e.1)) {
        return Err(refuse(format!(
            "{iri} is in {list:?}, but module {} has not removed it since {tag}; delete the entry",
            module.name
        )));
    }
    for (iri, kind) in removed {
        let own: Vec<_> = entries.iter().filter(|e| e.1 == iri).copied().collect();
        check(iri, kind, &own, declared, brick).map_err(|why| {
            refuse(format!(
                "module {} has removed {iri} since {tag}, and {why}",
                module.name
            ))
        })?;
    }

    record.from = match base {
        Some(base) if base.document.graph != document.graph => {
            Some(base.document.version.to_string())
        }
        // The version did not move, so neither does its record.
        Some(ReleasedModule {
            record: Some(bytes),
            ..
        }) => return Ok(bytes.clone()),
        // New, or unchanged since the one release that came before the records.
        _ => None,
    };
    record.revision = REVISION;
    record.module = module.name.into();
    record.to = document.version.to_string();
    record.sort();
    json(&record).map_err(Error::Record)
}

fn read(root: &Path, path: &str) -> Result<Record, Error> {
    match read_file(&root.join(path), MAX_OUTPUT as u64, None) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map_err(|e| Error::In(path.into(), Box::new(Error::Record(e)))),
        // Not written yet. A check still fails later, without a file to compare.
        Err(PinError::Io(_, e)) if e.kind() == ErrorKind::NotFound => Ok(Record::default()),
        Err(e) => Err(e.into()),
    }
}

/// A removed term needs one entry, in a list that is true of it. `own` has those
/// it has.
fn check(
    iri: &str,
    kind: &str,
    own: &[Entry],
    declared: &Declared,
    brick: &Brick,
) -> Result<(), String> {
    if let [(first, ..), (second, ..), ..] = own {
        return Err(format!("it is in {first:?} and in {second:?}; keep one"));
    }
    if let Some((module, _)) = declared.get(iri) {
        return match own {
            [("moved", _, to)] if to == module => Ok(()),
            _ => Err(format!(
                "module {module} declares it now; list it in \"moved\", with {module:?} as \"to\", and in no other list"
            )),
        };
    }
    let (list, target) = match own {
        [("retired", ..)] => return Ok(()),
        [(list @ ("renamed" | "replaced"), _, target)] => (list, target),
        _ => {
            return Err(
                "no module declares it now; list it in \"renamed\" (the same meaning under a new IRI), \"replaced\" (another term to use instead) or \"retired\" (no successor)"
                    .into(),
            );
        }
    };
    let found = match declared.get(target) {
        Some((_, kind)) => Ok(*kind),
        None => brick.usable(target).map(|()| "class"),
    };
    match found {
        Ok(new) if *list == "renamed" && new != kind => Err(format!(
            "it is in \"renamed\", but a {kind} cannot have the same meaning as {target}, a {new}; list it in \"replaced\""
        )),
        Ok(_) => Ok(()),
        Err(Lint::Parent) => Err(format!(
            "its \"to\" in {list:?} is {target}, which is neither a term that a module declares now nor a class of the pinned Brick.ttl"
        )),
        Err(lint) => Err(format!("its \"to\" in {list:?} is {target}: {lint}")),
    }
}
