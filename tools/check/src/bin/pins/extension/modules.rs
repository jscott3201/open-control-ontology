//! Each module's version follows its own triples. `dist/modules.json` joins
//! the modules of one release. See docs/design/modules.md, section 3.

use super::{Document, Error, MAX_OUTPUT, document, parse};
use crate::read_file;
use semver::Version;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

#[cfg(test)]
#[path = "modules/tests.rs"]
pub(crate) mod tests;

pub(super) const MANIFEST: &str = "dist/modules.json";
const REVISION: u32 = 1;
/// The only release without a manifest. It holds `core` alone.
const BEFORE_MANIFEST: &str = "v0.1.0";
const NEW_MODULE: Version = Version::new(0, 1, 0);

#[derive(Debug)]
pub(crate) struct Module {
    pub(super) name: &'static str,
    pub(super) iri: &'static str,
    pub(super) namespace: &'static str,
    pub(super) source: &'static str,
    pub(super) output: &'static str,
}

const CORE: Module = Module {
    name: "core",
    iri: "https://w3id.org/open-control/brick",
    namespace: iri!(oco, ""),
    source: "extensions/brick_extension_oco.ttl",
    output: "dist/brick-extension.nt",
};

/// Every shipped module. Also list a new one's source, consumer file and
/// sidecar among the tracked files in `.agents/gate.sh`.
pub(crate) const MODULES: &[Module] = &[CORE];

#[derive(Debug)]
pub(crate) struct Built {
    pub(super) module: &'static Module,
    pub(super) document: Document,
}

impl Built {
    pub(crate) fn bytes(&self) -> &[u8] {
        &self.document.bytes
    }
}

/// Written from the tree and read back from the last release. Reading skips
/// unknown fields: a branch can be older than the release it is compared with.
#[derive(Serialize, Deserialize)]
struct Manifest {
    revision: u32,
    release: String,
    upstream_sha256: String,
    modules: BTreeMap<String, Entry>,
    /// Empty until an alignment graph ships. Present from the start, so that
    /// the first one does not change the shape a strict reader expects.
    alignments: serde_json::Map<String, serde_json::Value>,
}

#[derive(Serialize, Deserialize)]
struct Entry {
    iri: String,
    namespace: String,
    version: String,
    path: String,
    sha256: String,
}

pub(super) fn manifest(root: &Path, built: &[Built]) -> Result<Vec<u8>, Error> {
    let changelog = read_file(&root.join("CHANGELOG.md"), 4 * 1024 * 1024, None)?;
    let upstream = read_file(&root.join("pins/upstream.json"), 64 * 1024, None)?;
    let manifest = Manifest {
        revision: REVISION,
        release: newest_release(&String::from_utf8_lossy(&changelog))?.to_string(),
        upstream_sha256: format!("{:x}", Sha256::digest(upstream)),
        modules: built
            .iter()
            .map(|Built { module, document }| {
                let entry = Entry {
                    iri: module.iri.into(),
                    namespace: module.namespace.into(),
                    version: document.version.to_string(),
                    path: module.output.into(),
                    sha256: format!("{:x}", Sha256::digest(&document.bytes)),
                };
                (module.name.into(), entry)
            })
            .collect(),
        alignments: serde_json::Map::new(),
    };
    let mut bytes = serde_json::to_vec_pretty(&manifest).map_err(Error::Manifest)?;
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
pub(super) fn check_versions(root: &Path, built: &[Built]) -> Result<(), Error> {
    let Released { tag, modules } = last_release(root)?;
    for (name, base) in &modules {
        if !built.iter().any(|b| b.module.name == name) {
            let why = format!(
                "released as {} in {tag}; a released module cannot be removed",
                base.version
            );
            return Err(Error::Version(name.clone(), why));
        }
    }
    for Built { module, document } in built {
        let found = &document.version;
        let (why, expected, accepted) = match modules.get(module.name) {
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
    }
    Ok(())
}

struct Released {
    tag: String,
    modules: BTreeMap<String, Document>,
}

/// The highest release tag on `origin/main`, read from the local object
/// database. `development` lacks a release commit until it is synced, so the
/// nearest tag behind HEAD can be an older one.
fn last_release(root: &Path) -> Result<Released, Error> {
    let tags = git(
        root,
        &[
            "for-each-ref",
            "--merged=refs/remotes/origin/main",
            "--format=%(refname:lstrip=2)",
            "refs/tags",
        ],
    )
    .map_err(Error::NoRelease)?;
    let tag = String::from_utf8_lossy(&tags)
        .lines()
        .filter_map(|tag| {
            let version = Version::parse(tag.strip_prefix('v')?).ok()?;
            version.pre.is_empty().then(|| (version, tag.to_owned()))
        })
        .max()
        .map(|(_, tag)| tag)
        .ok_or_else(|| Error::NoRelease("no vX.Y.Z tag is merged into origin/main".into()))?;

    let sources: Vec<_> = match file_at(root, &tag, MANIFEST)? {
        None if tag == BEFORE_MANIFEST => {
            vec![(CORE.name.into(), CORE.iri.into(), CORE.output.into())]
        }
        None => return Err(at(&tag, MANIFEST, Error::Missing)),
        Some(bytes) => {
            let manifest: Manifest = serde_json::from_slice(&bytes)
                .map_err(|e| at(&tag, MANIFEST, Error::Manifest(e)))?;
            if manifest.revision != REVISION {
                return Err(at(&tag, MANIFEST, Error::Revision(manifest.revision)));
            }
            let entries = manifest.modules.into_iter();
            entries.map(|(name, e)| (name, e.iri, e.path)).collect()
        }
    };
    let mut modules = BTreeMap::new();
    for (name, iri, path) in sources {
        let bytes = file_at(root, &tag, &path)?.ok_or_else(|| at(&tag, &path, Error::Missing))?;
        let document = parse(&bytes)
            .and_then(|(graph, bytes)| document(graph, bytes, &iri))
            .map_err(|e| at(&tag, &path, e))?;
        modules.insert(name, document);
    }
    Ok(Released { tag, modules })
}

fn at(tag: &str, path: &str, error: Error) -> Error {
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
