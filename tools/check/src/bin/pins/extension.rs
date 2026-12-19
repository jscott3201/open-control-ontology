//! Revision 1: closed, blank-node-free modules and deterministic consumer bytes.

use super::{PinError, read_file};
use oxrdf::{NamedOrBlankNode, Term};
use oxttl::{NTriplesSerializer, TurtleParser};
use semver::Version;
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
#[path = "extension/migration.rs"]
mod migration;
#[path = "extension/modules.rs"]
pub(super) mod modules;
#[path = "extension/rules.rs"]
mod rules;
#[cfg(test)]
#[path = "extension/synthetic.rs"]
pub(super) mod synthetic;
#[path = "extension/terms.rs"]
mod terms;
#[cfg(test)]
#[path = "extension/tests.rs"]
pub(super) mod tests;
pub(super) use hierarchy::Brick;
pub(super) use modules::{Built, MODULES, Module};
use rules::Scope;

const VERSION: &str = iri!(owl, "versionInfo");
const TYPE: &str = iri!(rdf, "type");
const PARENT: &str = iri!(rdfs, "subClassOf");
const LABEL: &str = iri!(rdfs, "label");
const DEFINITION: &str = "http://www.w3.org/2004/02/skos/core#definition";
const MAX_OUTPUT: usize = 8 * 1024 * 1024;

