//! A module that is never shipped, from `tools/check/tests/modules/synthetic`.
//! It stands for every module beside `core`, and has no bearing on their terms.

use super::Mode;
use super::modules::tests::{ONE, Repo};
use super::modules::{CORE, Fixtures, Module};
use super::rules::{Classes, Individuals, Rules, Tags};
use super::tests::brick;
use crate::qualification;
use std::fs;
use std::path::Path;

pub(crate) const SYNTHETIC: Module = Module {
    name: "synthetic",
    iri: "https://w3id.org/open-control/synthetic",
    namespace: iri!(oco, ""),
    source: "extensions/synthetic.ttl",
    output: "dist/synthetic.nt",
    rules: Rules {
        import: CORE.iri,
        parents: Classes::Listed(&[
            iri!(brick, "Automation_Collection"),
            iri!(brick, "Entity"),
            iri!(brick, "Equipment"),
            iri!(brick, "Status"),
            "https://brickschema.org/schema/Brick/ref#ExternalReference",
            "https://w3id.org/rec#Event",
        ]),
        domains: Classes::Listed(&[
            iri!(brick, "Collection"),
            iri!(brick, "Entity"),
            iri!(brick, "Equipment"),
            "https://brickschema.org/schema/Brick/ref#ExternalReference",
        ]),
        ranges: Classes::Listed(&[
            iri!(brick, "Class"),
            iri!(brick, "Equipment"),
            iri!(brick, "Point"),
            "https://w3id.org/rec#Agent",
        ]),
        individuals: Individuals::OwnClasses,
        tags: Tags::PointsAndEquipment,
        shape: "urn:oco:check:ModuleClass",
    },
    fixtures: Fixtures {
        dir: "tests/synthetic",
        declarations: &["incomplete"],
        instances: &["open-event", "wrong-event"],
    },
};
pub(crate) const BOTH: &[Module] = &[CORE, SYNTHETIC];

/// `core` as this repository has it, through the two kinds of release there are,
/// and then the module beside it, as a pull request that adds one leaves the
/// files. No other shipped module is in the tree.
pub(crate) fn tree() -> Repo {
    let package = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = package.join("../..");
    let repo = Repo::unreleased();
    let tree = &repo.root;
    fs::create_dir(tree.join("checks")).unwrap();
    fs::create_dir(tree.join("third_party")).unwrap();
    for name in [
        CORE.source,
        "checks/classes.ttl",
        "pins/upstream.json",
        "third_party/Brick.ttl",
        "third_party/quantitykind.ttl",
        "third_party/unit.ttl",
    ] {
        fs::copy(root.join(name), tree.join(name)).unwrap();
    }
    repo.first_release();
    super::run(tree, brick(), Mode::Write, ONE).unwrap();
    repo.release("v1.2.3");

    let files = package.join("tests/modules/synthetic");
    fs::copy(files.join("extension.ttl"), tree.join(SYNTHETIC.source)).unwrap();
    for part in ["declarations", "instances", "expected"] {
        let to = tree.join(SYNTHETIC.fixtures.dir).join(part);
        fs::create_dir_all(&to).unwrap();
        for file in fs::read_dir(files.join(part)).unwrap() {
            let file = file.unwrap();
            fs::copy(file.path(), to.join(file.file_name())).unwrap();
        }
    }
    repo
}

/// The gate's steps for the extension, from the pins to both validators, with a
/// second module in the tree. `core`'s passes are left out: its bytes do not
/// change, and the gate qualifies them itself.
#[test]
#[ignore = "needs pyshacl on PATH; .agents/gate.sh runs it"]
fn synthetic_module_passes_the_gate() {
    let repo = tree();
    let root = &repo.root;
    let core = fs::read(root.join(CORE.output)).unwrap();
    let verified = crate::verify(root).unwrap();
    super::run(root, &verified.brick, Mode::Write, BOTH).unwrap();
    let built = super::run(root, &verified.brick, Mode::Check, BOTH).unwrap();
    assert_eq!(fs::read(root.join(CORE.output)).unwrap(), core);
    let pairs = root.join("pairs");
    qualification::module(root, &pairs, &verified.sources, &built, &built[1]).unwrap();
}
