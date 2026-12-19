//! Run the version rule and the manifest on synthetic modules in real repositories.

use super::*;
use crate::extension::synthetic::SYNTHETIC;
use crate::extension::tests::{PROPERTY, brick, class, header_fixture, measured};
use crate::extension::{Mode, load, run};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

const OPERATIONS: Module = Module {
    name: "operations",
    iri: "https://w3id.org/open-control/operations",
    namespace: iri!(oco, ""),
    source: "extensions/operations.ttl",
    output: "dist/operations.nt",
    ..SYNTHETIC
};
/// For tests of one module's files, whatever else is shipped.
pub(crate) const ONE: &[Module] = &[CORE];
const TWO: &[Module] = &[CORE, OPERATIONS];

/// A repository whose `origin/main` holds an annotated `v0.1.0` with a `core`
/// consumer file and no manifest.
pub(crate) struct Repo {
    pub(crate) root: PathBuf,
}

impl Repo {
    pub(crate) fn new() -> Self {
        let repo = Self::unreleased();
        repo.first_release();
        repo
    }

    pub(crate) fn first_release(&self) {
        let built = load(&self.root, brick(), ONE).unwrap();
        fs::write(self.root.join(CORE.output), built[0].bytes()).unwrap();
        self.release("v0.1.0");
    }

    fn empty() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "ontology-modules-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        Self { root }
    }

    fn clone(&self, options: &[&str]) -> Self {
        let clone = Self::empty();
        let url = format!("file://{}", self.root.display());
        clone.git(&[&["clone", "-q"], options, &[&url, "."]].concat());
        clone
    }

    pub(crate) fn unreleased() -> Self {
        let repo = Self::empty();
        for dir in ["extensions", "dist", "pins"] {
            fs::create_dir(repo.root.join(dir)).unwrap();
        }
        repo.write("pins/upstream.json", "{}");
        repo.changelog("## [Unreleased]\n\n## [0.1.0] - 2026-12-13\n");
        repo.source(&CORE, "0.1.0", "Test");
        repo.git(&["init", "-q"]);
        repo
    }

    fn write(&self, path: &str, text: &str) {
        fs::write(self.root.join(path), text).unwrap();
    }

    fn changelog(&self, text: &str) {
        self.write("CHANGELOG.md", text);
    }

    /// A module that is only a header, with the given version and label.
    fn source(&self, module: &Module, version: &str, label: &str) {
        let text = header_fixture()
            .replace(&format!("<{}>", CORE.iri), &format!("<{}>", module.iri))
            .replace(CORE.rules.import, module.rules.import)
            .replace("\"0.1.0\"", &format!("\"{version}\""))
            .replace("\"Test\"", &format!("\"{label}\""));
        self.write(module.source, &text);
    }

    fn git(&self, args: &[&str]) {
        let output = Command::new("git")
            .arg("-C")
            .arg(&self.root)
            .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
            .args(args)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .unwrap();
        assert!(output.status.success(), "git {args:?}: {output:?}");
    }

    fn tag(&self, tag: &str) {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "--allow-empty", "-m", tag]);
        self.git(&["tag", "-a", "-m", tag, tag]);
    }

    /// Tag the working tree as it is and merge it into `origin/main`.
    fn tag_main(&self, tag: &str) {
        self.tag(tag);
        self.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    }

    /// Release the working tree: the changelog and any manifest name the tag.
    pub(crate) fn release(&self, tag: &str) {
        let version = tag.strip_prefix('v').unwrap();
        self.changelog(&format!("## [Unreleased]\n\n## [{version}] - 2027-01-02\n"));
        let key = "\"release\": \"";
        if let Ok(text) = fs::read_to_string(self.root.join(MANIFEST))
            && let Some((before, rest)) = text.split_once(key)
            && let Some((_, after)) = rest.split_once('"')
        {
            self.write(MANIFEST, &format!("{before}{key}{version}\"{after}"));
        }
        self.tag_main(tag);
    }

    fn run(&self, mode: Mode, modules: &'static [Module]) -> Result<Vec<Built>, Error> {
        run(&self.root, brick(), mode, modules)
    }

    /// Both modules released with a manifest: `core` 0.1.0 and `operations` 0.1.0.
    fn with_operations() -> Self {
        let repo = Self::new();
        repo.source(&OPERATIONS, "0.1.0", "Test");
        repo.run(Mode::Write, TWO).unwrap();
        repo.release("v0.2.0");
        repo
    }

    fn accept(&self, modules: &'static [Module]) {
        self.run(Mode::Write, modules).unwrap();
        self.run(Mode::Check, modules).unwrap();
    }

    fn refuse(&self, modules: &'static [Module], message: &str) {
        let error = self.run(Mode::Check, modules).unwrap_err().to_string();
        assert!(
            error.contains(message),
            "expected {message:?}, got {error:?}"
        );
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).unwrap();
    }
}

