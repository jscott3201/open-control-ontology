//! Each module's version follows its own triples. `dist/modules.json` joins
//! the modules of one release. See docs/design/modules.md, section 3.

use super::rules::{Classes, Individuals, Rules, Tags};
use super::{Document, Error, MAX_OUTPUT, document, migration, parse};
use crate::read_file;
use semver::Version;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

#[cfg(test)]
#[path = "modules/tests.rs"]
pub(crate) mod tests;

pub(super) const MANIFEST: &str = "dist/modules.json";
/// For readers: the target of the redirect from the modules' IRIs. The manifest
/// does not list it, because nobody pins it.
pub(super) const UNION: &str = "dist/open-control.nt";
const REVISION: u32 = 1;
/// The only release without a manifest. It holds `core` alone, with no record.
const BEFORE_MANIFEST: &str = "v0.1.0";
const NEW_MODULE: Version = Version::new(0, 1, 0);

#[derive(Debug)]
pub(crate) struct Module {
    pub(crate) name: &'static str,
    pub(super) iri: &'static str,
    pub(crate) namespace: &'static str,
    pub(crate) source: &'static str,
    pub(super) output: &'static str,
    pub(crate) rules: Rules,
    pub(crate) fixtures: Fixtures,
}

/// The qualification cases, each with a report in `<dir>/expected/<case>.json`.
/// `invalid`, `bounds` and `out-of-bounds` name cases of `core` that also get
/// targets in `qualification.rs`.
#[derive(Debug)]
pub(crate) struct Fixtures {
    pub(crate) dir: &'static str,
    /// `<dir>/declarations/<case>.ttl`: more declarations, checked as classes.
    pub(crate) declarations: &'static [&'static str],
    /// `<dir>/instances/<case>.ttl`: a small site. The conforming ones must use
    /// every class of the module.
    pub(crate) instances: &'static [&'static str],
}

/// Revision 1, unchanged: docs/design/brick-extension.md.
pub(super) const CORE: Module = Module {
    name: "core",
    iri: "https://w3id.org/open-control/brick",
    namespace: iri!(oco, ""),
    source: "extensions/brick_extension_oco.ttl",
    output: "dist/brick-extension.nt",
    rules: Rules {
        import: "https://brickschema.org/schema/1.5/Brick",
        parents: Classes::Brick,
        domains: Classes::Brick,
        ranges: Classes::Listed(&[iri!(brick, "Class")]),
        individuals: Individuals::Of(iri!(oco, "DerivationFunction")),
        tags: Tags::ExceptRegistries,
        shape: "urn:oco:check:Class",
    },
    fixtures: Fixtures {
        dir: "tests",
        declarations: &["derived", "metadata", "invalid"],
        instances: &[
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
        ],
    },
};

/// What a host runs: fault cases and command claims. docs/design/modules.md,
/// section 1.
pub(super) const OPERATIONS: Module = Module {
    name: "operations",
    iri: "https://w3id.org/open-control/operations",
    namespace: iri!(oco, ""),
    source: "extensions/operations.ttl",
    output: "dist/operations.nt",
    rules: Rules {
        import: CORE.iri,
        parents: Classes::Listed(&[iri!(brick, "Entity"), "https://w3id.org/rec#Event"]),
        domains: Classes::Listed(&[]),
        ranges: Classes::Listed(&[
            iri!(brick, "Equipment"),
            iri!(brick, "Point"),
            "https://w3id.org/rec#Agent",
        ]),
        individuals: Individuals::OwnClasses,
        tags: Tags::PointsAndEquipment,
        shape: "urn:oco:check:ModuleClass",
    },
    fixtures: Fixtures {
        dir: "tests/operations",
        declarations: &[],
        instances: &[
            "cases",
            "claims",
            "wrong-case",
            "wrong-state",
            "wrong-revision",
            "wrong-claim",
        ],
    },
};

/// Every shipped module. docs/ci.md, "Add a module", has the steps for another.
pub(crate) const MODULES: &[Module] = &[CORE, OPERATIONS];

#[derive(Debug)]
pub(crate) struct Built {
    pub(crate) module: &'static Module,
    pub(super) document: Document,
}

impl Built {
    pub(crate) fn bytes(&self) -> &[u8] {
        &self.document.bytes
    }

    /// The module that this one's header imports, if it is one of `built`.
    pub(crate) fn imported<'a>(&self, built: &'a [Built]) -> Option<&'a Built> {
        let import = self.module.rules.import;
        built.iter().find(|b| b.module.iri == import)
    }
}

#[derive(Serialize)]
struct Manifest {
    revision: u32,
    release: String,
    upstream_sha256: String,
    modules: BTreeMap<String, Entry>,
    /// Empty until an alignment graph ships. Present from the start, so that
    /// the first one does not change the shape a strict reader expects.
    alignments: serde_json::Map<String, serde_json::Value>,
}

