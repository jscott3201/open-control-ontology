//! Revision 1: a closed, blank-node-free extension and deterministic consumer bytes.

use super::{PinError, read_file};
use oxrdf::{NamedOrBlankNode, Term};
use oxttl::{NTriplesSerializer, TurtleParser};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

macro_rules! iri {
    (rdf, $n:literal) => {
        concat!("http://www.w3.org/1999/02/22-rdf-syntax-ns#", $n)
    };
    (rdfs, $n:literal) => {
        concat!("http://www.w3.org/2000/01/rdf-schema#", $n)
    };
    (owl, $n:literal) => {
        concat!("http://www.w3.org/2002/07/owl#", $n)
    };
    (sh, $n:literal) => {
        concat!("http://www.w3.org/ns/shacl#", $n)
    };
    (dc, $n:literal) => {
        concat!("http://purl.org/dc/terms/", $n)
    };
    (brick, $n:literal) => {
        concat!("https://brickschema.org/schema/Brick#", $n)
    };
    (oco, $n:literal) => {
        concat!("https://w3id.org/open-control/brick#", $n)
    };
}

#[path = "extension/hierarchy.rs"]
mod hierarchy;
#[path = "extension/terms.rs"]
mod terms;
#[cfg(test)]
#[path = "extension/tests.rs"]
pub(super) mod tests;
pub(super) use hierarchy::Brick;

const SOURCE: &str = "extensions/brick_extension_oco.ttl";
const OUTPUT: &str = "dist/brick-extension.nt";
const DIGEST: &str = "dist/brick-extension.nt.sha256";
const ONTOLOGY: &str = "https://w3id.org/open-control/brick";
const TYPE: &str = iri!(rdf, "type");
const PARENT: &str = iri!(rdfs, "subClassOf");
const LABEL: &str = iri!(rdfs, "label");
const DEFINITION: &str = "http://www.w3.org/2004/02/skos/core#definition";
const MAX_OUTPUT: usize = 8 * 1024 * 1024;

#[derive(Debug, thiserror::Error)]
pub(super) enum Error {
    #[error(transparent)]
    File(#[from] PinError),
    #[error("{SOURCE}: {0}")]
    Syntax(#[from] oxttl::TurtleSyntaxError),
    #[error("{SOURCE}: base directives are forbidden")]
    Base,
    #[error("{SOURCE}: blank nodes are forbidden")]
    Blank,
    #[error("{SOURCE}: forbidden list, complex path or rule predicate {0}")]
    Forbidden(String),
    #[error("{SOURCE}: expanded extension exceeds revision 1 limits")]
    Limit,
    #[error("{SOURCE}: invalid ontology header: {0}")]
    Header(&'static str),
    #[error("{SOURCE}: {0}: {1}")]
    Lint(String, Lint),
    #[error("{0}: {1}")]
    Write(PathBuf, #[source] io::Error),
    #[error("{0}: temporary file exists; if no writer is active, remove it and retry")]
    Temporary(PathBuf),
    #[error("{0}: stale output; regenerate with pins --write-extension")]
    Drift(&'static str),
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub(super) enum Lint {
    #[error("expected a local declaration; classes require owl:Class and sh:NodeShape")]
    Declaration,
    #[error("incompatible declaration types on the same IRI")]
    ConflictingTypes,
    #[error("expected a nonblank English rdfs:label")]
    Label,
    #[error("expected a nonblank English skos:definition")]
    Definition,
    #[error("expected one or more brick:hasAssociatedTag links to declared tags")]
    Tag,
    #[error("expected a live pinned QUDT quantity kind or Brick substance for {0}")]
    Measurement(String),
    #[error("use capitalized words separated by single underscores")]
    Name,
    #[error("class name exceeds 64 bytes")]
    Length,
    #[error("name already used by Brick")]
    Collision,
    #[error("expected a parent path to a declared Brick class")]
    Parent,
    #[error("deprecated Brick class")]
    Deprecated,
    #[error("use the primary Brick class instead of its alias")]
    Alias,
    #[error("cyclic superclass dependency")]
    Cycle,
    #[error(
        "measured points need a matching kind suffix; software signals cannot have a measured suffix or kind ancestor"
    )]
    Suffix,
    #[error("incorrect parent in the SoftwareSignal hierarchy")]
    SignalParent,
    #[error("inherits disjoint classes")]
    Disjoint,
    #[error("only reviewed Brick subclass edges may be added")]
    UnreviewedEdge,
    #[error("redundant Brick subclass edge")]
    RedundantEdge,
    #[error("expected a single declared domain class matching the subject")]
    Domain,
    #[error("class links require the types of brick:hasAssociatedTag and no RDFS domain or range")]
    LinkDeclaration,
    #[error("class links require a subclass of oco:DerivedSignal")]
    LinkSubject,
    #[error(
        "expected a declared range matching the property kind; object ranges must be brick:Class or a local class for oco: individuals, not Brick individuals"
    )]
    Range,
    #[error(
        "property value does not match its declared range; revision 1 object values must be class references or local oco: individuals, not Brick individuals"
    )]
    Value,
    #[error("expected a named individual of the declared oco:DerivationFunction class")]
    FunctionType,
    #[error("expected one or more resolvable oco:inputClass links")]
    Inputs,
    #[error("expected exactly one declared oco:derivationFunction")]
    Function,
    #[error("undeclared local reference")]
    Dangling,
}

