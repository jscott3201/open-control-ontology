//! Parse each Turtle document in isolation, standardizing blank nodes apart.

use super::{Error, SH_RULE};
use oxrdf::{BlankNode, NamedOrBlankNode, Term};
use oxttl::{NTriplesSerializer, TurtleParser};
use std::collections::{BTreeSet, HashMap};

#[derive(Default, Clone)]
pub(super) struct Inputs {
    lines: BTreeSet<Vec<u8>>,
    rules: BTreeSet<Vec<u8>>,
    sources: usize,
}

impl Inputs {
    pub(super) fn add(&mut self, source: &[u8]) -> Result<(), Error> {
        self.sources += 1;
        let mut ids = HashMap::new();
        let mut scope = |id: &mut BlankNode| {
            let next = ids.len();
            *id = ids
                .entry(id.clone())
                .or_insert_with(|| BlankNode::new_unchecked(format!("s{}b{next}", self.sources)))
                .clone();
        };
        let mut parser = TurtleParser::new().for_reader(source);
        let mut size = 0;
        while let Some(t) = parser.next() {
            if parser.base_iri().is_some() {
                return Err(Error::Base);
            }
            let mut t = t?;
            if let NamedOrBlankNode::BlankNode(id) = &mut t.subject {
                scope(id);
            }
            if let Term::BlankNode(id) = &mut t.object {
                scope(id);
            }
            let mut writer = NTriplesSerializer::new().for_writer(Vec::new());
            writer.serialize_triple(&t)?;
            let line = writer.finish();
            size += line.len();
            if size > 64 * 1024 * 1024 {
                return Err(Error::Size);
            }
            if t.predicate.as_ref() == SH_RULE {
                self.rules.insert(line);
            } else {
                self.lines.insert(line);
            }
        }
        if parser.base_iri().is_some() {
            return Err(Error::Base);
        }
        Ok(())
    }

    pub(super) fn shapes(&self) -> Vec<u8> {
        self.lines.iter().flatten().copied().collect()
    }

    pub(super) fn data(&self) -> Vec<u8> {
        self.lines.union(&self.rules).flatten().copied().collect()
    }
}