#[derive(Serialize)]
struct Entry {
    iri: String,
    namespace: String,
    version: String,
    path: String,
    sha256: String,
    migration: File,
}

#[derive(Serialize)]
struct File {
    path: String,
    sha256: String,
}

/// What is read from the last release's manifest, and no more:
/// until 1.0 the other fields can be renamed in place, and the release before
/// that change must stay readable.
#[derive(Deserialize)]
struct Base {
    revision: u32,
    release: String,
    modules: BTreeMap<String, BaseModule>,
}

#[derive(Deserialize)]
struct BaseModule {
    iri: String,
    path: String,
    migration: BaseFile,
}

#[derive(Deserialize)]
struct BaseFile {
    path: String,
}

/// The distinct triples of every module in the `oco:` namespace, in the order of
/// the modules' own files.
pub(super) fn union(built: &[Built]) -> Vec<u8> {
    let modules = built
        .iter()
        .filter(|b| b.module.namespace == CORE.namespace);
    let lines: BTreeSet<_> = modules
        .flat_map(|b| b.bytes().split_inclusive(|byte| *byte == b'\n'))
        .collect();
    lines.into_iter().flatten().copied().collect()
}

/// `records` are the modules' migration records, in the order of `built`.
pub(super) fn manifest(
    root: &Path,
    built: &[Built],
    records: &[Vec<u8>],
) -> Result<Vec<u8>, Error> {
    let changelog = read_file(&root.join("CHANGELOG.md"), 4 * 1024 * 1024, None)?;
    let upstream = read_file(&root.join("pins/upstream.json"), 64 * 1024, None)?;
    let manifest = Manifest {
        revision: REVISION,
        release: newest_release(&String::from_utf8_lossy(&changelog))?.to_string(),
        upstream_sha256: format!("{:x}", Sha256::digest(upstream)),
        modules: built
            .iter()
            .zip(records)
            .map(|(Built { module, document }, record)| {
                let entry = Entry {
                    iri: module.iri.into(),
                    namespace: module.namespace.into(),
                    version: document.version.to_string(),
                    path: module.output.into(),
                    sha256: format!("{:x}", Sha256::digest(&document.bytes)),
                    migration: File {
                        path: migration::path(module),
                        sha256: format!("{:x}", Sha256::digest(record)),
                    },
                };
                (module.name.into(), entry)
            })
            .collect(),
        alignments: serde_json::Map::new(),
    };
    json(&manifest).map_err(Error::Manifest)
}