#[test]
fn manifest_bytes_are_fixed() {
    let repo = Repo::new();
    repo.source(&OPERATIONS, "0.1.0", "Test");
    repo.changelog("## [Unreleased]\n\n## [0.2.0] - 2027-01-02\n\n## [0.1.0] - 2026-12-13\n");
    let built = repo.run(Mode::Write, TWO).unwrap();
    let [core, operations] = [0, 1].map(|i| {
        format!(
            "{:x}",
            Sha256::digest(fs::read(repo.root.join(built[i].module.output)).unwrap())
        )
    });
    let expected = format!(
        r#"{{
  "revision": 1,
  "release": "0.2.0",
  "upstream_sha256": "44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a",
  "modules": {{
    "core": {{
      "iri": "https://w3id.org/open-control/brick",
      "namespace": "https://w3id.org/open-control/brick#",
      "version": "0.1.0",
      "path": "dist/brick-extension.nt",
      "sha256": "{core}"
    }},
    "operations": {{
      "iri": "https://w3id.org/open-control/operations",
      "namespace": "https://w3id.org/open-control/brick#",
      "version": "0.1.0",
      "path": "dist/operations.nt",
      "sha256": "{operations}"
    }}
  }},
  "alignments": {{}}
}}
"#
    );
    assert_eq!(
        fs::read_to_string(repo.root.join(MANIFEST)).unwrap(),
        expected
    );
    assert_eq!(
        fs::read_to_string(repo.root.join("dist/operations.nt.sha256")).unwrap(),
        format!("{operations}  operations.nt\n")
    );
}

#[test]
fn changed_triples_need_a_higher_version() {
    let repo = Repo::with_operations();
    // Only header text differs, and it counts.
    for found in ["0.1.0", "0.0.9", "0.1.0-rc.1", "0.1.0+build"] {
        repo.source(&OPERATIONS, found, "Changed");
        repo.refuse(
            TWO,
            &format!(
                "module operations: triples differ from v0.2.0: expected owl:versionInfo higher than 0.1.0, found {found}"
            ),
        );
    }
    for found in ["0.1.1", "0.2.0-rc.1", "0.2.0"] {
        repo.source(&OPERATIONS, found, "Changed");
        repo.accept(TWO);
    }
}

