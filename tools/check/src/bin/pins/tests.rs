//! Run the verifier against isolated, miniature copies of the closure.

use super::*;
use extension::modules::tests::{ONE, Repo};
use serde_json::Value;
use std::sync::atomic::{AtomicUsize, Ordering};

struct Fixture {
    root: PathBuf,
    pins: Value,
}

impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "ontology-pins-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        fs::create_dir(root.join("pins")).unwrap();
        fs::create_dir(root.join("third_party")).unwrap();
        let mut fixture = Self {
            root,
            pins: serde_json::from_str(include_str!("../../../../../pins/upstream.json")).unwrap(),
        };
        for key in ["brick", "qudt_unit", "qudt_quantitykind"] {
            fixture.graph(key, b"<urn:s> <urn:p> <urn:o> .");
        }
        fixture
    }

    fn graph(&mut self, key: &str, bytes: &[u8]) {
        let path = self.pins[key]["path"].as_str().unwrap();
        fs::write(self.root.join(path), bytes).unwrap();
        self.pins[key]["bytes"] = bytes.len().into();
        self.pins[key]["sha256"] = format!("{:x}", Sha256::digest(bytes)).into();
        self.pins["rec"]["sha256"] = self.pins["brick"]["sha256"].clone();
    }

    fn check(&self) -> Result<(), PinError> {
        fs::write(self.root.join("pins/upstream.json"), self.pins.to_string()).unwrap();
        verify(&self.root).map(drop)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).unwrap();
    }
}

fn extension_fixture() -> Repo {
    let repo = Repo::new();
    extension::run(
        &repo.root,
        &extension::Brick::default(),
        extension::Mode::Write,
        ONE,
    )
    .unwrap();
    repo
}

#[test]
fn stale_temporary_file_reports_recovery_and_preserves_output() {
    let f = extension_fixture();
    let tmp = f.root.join("dist/brick-extension.nt.tmp");
    fs::write(&tmp, "unfinished").unwrap();
    let err = extension::run(
        &f.root,
        &extension::Brick::default(),
        extension::Mode::Write,
        ONE,
    )
    .unwrap_err();
    assert!(matches!(&err,extension::Error::Temporary(p) if *p==tmp));
    assert!(err.to_string().contains("remove it and retry"));
    extension::run(
        &f.root,
        &extension::Brick::default(),
        extension::Mode::Check,
        ONE,
    )
    .unwrap();
    fs::remove_file(tmp).unwrap();
    extension::run(
        &f.root,
        &extension::Brick::default(),
        extension::Mode::Write,
        ONE,
    )
    .unwrap();
}

#[test]
fn stale_or_missing_output_fails_independently() {
    for name in [
        "dist/brick-extension.nt",
        "dist/brick-extension.nt.sha256",
        "dist/open-control.nt",
        "dist/open-control.nt.sha256",
        "dist/modules.json",
    ] {
        let f = extension_fixture();
        let check = || {
            extension::run(
                &f.root,
                &extension::Brick::default(),
                extension::Mode::Check,
                ONE,
            )
        };
        check().unwrap();
        fs::write(f.root.join(name), "stale").unwrap();
        assert!(matches!(check(),Err(extension::Error::Drift(p)) if p==name));
        fs::remove_file(f.root.join(name)).unwrap();
        assert!(
            matches!(check(),Err(extension::Error::File(PinError::Io(p, _))) if p==f.root.join(name))
        );
    }
}

#[cfg(unix)]
#[test]
fn extension_files_must_be_regular() {
    for name in [
        "extensions/brick_extension_oco.ttl",
        "dist/brick-extension.nt",
        "dist/brick-extension.nt.sha256",
        "dist/open-control.nt",
        "dist/open-control.nt.sha256",
        "dist/core.migration.json",
        "dist/modules.json",
        "pins/upstream.json",
        "CHANGELOG.md",
    ] {
        let f = extension_fixture();
        let path = f.root.join(name);
        let target = f.root.join("real");
        fs::rename(&path, &target).unwrap();
        std::os::unix::fs::symlink(target, &path).unwrap();
        assert!(
            matches!(extension::run(&f.root,&extension::Brick::default(),extension::Mode::Check,ONE),
            Err(extension::Error::File(PinError::NotRegular(p))) if p==path)
        );
    }
}

#[test]
fn oversized_source_is_refused_before_parsing() {
    let f = extension_fixture();
    fs::write(
        f.root.join("extensions/brick_extension_oco.ttl"),
        vec![0; 1024 * 1024 + 1],
    )
    .unwrap();
    assert!(matches!(
        extension::run(
            &f.root,
            &extension::Brick::default(),
            extension::Mode::Check,
            ONE
        ),
        Err(extension::Error::File(PinError::Oversized(..)))
    ));
}

#[test]
fn only_three_graphs_are_needed() {
    Fixture::new().check().unwrap();
}