fn fail<T>(subject: &str, lint: Lint) -> Result<T, Error> {
    Err(Error::Lint(subject.into(), lint))
}

type Graph = BTreeMap<String, Node>;

#[derive(Default)]
struct Node(BTreeMap<String, HashSet<Term>>);

fn named(term: &Term) -> Option<&str> {
    if let Term::NamedNode(n) = term {
        Some(n.as_str())
    } else {
        None
    }
}

impl Node {
    fn values(&self, p: &str) -> impl Iterator<Item = &Term> {
        self.0.get(p).into_iter().flatten()
    }
    fn one(&self, p: &str) -> Option<&Term> {
        let set = self.0.get(p)?;
        if set.len() == 1 {
            set.iter().next()
        } else {
            None
        }
    }
    fn has(&self, p: &str, o: &str) -> bool {
        self.values(p).any(|v| named(v) == Some(o))
    }
    fn is(&self, ty: &str) -> bool {
        self.has(TYPE, ty)
    }
    fn english(&self, p: &str) -> bool {
        let mut english = false;
        for v in self.values(p) {
            let Term::Literal(l) = v else { return false };
            if l.value().trim().is_empty() {
                return false;
            }
            english |= l.language() == Some("en");
        }
        english
    }
    fn string(&self, p: &str) -> Option<&str> {
        match self.one(p)? {
            Term::Literal(l)
                if l.datatype().as_str() == "http://www.w3.org/2001/XMLSchema#string"
                    && l.language().is_none() =>
            {
                Some(l.value())
            }
            _ => None,
        }
    }
}

fn header(graph: &Graph) -> Result<(), Error> {
    let h = graph
        .get(ONTOLOGY)
        .ok_or(Error::Header("missing ontology"))?;
    if h.one(TYPE).and_then(named) != Some(iri!(owl, "Ontology")) {
        return Err(Error::Header("owl:Ontology"));
    }
    if h.one(iri!(owl, "imports")).and_then(named)
        != Some("https://brickschema.org/schema/1.5/Brick")
    {
        return Err(Error::Header("expected exactly the Brick 1.5 import"));
    }
    let license = iri!(dc, "license");
    if h.values(license).count() != 2
        || !h.has(license, "https://spdx.org/licenses/MIT.html")
        || !h.has(license, "https://spdx.org/licenses/Apache-2.0.html")
    {
        return Err(Error::Header("MIT OR Apache-2.0"));
    }
    if !h.english(LABEL)
        || !h.english(iri!(dc, "description"))
        || h.string(iri!(dc, "creator"))
            .is_none_or(|v| v.trim().is_empty())
        || h.string(iri!(owl, "versionInfo")) != Some("0.1.0")
        || h.0.keys().any(|p| {
            ![
                TYPE,
                iri!(owl, "imports"),
                iri!(owl, "versionInfo"),
                license,
                LABEL,
                iri!(dc, "description"),
                iri!(dc, "creator"),
            ]
            .contains(&p.as_str())
        })
    {
        return Err(Error::Header("metadata"));
    }
    Ok(())
}