/// The header is equal in every case, so only a term's own triples can tell.
#[test]
fn each_triple_of_a_term_counts() {
    let repo = Repo::new();
    let term = measured();
    let note = "oco:Sample_Status rdfs:comment \"Note\"@en .\n";
    let core = |version: &str, body: &str| {
        let header = header_fixture().replace("\"0.1.0\"", &format!("\"{version}\""));
        repo.write(CORE.source, &(header + body));
    };
    let released = format!("{term}{note}{PROPERTY}");
    core("0.1.1", &released);
    repo.accept(ONE);
    repo.release("v0.2.0");
    repo.accept(ONE);
    for changed in [
        released.replace("\"Label\"", "\"Changed\""),
        released.replace("brick:Overridden_Status", "brick:Status"),
        released.replace("\"Note\"@en", "\"Note\""),
        released.replace("tag:Point", "tag:Point, tag:Status"),
        format!("{released}oco:Sample_Status rdfs:comment \"More\"@en ."),
        released.replace(note, ""),
        released.replace("\"Limit value\"", "\"Changed\""),
        released.replace(PROPERTY, ""),
        released.clone() + &class("Other_Status", "brick:Status"),
        String::new(),
    ] {
        assert_ne!(changed, released);
        core("0.1.1", &changed);
        repo.refuse(
            ONE,
            "module core: triples differ from v0.2.0: expected owl:versionInfo higher than 0.1.1, found 0.1.1",
        );
        core("0.1.2", &changed);
        repo.accept(ONE);
    }
}

#[test]
fn changed_serialization_of_released_triples_is_refused() {
    let repo = Repo::new();
    repo.accept(ONE);
    let text = fs::read_to_string(repo.root.join(CORE.output)).unwrap();
    // As if the release came from a writer that sorts the other way.
    let reversed: String = text.split_inclusive('\n').rev().collect();
    repo.write(CORE.output, &reversed);
    repo.release("v0.2.0");
    repo.refuse(
        ONE,
        "module core: same triples as v0.2.0, but the serialization changed: dist/brick-extension.nt would get a new digest under version 0.1.0",
    );
}

#[test]
fn unchanged_triples_keep_their_version() {
    let repo = Repo::with_operations();
    for found in ["0.2.0", "0.1.1", "0.0.9", "0.1.0+build"] {
        repo.source(&CORE, found, "Test");
        repo.refuse(
            TWO,
            &format!(
                "module core: same triples as v0.2.0: expected owl:versionInfo 0.1.0, found {found}"
            ),
        );
    }
    // Taking a change back takes the version back, and Turtle layout is not a triple.
    repo.source(&CORE, "0.1.0", "Test");
    let path = repo.root.join(CORE.source);
    let text = fs::read_to_string(&path).unwrap();
    fs::write(
        path,
        format!("# A comment.\n{}", text.replace(" ;", "\n  ;")),
    )
    .unwrap();
    repo.accept(TWO);
}

#[test]
fn versions_compare_as_numbers() {
    let repo = Repo::with_operations();
    repo.source(&OPERATIONS, "0.9.0", "Changed");
    repo.accept(TWO);
    repo.release("v0.3.0");
    repo.source(&OPERATIONS, "0.10.0", "Changed again");
    repo.accept(TWO);
    repo.source(&OPERATIONS, "0.8.0", "Changed again");
    repo.refuse(TWO, "higher than 0.9.0, found 0.8.0");
}

#[test]
fn refused_version_writes_nothing() {
    let repo = Repo::new();
    repo.accept(ONE);
    let read = || [CORE.output, MANIFEST].map(|name| fs::read(repo.root.join(name)).unwrap());
    let before = read();
    repo.source(&CORE, "0.1.0", "Changed");
    assert!(matches!(
        repo.run(Mode::Write, ONE),
        Err(Error::Version(..))
    ));
    assert_eq!(read(), before);
}

#[test]
fn versions_must_be_semver() {
    let repo = Repo::new();
    for found in ["", "1", "0.2", "v0.2.0", "0.02.0", "0.2.0 ", "latest"] {
        repo.source(&CORE, found, "Changed");
        repo.refuse(
            ONE,
            &format!(
                "{}: invalid ontology header: owl:versionInfo {found:?} is not SemVer",
                CORE.source
            ),
        );
    }
}