#[test]
fn missing_graph_identifies_path() {
    let f = Fixture::new();
    let path = f.root.join("third_party/unit.ttl");
    fs::remove_file(&path).unwrap();
    assert!(
        matches!(f.check(), Err(PinError::Io(p, e)) if p == path && e.kind() == io::ErrorKind::NotFound)
    );
}

#[cfg(unix)]
#[test]
fn symlinks_are_refused_for_graph_and_manifest() {
    let f = Fixture::new();
    let graph = f.root.join("third_party/Brick.ttl");
    fs::remove_file(&graph).unwrap();
    std::os::unix::fs::symlink("unit.ttl", &graph).unwrap();
    assert!(matches!(f.check(), Err(PinError::NotRegular(p)) if p == graph));
    let manifest = f.root.join("pins/upstream.json");
    fs::rename(&manifest, f.root.join("original")).unwrap();
    std::os::unix::fs::symlink("../original", &manifest).unwrap();
    assert!(matches!(verify(&f.root), Err(PinError::NotRegular(p)) if p == manifest));
}

#[test]
fn oversized_graph_precedes_size_mismatch() {
    let f = Fixture::new();
    fs::File::create(f.root.join("third_party/Brick.ttl"))
        .unwrap()
        .set_len(10 * 1024 * 1024 + 1)
        .unwrap();
    assert!(matches!(f.check(), Err(PinError::Oversized(..))));
}

#[test]
fn oversized_manifest_precedes_json_parsing() {
    let f = Fixture::new();
    fs::write(f.root.join("pins/upstream.json"), vec![0; 65537]).unwrap();
    assert!(matches!(
        verify(&f.root),
        Err(PinError::Oversized(_, 65536))
    ));
}

#[test]
fn empty_graph_is_not_valid_even_with_matching_digest() {
    let mut f = Fixture::new();
    f.graph("brick", b"");
    assert!(matches!(f.check(), Err(PinError::Empty(_))));
}

#[test]
fn one_byte_edit_preserves_size_but_breaks_digest() {
    let f = Fixture::new();
    fs::write(
        f.root.join("third_party/Brick.ttl"),
        b"<urn:s> <urn:p> <urn:x> .",
    )
    .unwrap();
    assert!(matches!(f.check(), Err(PinError::Digest(..))));
}

#[test]
fn malformed_turtle_with_matching_digest() {
    let mut f = Fixture::new();
    f.graph("brick", b"<urn:s> <urn:p> .");
    assert!(matches!(f.check(), Err(PinError::Turtle(..))));
}

#[test]
fn relative_iri_has_no_implicit_base() {
    let mut f = Fixture::new();
    f.graph("brick", b"<relative> <urn:p> <urn:o> .");
    assert!(matches!(f.check(), Err(PinError::Turtle(..))));
}

macro_rules! reject {
    ($name:ident, $($key:literal).+, $value:expr, $error:pat) => {
        #[test]
        fn $name() {
            let mut f = Fixture::new();
            f.pins$([$key])+ = Value::from($value);
            assert!(matches!(f.check(), Err($error)));
        }
    };
}

reject!(unsupported_revision, "revision", 2, PinError::Revision(2));
reject!(unknown_field, "brick"."extra", true, PinError::Manifest(..));
reject!(wrong_size, "brick"."bytes", 1, PinError::Size(..));
reject!(wrong_url, "brick"."url", "https://example.org", PinError::Metadata(_));
reject!(wrong_version, "brick"."version", "1.4.4", PinError::Metadata(_));
reject!(wrong_licence, "brick"."spdx", "MIT", PinError::Metadata(_));
reject!(wrong_storage, "brick"."storage", "fetched", PinError::Metadata(_));
reject!(wrong_path, "brick"."path", "third_party/unit.ttl", PinError::Metadata(_));
reject!(rec_container, "rec"."inlined_in", "qudt_unit", PinError::Rec);
reject!(rec_digest, "rec"."sha256", "0".repeat(64), PinError::Rec);
reject!(rec_commit, "rec"."source_commit", "a".repeat(40), PinError::Rec);
reject!(rec_imports, "rec"."imports", "https://w3id.org/rec", PinError::Rec);
reject!(rec_version, "rec"."version", "4.0.0", PinError::Rec);
reject!(rec_storage, "rec"."storage", "reference", PinError::Rec);
reject!(rec_licence, "rec"."spdx", "MIT", PinError::Rec);
reject!(rec_url, "rec"."url", "https://example.org", PinError::Rec);
reject!(mutable_reference, "s223"."url", "https://raw.githubusercontent.com/open223/open223.info/main/223p.ttl", PinError::Reference);
reject!(reference_storage, "s223"."storage", "fetched", PinError::Reference);
reject!(reference_only, "s223"."reference_only", false, PinError::Reference);
reject!(reference_licence, "s223"."spdx", "MIT", PinError::Reference);
reject!(reference_digest, "s223"."sha256", "bad", PinError::Reference);
reject!(reference_version, "s223"."version", "latest", PinError::Reference);