fn parse(source: &[u8]) -> Result<(Graph, Vec<u8>), Error> {
    let mut parser = TurtleParser::new().for_slice(source);
    let mut graph = Graph::new();
    let mut lines = BTreeSet::new();
    let mut size = 0;
    while let Some(triple) = parser.next() {
        if parser.base_iri().is_some() {
            return Err(Error::Base);
        }
        let t = triple?;
        let p = t.predicate.as_str();
        if [
            iri!(sh, "or"),
            iri!(sh, "in"),
            iri!(sh, "languageIn"),
            iri!(sh, "and"),
            iri!(sh, "xone"),
            iri!(sh, "alternativePath"),
            iri!(sh, "inversePath"),
            iri!(sh, "zeroOrMorePath"),
            iri!(sh, "oneOrMorePath"),
            iri!(sh, "zeroOrOnePath"),
            iri!(sh, "ignoredProperties"),
            iri!(sh, "rule"),
            iri!(rdf, "first"),
            iri!(rdf, "rest"),
        ]
        .contains(&p)
            || (p == iri!(sh, "path")
                && (named(&t.object).is_none() || named(&t.object) == Some(iri!(rdf, "nil"))))
        {
            return Err(Error::Forbidden(p.into()));
        }
        let NamedOrBlankNode::NamedNode(s) = &t.subject else {
            return Err(Error::Blank);
        };
        if t.object.is_blank_node() {
            return Err(Error::Blank);
        }
        let mut writer = NTriplesSerializer::new().for_writer(Vec::new());
        writer
            .serialize_triple(&t)
            .map_err(|e| Error::Write(OUTPUT.into(), e))?;
        let line = writer.finish();
        // Count duplicates too: short prefixes can expand into very large IRIs.
        size += line.len();
        lines.insert(line);
        if size > MAX_OUTPUT || lines.len() > 32768 {
            return Err(Error::Limit);
        }
        graph
            .entry(s.as_str().into())
            .or_default()
            .0
            .entry(p.into())
            .or_default()
            .insert(t.object);
    }
    if parser.base_iri().is_some() {
        return Err(Error::Base);
    }
    Ok((graph, lines.into_iter().flatten().collect()))
}

fn build(source: &[u8], brick: &Brick) -> Result<Vec<u8>, Error> {
    let (graph, bytes) = parse(source)?;
    header(&graph)?;
    terms::validate(&graph, brick)?;
    Ok(bytes)
}

#[derive(Clone, Copy)]
pub(super) enum Mode {
    Check,
    Write,
}

fn artifact(root: &Path, name: &'static str, bytes: &[u8], mode: Mode) -> Result<(), Error> {
    let path = root.join(name);
    match mode {
        Mode::Check => {
            if read_file(&path, MAX_OUTPUT as u64, None)? != bytes {
                return Err(Error::Drift(name));
            }
        }
        Mode::Write => {
            // Never open an existing output for writing or follow its symlink.
            let temp = path.with_added_extension("tmp");
            let mut file = std::fs::File::create_new(&temp).map_err(|e| match e.kind() {
                io::ErrorKind::AlreadyExists => Error::Temporary(temp.clone()),
                _ => Error::Write(temp.clone(), e),
            })?;
            let result = file.write_all(bytes);
            drop(file);
            if let Err(e) = result.and_then(|_| std::fs::rename(&temp, &path)) {
                let _ = std::fs::remove_file(temp);
                return Err(Error::Write(path, e));
            }
        }
    }
    Ok(())
}

pub(super) fn run(root: &Path, brick: &Brick, mode: Mode) -> Result<Vec<u8>, Error> {
    let source = read_file(&root.join(SOURCE), 1024 * 1024, None)?;
    let bytes = build(&source, brick)?;
    let digest = format!("{:x}  brick-extension.nt\n", Sha256::digest(&bytes));
    artifact(root, OUTPUT, &bytes, mode)?;
    artifact(root, DIGEST, digest.as_bytes(), mode)?;
    println!("Extension: {} bytes, {}", bytes.len(), digest.trim());
    Ok(bytes)
}