#[test]
fn new_module_starts_at_its_first_version() {
    let repo = Repo::new();
    for found in ["0.0.1", "0.2.0", "0.1.0-rc.1"] {
        repo.source(&OPERATIONS, found, "Test");
        repo.refuse(
            TWO,
            &format!(
                "module operations: not in v0.1.0: expected owl:versionInfo 0.1.0, found {found}"
            ),
        );
    }
    // Until its first release it can change without a new version.
    for label in ["Test", "Changed"] {
        repo.source(&OPERATIONS, "0.1.0", label);
        repo.accept(TWO);
    }
}

#[test]
fn released_module_cannot_be_removed() {
    let repo = Repo::with_operations();
    repo.refuse(
        ONE,
        "module operations: released as 0.1.0 in v0.2.0; a released module cannot be removed",
    );
}

#[test]
fn base_is_the_highest_release_on_main() {
    let repo = Repo::with_operations();
    // v0.10.0 sorts before v0.2.0 by name, and neither later tag is a release on main.
    repo.source(&OPERATIONS, "0.2.0", "Changed");
    repo.run(Mode::Write, TWO).unwrap();
    repo.release("v0.10.0");
    repo.release("v0.11.0-rc.1");
    repo.tag_main("not-a-release");
    repo.source(&OPERATIONS, "0.3.0", "Changed again");
    repo.tag("v0.12.0");
    repo.source(&OPERATIONS, "0.2.0", "Changed again");
    repo.refuse(
        TWO,
        "triples differ from v0.10.0: expected owl:versionInfo higher than 0.2.0",
    );
}

#[test]
fn base_is_read_from_the_tag_and_not_the_working_tree() {
    let repo = Repo::with_operations();
    for path in [CORE.output, OPERATIONS.output, MANIFEST] {
        fs::remove_file(repo.root.join(path)).unwrap();
    }
    repo.accept(TWO);
}

#[test]
fn no_release_to_compare_with_is_refused() {
    let repo = Repo::unreleased();
    repo.refuse(ONE, "no base release to compare versions with");
    repo.refuse(ONE, "origin/main");
    repo.git(&["commit", "-q", "--allow-empty", "-m", "untagged"]);
    repo.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let none = "no vX.Y.Z tag is merged into origin/main; a plain fetch may not update origin/main, so run git fetch --tags origin +main:refs/remotes/origin/main";
    repo.refuse(ONE, none);
    repo.release("v0.1.0-rc.1");
    repo.refuse(ONE, none);
    repo.tag("v0.1.0");
    repo.refuse(ONE, none);
}

#[test]
fn only_the_first_release_may_lack_a_manifest() {
    let repo = Repo::new();
    repo.accept(ONE);
    fs::remove_file(repo.root.join(MANIFEST)).unwrap();
    repo.release("v0.2.0");
    repo.refuse(
        ONE,
        "tag v0.2.0 is not a release: its commit has no dist/modules.json. The local tag may be out of date",
    );
}

#[test]
fn tag_on_another_releases_commit_is_refused() {
    let repo = Repo::with_operations();
    // Left in place, v0.3.0 would stay the base after v0.2.1, and hide its versions.
    repo.tag_main("v0.3.0");
    repo.source(&OPERATIONS, "0.1.1", "Changed");
    repo.refuse(
        TWO,
        "tag v0.3.0 is not a release: its commit holds release \"0.2.0\". ",
    );
    repo.git(&["tag", "-d", "v0.3.0"]);
    repo.accept(TWO);
    repo.release("v0.2.1");
    repo.source(&OPERATIONS, "0.1.1", "Changed again");
    repo.refuse(
        TWO,
        "triples differ from v0.2.1: expected owl:versionInfo higher than 0.1.1",
    );
}