pub(super) fn json(value: &impl Serialize) -> serde_json::Result<Vec<u8>> {
    let mut bytes = serde_json::to_vec_pretty(value)?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// The first version heading outside a code fence, read as `scripts/changelog.py`
/// reads them. Anything else in its place is refused, not skipped.
fn newest_release(changelog: &str) -> Result<Version, Error> {
    let mut fenced = false;
    for line in changelog.lines() {
        if ["```", "~~~"]
            .iter()
            .any(|f| line.trim_start().starts_with(f))
        {
            fenced = !fenced;
        }
        let Some(heading) = line.strip_prefix("## ").filter(|_| !fenced) else {
            continue;
        };
        let name = heading
            .strip_prefix('[')
            .and_then(|h| h.split_once(']'))
            .map(|(name, _)| name);
        if name.is_some_and(|n| n.eq_ignore_ascii_case("unreleased")) {
            continue;
        }
        return name
            .and_then(|n| Version::parse(n).ok())
            .ok_or_else(|| Error::Changelog(format!("expected ## [X.Y.Z], found {line:?}")));
    }
    Err(Error::Changelog("no release heading ## [X.Y.Z]".into()))
}

/// Compare every module with the last release, header text included and only
/// the version itself left out.
pub(super) fn check_versions(last: &Released, built: &[Built]) -> Result<(), Error> {
    let Released { tag, modules } = last;
    for (name, base) in modules {
        if !built.iter().any(|b| b.module.name == name) {
            let why = format!(
                "released as {} in {tag}; a released module cannot be removed",
                base.document.version
            );
            return Err(Error::Version(name.clone(), why));
        }
    }
    for Built { module, document } in built {
        let found = &document.version;
        let base = modules.get(module.name).map(|m| &m.document);
        let (why, expected, accepted) = match base {
            None => ("not in", NEW_MODULE.to_string(), *found == NEW_MODULE),
            Some(base) if document.graph == base.graph => (
                "same triples as",
                base.version.to_string(),
                *found == base.version,
            ),
            Some(base) => (
                "triples differ from",
                format!("higher than {}", base.version),
                found.cmp_precedence(&base.version).is_gt(),
            ),
        };
        if !accepted {
            return Err(Error::Version(
                module.name.into(),
                format!("{why} {tag}: expected owl:versionInfo {expected}, found {found}"),
            ));
        }
        if base.is_some_and(|b| document.graph == b.graph && document.bytes != b.bytes) {
            return Err(Error::Version(
                module.name.into(),
                format!(
                    "same triples as {tag}, but the serialization changed: {} would get a new digest under version {found}, and consumers pin the released one",
                    module.output
                ),
            ));
        }
    }
    Ok(())
}

pub(super) struct Released {
    pub(super) tag: String,
    pub(super) modules: BTreeMap<String, ReleasedModule>,
}

/// Both hold the released files' own bytes.
pub(super) struct ReleasedModule {
    pub(super) document: Document,
    /// None only in `BEFORE_MANIFEST`.
    pub(super) record: Option<Vec<u8>>,
}

/// The highest release tag on `origin/main`, read from the local object
/// database. `development` lacks a release commit until it is synced, so the
/// nearest tag behind HEAD can be an older one.
pub(super) fn last_release(root: &Path) -> Result<Released, Error> {
    let none = |why: String| {
        // A clone of one branch has no `origin/main`, and a shallow one may cut
        // the history between main and the tag.
        let shallow = git(root, &["rev-parse", "--is-shallow-repository"]);
        let unshallow = match shallow.as_deref() {
            Ok(b"true\n") => "--unshallow ",
            _ => "",
        };
        Error::NoRelease(why, unshallow)
    };
    let tags = git(
        root,
        &[
            "for-each-ref",
            "--merged=refs/remotes/origin/main",
            "--format=%(refname:lstrip=2)",
            "refs/tags",
        ],
    )
    .map_err(none)?;
    let tag = String::from_utf8_lossy(&tags)
        .lines()
        .filter_map(|tag| {
            let version = Version::parse(tag.strip_prefix('v')?).ok()?;
            version.pre.is_empty().then(|| (version, tag.to_owned()))
        })
        .max()
        .map(|(_, tag)| tag)
        .ok_or_else(|| none("no vX.Y.Z tag is merged into origin/main".into()))?;
    let wrong = |why| Error::WrongTag(tag.clone(), why);

    let sources: Vec<_> = match file_at(root, &tag, MANIFEST)? {
        None if tag == BEFORE_MANIFEST => {
            vec![(CORE.name.into(), CORE.iri.into(), CORE.output.into(), None)]
        }
        None => return Err(wrong(format!("has no {MANIFEST}"))),
        Some(bytes) => {
            let base: Base = serde_json::from_slice(&bytes)
                .map_err(|e| at(&tag, MANIFEST, Error::Manifest(e)))?;
            if base.revision != REVISION {
                return Err(at(&tag, MANIFEST, Error::Revision(base.revision)));
            }
            if format!("v{}", base.release) != tag {
                return Err(wrong(format!("holds release {:?}", base.release)));
            }
            let modules = base.modules.into_iter();
            modules
                .map(|(name, m)| (name, m.iri, m.path, Some(m.migration.path)))
                .collect()
        }
    };
    let read =
        |path: &str| file_at(root, &tag, path)?.ok_or_else(|| at(&tag, path, Error::Missing));
    let mut modules = BTreeMap::new();
    for (name, iri, path, record) in sources {
        let bytes = read(&path)?;
        let document = parse(&bytes)
            .and_then(|(graph, _)| document(graph, bytes, &iri))
            .map_err(|e| at(&tag, &path, e))?;
        let record = record.map(|path| read(&path)).transpose()?;
        modules.insert(name, ReleasedModule { document, record });
    }
    Ok(Released { tag, modules })
}

pub(super) fn at(tag: &str, path: &str, error: Error) -> Error {
    Error::In(format!("{path} at {tag}"), Box::new(error))
}

fn git(root: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .map_err(|e| format!("git: {e}"))?;
    if output.status.success() {
        Ok(output.stdout)
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().into())
    }
}

/// A regular file in the tag's tree, or None if the path is not there. Its size
/// is known before it is read.
fn file_at(root: &Path, tag: &str, path: &str) -> Result<Option<Vec<u8>>, Error> {
    let git = |args: &[&str]| git(root, args).map_err(|e| at(tag, path, Error::Git(e)));
    let listing = git(&["ls-tree", "-lz", &format!("refs/tags/{tag}"), "--", path])?;
    if listing.is_empty() {
        return Ok(None);
    }
    // <mode> <type> <object> <padded size>\t<path>\0
    let listing = String::from_utf8_lossy(&listing);
    if let Some((meta, name)) = listing.trim_end_matches('\0').split_once('\t')
        && name == path
        && let [mode, "blob", object, size] = meta.split_whitespace().collect::<Vec<_>>()[..]
        && mode.starts_with("100")
        && size.parse::<usize>().is_ok_and(|n| n <= MAX_OUTPUT)
    {
        return git(&["cat-file", "blob", object]).map(Some);
    }
    Err(at(tag, path, Error::NotAFile))
}