#[derive(Debug, thiserror::Error)]
pub(super) enum Error {
    #[error(transparent)]
    File(#[from] PinError),
    #[error("{0}: {1}")]
    In(String, #[source] Box<Error>),
    #[error(transparent)]
    Syntax(#[from] oxttl::TurtleSyntaxError),
    #[error("base directives are forbidden")]
    Base,
    #[error("blank nodes are forbidden")]
    Blank,
    #[error("forbidden list, complex path or rule predicate {0}")]
    Forbidden(String),
    #[error("expanded extension exceeds revision 1 limits")]
    Limit,
    #[error("invalid ontology header: {0}")]
    Header(&'static str),
    #[error("invalid ontology header: expected exactly one owl:imports, {0}")]
    Import(&'static str),
    #[error("invalid ontology header: owl:versionInfo {0:?} is not SemVer: {1}")]
    SemVer(String, #[source] semver::Error),
    #[error("{0}: {1}")]
    Lint(String, Lint),
    #[error("{0}: {1}")]
    Write(PathBuf, #[source] io::Error),
    #[error("{0}: temporary file exists; if no writer is active, remove it and retry")]
    Temporary(PathBuf),
    #[error("{0}: stale output; regenerate with pins --write-extension")]
    Drift(String),
    #[error("module {0}: {1}")]
    Version(String, String),
    #[error(
        "no base release to compare versions with: {0}; a plain fetch may not update origin/main, so run git fetch {1}--tags origin +main:refs/remotes/origin/main"
    )]
    NoRelease(String, &'static str),
    #[error(
        "tag {0} is not a release: its commit {1}. The local tag may be out of date: run git fetch --tags --force origin +main:refs/remotes/origin/main, then check again. Only if this remains, delete the tag with git tag -d {0} and, if origin has it, git push --delete origin refs/tags/{0}; then tag the release commit"
    )]
    WrongTag(String, String),
    #[error("missing")]
    Missing,
    #[error("expected a regular file of at most {MAX_OUTPUT} bytes")]
    NotAFile,
    #[error("git: {0}")]
    Git(String),
    #[error("invalid release manifest: {0}")]
    Manifest(#[source] serde_json::Error),
    #[error("invalid migration record: {0}")]
    Record(#[source] serde_json::Error),
    #[error("{0}: {1}")]
    Migration(String, String),
    #[error("unsupported release manifest revision {0}")]
    Revision(u32),
    #[error("CHANGELOG.md: {0}")]
    Changelog(String),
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
    #[error("declared by both {0} and {1}; a name belongs to one of them")]
    Repeated(&'static str, &'static str),
    #[error(
        "module {0} uses {1}, a term of module {2}; it may name only its own terms and those of the module it imports"
    )]
    Foreign(&'static str, String, &'static str),
    #[error("expected exactly one rdfs:isDefinedBy, {0}")]
    DefinedBy(&'static str),
    #[error(
        "{0} {1} is no class of this module or of the one it imports, and the module's rules do not list it"
    )]
    Unlisted(&'static str, String),
    #[error(
        "{0}: a shape may target only classes and relations that its own module declares, with sh:targetClass, sh:targetSubjectsOf or sh:targetObjectsOf"
    )]
    Target(String),
    #[error(
        "{0}: expected a class of this module, of the one it imports or one that the pinned Brick.ttl declares, not only uses; sh:node, sh:not and sh:qualifiedValueShape also take a shape"
    )]
    Unknown(String),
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
    #[error("expected an owl:NamedIndividual of exactly one class, declared by the same module")]
    Individual,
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

#[derive(Debug, Default, PartialEq)]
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

fn header(graph: &Graph, module: &Module) -> Result<(), Error> {
    let h = graph
        .get(module.iri)
        .ok_or(Error::Header("missing ontology"))?;
    if h.one(TYPE).and_then(named) != Some(iri!(owl, "Ontology")) {
        return Err(Error::Header("owl:Ontology"));
    }
    if h.one(iri!(owl, "imports")).and_then(named) != Some(module.rules.import) {
        return Err(Error::Import(module.rules.import));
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
        || h.0.keys().any(|p| {
            ![
                TYPE,
                iri!(owl, "imports"),
                VERSION,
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
            .map_err(|e| Error::Write("N-Triples".into(), e))?;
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

/// A module's consumer bytes, its version, and every triple but that version.
#[derive(Debug)]
struct Document {
    bytes: Vec<u8>,
    version: Version,
    graph: Graph,
}

/// Take the version out of the one ontology header, which must be `iri`'s.
fn document(mut graph: Graph, bytes: Vec<u8>, iri: &str) -> Result<Document, Error> {
    let ontologies = graph.iter().filter(|(_, n)| n.is(iri!(owl, "Ontology")));
    if !ontologies.map(|(s, _)| s.as_str()).eq([iri]) {
        return Err(Error::Header("expected one owl:Ontology, the module's IRI"));
    }
    let header = graph.entry(iri.into()).or_default();
    let value = header
        .string(VERSION)
        .ok_or(Error::Header("expected one plain owl:versionInfo"))?;
    let version = Version::parse(value).map_err(|e| Error::SemVer(value.into(), e))?;
    header.0.remove(VERSION);
    Ok(Document {
        bytes,
        version,
        graph,
    })
}

#[derive(Clone, Copy)]
pub(super) enum Mode {
    Check,
    Write,
}

fn artifact(root: &Path, name: &str, bytes: &[u8], mode: Mode) -> Result<(), Error> {
    let path = root.join(name);
    match mode {
        Mode::Check => {
            if read_file(&path, MAX_OUTPUT as u64, None)? != bytes {
                return Err(Error::Drift(name.into()));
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

/// A file of N-Triples and the sidecar with its SHA-256, which is returned.
fn triples(root: &Path, name: &str, bytes: &[u8], mode: Mode) -> Result<String, Error> {
    let file = name.rsplit('/').next().unwrap_or(name);
    let digest = format!("{:x}  {file}\n", Sha256::digest(bytes));
    artifact(root, name, bytes, mode)?;
    artifact(root, &format!("{name}.sha256"), digest.as_bytes(), mode)?;
    Ok(digest)
}

/// Build every module from its source, without reading `dist/` or the history.
pub(super) fn load(
    root: &Path,
    brick: &Brick,
    modules: &'static [Module],
) -> Result<Vec<Built>, Error> {
    let read = |module: &'static Module| {
        Ok((
            module,
            read_file(&root.join(module.source), 1024 * 1024, None)?,
        ))
    };
    build(
        modules.iter().map(read).collect::<Result<_, Error>>()?,
        brick,
    )
}

/// Check each module under its own rules, beside the module it imports.
fn build(sources: Vec<(&'static Module, Vec<u8>)>, brick: &Brick) -> Result<Vec<Built>, Error> {
    let within = |module: &Module, e| Error::In(module.source.into(), Box::new(e));
    let mut parsed = Vec::new();
    for (module, source) in sources {
        let (graph, bytes) = parse(&source).map_err(|e| within(module, e))?;
        parsed.push((module, graph, bytes));
    }
    let graphs: Vec<_> = parsed.iter().map(|(m, graph, _)| (*m, graph)).collect();
    rules::separate(&graphs)?;
    for &(module, own) in &graphs {
        let imported = graphs.iter().find(|(m, _)| m.iri == module.rules.import);
        let scope = Scope {
            module,
            own,
            imported: imported.map(|(_, graph)| *graph),
            brick,
        };
        header(own, module)
            .and_then(|()| terms::validate(&scope))
            .map_err(|e| within(module, e))?;
    }
    let built = parsed.into_iter().map(|(module, graph, bytes)| {
        let document = document(graph, bytes, module.iri).map_err(|e| within(module, e))?;
        Ok(Built { module, document })
    });
    built.collect()
}

pub(super) fn run(
    root: &Path,
    brick: &Brick,
    mode: Mode,
    modules: &'static [Module],
) -> Result<Vec<Built>, Error> {
    let built = load(root, brick, modules)?;
    let last = modules::last_release(root)?;
    modules::check_versions(&last, &built)?;
    let records = migration::records(root, &last, &built, brick)?;
    let manifest = modules::manifest(root, &built, &records)?;
    // Nothing is written before this point, so a refusal leaves no half-written
    // release.
    for (Built { module, document }, record) in built.iter().zip(&records) {
        let digest = triples(root, module.output, &document.bytes, mode)?;
        artifact(root, &migration::path(module), record, mode)?;
        println!(
            "Module {} {}: {} bytes, {}",
            module.name,
            document.version,
            document.bytes.len(),
            digest.trim()
        );
    }
    let union = modules::union(&built);
    let digest = triples(root, modules::UNION, &union, mode)?;
    println!("Union: {} bytes, {}", union.len(), digest.trim());
    artifact(root, modules::MANIFEST, &manifest, mode)?;
    Ok(built)
}