/// The check reads the local tag, which can be older than a corrected one on
/// `origin`. Deleting first would remove the correct tag there.
#[test]
fn wrong_tag_is_fetched_again_before_it_is_deleted() {
    let origin = Repo::with_operations();
    origin.git(&["branch", "-M", "main"]);
    origin.git(&["tag", "-a", "-m", "wrong", "v0.3.0"]);
    let clone = origin.clone(&["--single-branch"]);
    origin.git(&["tag", "-d", "v0.3.0"]);
    origin.release("v0.3.0");

    let error = clone.run(Mode::Check, TWO).unwrap_err().to_string();
    let steps = [
        "run git fetch --tags --force origin +main:refs/remotes/origin/main, then check again",
        "Only if this remains, delete the tag with git tag -d v0.3.0",
        "if origin has it, git push --delete origin refs/tags/v0.3.0",
        "then tag the release commit",
    ]
    .map(|step| error.find(step).expect(step));
    assert!(steps.is_sorted(), "{error}");
    let main = "+main:refs/remotes/origin/main";
    clone.git(&["fetch", "-q", "--tags", "--force", "origin", main]);
    clone.run(Mode::Check, TWO).unwrap();
}

/// The refusal's own command has to work in the clone that was refused.
#[test]
fn advice_repairs_shallow_and_single_branch_clones() {
    let origin = Repo::new();
    origin.accept(ONE);
    // Main's tip is a release merge that is not tagged yet.
    origin.git(&["add", "-A"]);
    origin.git(&["commit", "-q", "-m", "untagged"]);
    origin.git(&["branch", "main"]);
    for options in [
        &["--single-branch"][..],
        &["--depth", "1"],
        &["--depth", "1", "--branch", "main"],
    ] {
        let clone = origin.clone(options);
        let error = clone.run(Mode::Check, ONE).unwrap_err().to_string();
        let (_, command) = error.split_once("so run git ").expect(&error);
        clone.git(&command.split(' ').collect::<Vec<_>>());
        clone.run(Mode::Check, ONE).unwrap();
    }
}

#[test]
fn unreadable_base_manifest_is_refused() {
    let repo = Repo::with_operations();
    let manifest = fs::read_to_string(repo.root.join(MANIFEST)).unwrap();
    for (tag, text, reason) in [
        ("v0.3.0", String::new(), "invalid release manifest: EOF"),
        (
            "v0.4.0",
            "[]".into(),
            "invalid release manifest: invalid length",
        ),
        (
            "v0.5.0",
            manifest.replace("\"path\"", "\"file\""),
            "invalid release manifest: missing field `path`",
        ),
        (
            "v0.6.0",
            manifest.replace("\"revision\": 1", "\"revision\": 2"),
            "unsupported release manifest revision 2",
        ),
    ] {
        repo.write(MANIFEST, &text);
        repo.release(tag);
        repo.refuse(TWO, &format!("dist/modules.json at {tag}: {reason}"));
    }
}

#[test]
fn base_manifest_needs_only_what_the_rule_reads() {
    let repo = Repo::with_operations();
    fs::rename(
        repo.root.join(OPERATIONS.output),
        repo.root.join("dist/moved.nt"),
    )
    .unwrap();
    repo.write(
        MANIFEST,
        &format!(
            r#"{{"revision": 1, "release": "0.3.0", "later": {{}}, "modules": {{
            "core": {{"iri": "{}", "path": "{}", "migration": {{}}}},
            "operations": {{"iri": "{}", "path": "dist/moved.nt"}}}}}}"#,
            CORE.iri, CORE.output, OPERATIONS.iri
        ),
    );
    repo.release("v0.3.0");
    repo.accept(TWO);
}

#[test]
fn unreadable_base_module_is_refused() {
    let header = header_fixture();
    for (text, reason) in [
        (String::new(), "expected one owl:Ontology"),
        ("<urn:s> <urn:p> .".into(), "Parser error"),
        ("\0\u{ff}".into(), "Parser error"),
        (
            format!("{header}_:b a <urn:type> ."),
            "blank nodes are forbidden",
        ),
        (
            header.replace(CORE.iri, OPERATIONS.iri),
            "expected one owl:Ontology",
        ),
        (
            format!("{header}<urn:other> a owl:Ontology ."),
            "expected one owl:Ontology",
        ),
        (
            header.replace("\"0.1.0\"", "\"0.1.0\", \"0.2.0\""),
            "expected one plain owl:versionInfo",
        ),
        (
            header.replace("owl:versionInfo \"0.1.0\" ;", ""),
            "expected one plain owl:versionInfo",
        ),
        (
            header.replace("0.1.0", "first"),
            "owl:versionInfo \"first\" is not SemVer",
        ),
    ] {
        let repo = Repo::unreleased();
        repo.write(CORE.output, &text);
        repo.release("v0.1.0");
        let error = repo.run(Mode::Write, ONE).unwrap_err().to_string();
        assert!(
            error.starts_with("dist/brick-extension.nt at v0.1.0: ") && error.contains(reason),
            "{text:?}: {error}"
        );
    }
}

#[test]
fn base_module_must_be_a_regular_file() {
    let repo = Repo::unreleased();
    repo.release("v0.1.0");
    repo.refuse(ONE, "dist/brick-extension.nt at v0.1.0: missing");

    let repo = Repo::unreleased();
    repo.write("dist/brick-extension.nt", &"#".repeat(MAX_OUTPUT + 1));
    repo.release("v0.1.0");
    repo.refuse(
        ONE,
        "dist/brick-extension.nt at v0.1.0: expected a regular file",
    );

    let repo = Repo::unreleased();
    fs::create_dir(repo.root.join(CORE.output)).unwrap();
    repo.write("dist/brick-extension.nt/file", "");
    repo.release("v0.1.0");
    repo.refuse(
        ONE,
        "dist/brick-extension.nt at v0.1.0: expected a regular file",
    );

    // Git would list the files below this path, starting with the right one.
    let repo = Repo::with_operations();
    let manifest = fs::read_to_string(repo.root.join(MANIFEST)).unwrap();
    repo.write(MANIFEST, &manifest.replace(CORE.output, "dist/"));
    repo.release("v0.3.0");
    repo.refuse(TWO, "dist/ at v0.3.0: expected a regular file");
}

#[cfg(unix)]
#[test]
fn base_module_must_not_be_a_symlink() {
    let repo = Repo::unreleased();
    std::os::unix::fs::symlink(
        "../extensions/brick_extension_oco.ttl",
        repo.root.join(CORE.output),
    )
    .unwrap();
    repo.release("v0.1.0");
    repo.refuse(
        ONE,
        "dist/brick-extension.nt at v0.1.0: expected a regular file",
    );
}

#[test]
fn release_is_the_newest_changelog_heading() {
    for text in [
        "# Changelog\n\n## [Unreleased]\n\nNote.\n\n## [0.2.0] - 2027-01-02\n\n### Added\n\n## [0.1.0]\n",
        "## [UNRELEASED]\n```\n## [9.9.9]\n```\n~~~text\n## not a release\n~~~\n## [0.2.0]\n",
    ] {
        assert_eq!(newest_release(text).unwrap(), Version::new(0, 2, 0));
    }
}

#[test]
fn changelog_without_a_usable_release_is_refused() {
    let repo = Repo::new();
    for text in ["# Changelog\n", "## [Unreleased]\n\n```\n## [0.1.0]\n"] {
        repo.changelog(text);
        repo.refuse(ONE, "CHANGELOG.md: no release heading ## [X.Y.Z]");
    }
    for heading in ["## [0.2]", "## [v0.2.0]", "## 0.2.0", "## [0.2.0"] {
        repo.changelog(&format!("## [Unreleased]\n\n{heading}\n\n## [0.1.0]\n"));
        repo.refuse(
            ONE,
            &format!("CHANGELOG.md: expected ## [X.Y.Z], found {heading:?}"),
        );
    }
    fs::remove_file(repo.root.join("CHANGELOG.md")).unwrap();
    repo.refuse(ONE, "CHANGELOG.md: No such file");
}
