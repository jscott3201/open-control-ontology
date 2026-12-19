//! Records across two and three releases of `core` and the synthetic module.

use super::*;
use crate::extension::modules::CORE;
use crate::extension::modules::tests::{ONE, Repo, header};
use crate::extension::synthetic::{BOTH, SYNTHETIC};
use crate::extension::{Mode, Module};
use serde_json::{Value, json};
use std::fs;

const CORE_TERMS: &[&str] = &["Old_Status", "Kept_Status", "coreNumber"];
const TERMS: &[&str] = &[
    "Sample_Status",
    "Other_Status",
    "Phase",
    "PhaseOpen",
    "PhaseClosed",
    "sampleRelation",
    "otherRelation",
    "sampleNumber",
    "otherNumber",
    "sampleShape",
];

fn oco(name: &str) -> String {
    format!("{}{name}", iri!(oco, ""))
}

/// The module with these terms. A name says what kind its term is.
fn source(repo: &Repo, module: &Module, version: &str, terms: &[&str]) {
    let mut text = header(module, version);
    for name in terms {
        let ty = match *name {
            "Phase" => "owl:Class, sh:NodeShape ; rdfs:subClassOf brick:Entity",
            n if n.starts_with("Phase") => "owl:NamedIndividual, oco:Phase",
            n if n.ends_with("_Status") => {
                "owl:Class, sh:NodeShape ; rdfs:subClassOf brick:Status ; brick:hasAssociatedTag tag:Point"
            }
            n if n.ends_with("Relation") => {
                "owl:ObjectProperty ; rdfs:domain brick:Equipment ; rdfs:range brick:Class"
            }
            n if n.ends_with("Number") => {
                "owl:DatatypeProperty ; rdfs:domain brick:Equipment ; rdfs:range xsd:integer"
            }
            _ => "sh:PropertyShape ; sh:path brick:hasTag",
        };
        text += &format!(
            "oco:{name} a {ty} ; rdfs:label \"Label\"@en ; skos:definition \"Definition\"@en ;
             rdfs:isDefinedBy <{}> .\n",
            module.iri
        );
    }
    repo.write(module.source, &text);
}

fn without(terms: &[&'static str], gone: &[&str]) -> Vec<&'static str> {
    let kept = terms.iter().filter(|name| !gone.contains(name));
    kept.copied().collect()
}

fn read(repo: &Repo, module: &Module) -> String {
    fs::read_to_string(repo.root.join(path(module))).unwrap()
}

/// Add entries as an author does: at the end of a list, in any layout.
fn add(repo: &Repo, module: &Module, entries: &[(&str, Value)]) {
    let mut record: Value = serde_json::from_str(&read(repo, module)).unwrap();
    for (list, entry) in entries {
        record[list].as_array_mut().unwrap().push(entry.clone());
    }
    repo.write(&path(module), &record.to_string());
}

/// `renamed` or `replaced`.
fn successor(list: &'static str, from: &str, to: &str) -> (&'static str, Value) {
    (list, json!({"from": oco(from), "to": to}))
}

fn moved(name: &str, to: &str) -> (&'static str, Value) {
    ("moved", json!({"iri": oco(name), "to": to}))
}

fn retired(name: &str) -> (&'static str, Value) {
    ("retired", json!({"iri": oco(name)}))
}

/// `v0.1.0` has `core` without terms or a record. `v0.2.0` has both modules with
/// all their terms: `core` 0.2.0 and `synthetic` 0.1.0.
fn released() -> Repo {
    let repo = Repo::new();
    source(&repo, &CORE, "0.2.0", CORE_TERMS);
    source(&repo, &SYNTHETIC, "0.1.0", TERMS);
    repo.accept(BOTH);
    repo.release("v0.2.0");
    repo
}

/// The synthetic module without these terms, under its next version.
fn removed(gone: &[&str]) -> Repo {
    let repo = released();
    source(&repo, &SYNTHETIC, "0.2.0", &without(TERMS, gone));
    repo
}

/// Both modes refuse with the same message, and nothing is written.
#[track_caller]
fn refuse(repo: &Repo, message: &str) {
    let dist = || {
        let files = fs::read_dir(repo.root.join("dist")).unwrap();
        let files = files.map(|file| file.unwrap().path());
        let mut files: Vec<_> = files.map(|p| (fs::read(&p).unwrap(), p)).collect();
        files.sort();
        files
    };
    let before = dist();
    for mode in [Mode::Check, Mode::Write] {
        let error = repo.run(mode, BOTH).unwrap_err().to_string();
        assert!(
            error.contains(message),
            "expected {message:?}, got {error:?}"
        );
    }
    assert!(dist() == before, "a refusal wrote a file");
}

/// The record is refused as it stands beside fresh files. Writing corrects it.
#[track_caller]
fn stale(repo: &Repo) {
    let found = read(repo, &SYNTHETIC);
    repo.accept(BOTH);
    let good = read(repo, &SYNTHETIC);
    assert_ne!(found, good);
    repo.write(&path(&SYNTHETIC), &found);
    repo.refuse(
        BOTH,
        "dist/synthetic.migration.json: stale output; regenerate with pins --write-extension",
    );
    repo.accept(BOTH);
    assert_eq!(read(repo, &SYNTHETIC), good);
}

#[test]
fn first_version_has_an_empty_record() {
    let repo = Repo::new();
    source(&repo, &SYNTHETIC, "0.1.0", TERMS);
    repo.accept(BOTH);
    for (module, name) in [(&CORE, "core"), (&SYNTHETIC, "synthetic")] {
        let expected = format!(
            r#"{{
  "revision": 1,
  "module": "{name}",
  "from": null,
  "to": "0.1.0",
  "renamed": [],
  "replaced": [],
  "moved": [],
  "retired": []
}}
"#
        );
        assert_eq!(read(&repo, module), expected);
    }
}

#[test]
fn release_without_records_still_gives_the_version_a_step_starts_from() {
    let repo = Repo::new();
    source(&repo, &CORE, "0.2.0", CORE_TERMS);
    repo.accept(ONE);
    let record = read(&repo, &CORE);
    assert!(record.contains("\"from\": \"0.1.0\",\n  \"to\": \"0.2.0\""));
}

#[test]
fn record_bytes_are_fixed() {
    let repo = released();
    let core = [CORE_TERMS, &["sampleNumber", "otherNumber"]].concat();
    source(&repo, &CORE, "0.3.0", &core);
    let mut terms = vec!["Phase", "sampleShape"];
    terms.extend(["PhaseStarted", "newRelation"]);
    source(&repo, &SYNTHETIC, "0.2.0", &terms);
    add(
        &repo,
        &SYNTHETIC,
        &[
            successor("renamed", "sampleRelation", &oco("newRelation")),
            successor("renamed", "PhaseOpen", &oco("PhaseStarted")),
            successor("replaced", "otherRelation", &oco("newRelation")),
            successor("replaced", "Sample_Status", iri!(brick, "Status")),
            moved("sampleNumber", "core"),
            moved("otherNumber", "core"),
            retired("PhaseClosed"),
            retired("Other_Status"),
        ],
    );
    repo.accept(BOTH);
    assert_eq!(
        read(&repo, &SYNTHETIC),
        r#"{
  "revision": 1,
  "module": "synthetic",
  "from": "0.1.0",
  "to": "0.2.0",
  "renamed": [
    {
      "from": "https://w3id.org/open-control/brick#PhaseOpen",
      "to": "https://w3id.org/open-control/brick#PhaseStarted"
    },
    {
      "from": "https://w3id.org/open-control/brick#sampleRelation",
      "to": "https://w3id.org/open-control/brick#newRelation"
    }
  ],
  "replaced": [
    {
      "from": "https://w3id.org/open-control/brick#Sample_Status",
      "to": "https://brickschema.org/schema/Brick#Status"
    },
    {
      "from": "https://w3id.org/open-control/brick#otherRelation",
      "to": "https://w3id.org/open-control/brick#newRelation"
    }
  ],
  "moved": [
    {
      "iri": "https://w3id.org/open-control/brick#otherNumber",
      "to": "core"
    },
    {
      "iri": "https://w3id.org/open-control/brick#sampleNumber",
      "to": "core"
    }
  ],
  "retired": [
    {
      "iri": "https://w3id.org/open-control/brick#Other_Status"
    },
    {
      "iri": "https://w3id.org/open-control/brick#PhaseClosed"
    }
  ]
}
"#
    );
    // The module that takes a term has nothing to tell.
    let core = read(&repo, &CORE);
    assert!(core.contains("\"from\": \"0.2.0\",\n  \"to\": \"0.3.0\""));
    assert!(core.contains("\"moved\": []"));
}

#[test]
fn each_kind_of_term_needs_an_entry_and_a_shape_does_not() {
    for name in without(TERMS, &["Phase", "sampleShape"]) {
        let repo = removed(&[name]);
        refuse(
            &repo,
            &format!(
                "dist/synthetic.migration.json: module synthetic has removed {} since v0.2.0, and no module declares it now; list it in \"renamed\" (the same meaning under a new IRI), \"replaced\" (another term to use instead) or \"retired\" (no successor)",
                oco(name)
            ),
        );
        add(&repo, &SYNTHETIC, &[retired(name)]);
        repo.accept(BOTH);
    }
    removed(&["sampleShape"]).accept(BOTH);

    // Every removed term needs its own.
    let repo = removed(&["PhaseOpen", "PhaseClosed"]);
    add(&repo, &SYNTHETIC, &[retired("PhaseOpen")]);
    refuse(
        &repo,
        &format!("{} since v0.2.0, and no", oco("PhaseClosed")),
    );
}

#[test]
fn entry_for_a_term_that_was_not_removed_is_refused() {
    // `Sample_Status` still exists, `Missing` never did, `Old_Status` is gone
    // from `core` only and a shape is no term.
    let repo = removed(&["PhaseOpen", "sampleShape"]);
    source(&repo, &CORE, "0.3.0", &without(CORE_TERMS, &["Old_Status"]));
    add(&repo, &CORE, &[retired("Old_Status")]);
    add(&repo, &SYNTHETIC, &[retired("PhaseOpen")]);
    let good = read(&repo, &SYNTHETIC);
    for name in ["Sample_Status", "Missing", "Old_Status", "sampleShape"] {
        for entry in [
            successor("renamed", name, &oco("Phase")),
            successor("replaced", name, &oco("Phase")),
            moved(name, "core"),
            retired(name),
        ] {
            repo.write(&path(&SYNTHETIC), &good);
            add(&repo, &SYNTHETIC, std::slice::from_ref(&entry));
            refuse(
                &repo,
                &format!(
                    "dist/synthetic.migration.json: {} is in {:?}, but module synthetic has not removed it since v0.2.0; delete the entry",
                    oco(name),
                    entry.0
                ),
            );
        }
    }
    repo.write(&path(&SYNTHETIC), &good);
    repo.accept(BOTH);
}

#[test]
fn term_has_one_entry_only() {
    for (first, second, lists) in [
        (
            retired("PhaseOpen"),
            retired("PhaseOpen"),
            "it is in \"retired\" and in \"retired\"; keep one",
        ),
        (
            retired("PhaseOpen"),
            successor("renamed", "PhaseOpen", &oco("PhaseClosed")),
            "it is in \"renamed\" and in \"retired\"; keep one",
        ),
    ] {
        let repo = removed(&["PhaseOpen"]);
        add(&repo, &SYNTHETIC, &[first, second]);
        refuse(&repo, lists);
    }
}

#[test]
fn move_to_core_is_listed_in_the_module_it_leaves() {
    let repo = removed(&["sampleNumber"]);
    let terms = [CORE_TERMS, &["sampleNumber"]].concat();
    source(&repo, &CORE, "0.3.0", &terms);
    let message = format!(
        "module synthetic has removed {} since v0.2.0, and module core declares it now; list it in \"moved\", with \"core\" as \"to\", and in no other list",
        oco("sampleNumber")
    );
    refuse(&repo, &message);
    let empty = read(&repo, &SYNTHETIC);
    for wrong in [
        successor("renamed", "sampleNumber", &oco("coreNumber")),
        successor("replaced", "sampleNumber", &oco("coreNumber")),
        moved("sampleNumber", "synthetic"),
        moved("sampleNumber", "operations"),
        retired("sampleNumber"),
    ] {
        repo.write(&path(&SYNTHETIC), &empty);
        add(&repo, &SYNTHETIC, &[wrong]);
        refuse(&repo, &message);
    }
    repo.write(&path(&SYNTHETIC), &empty);
    add(&repo, &SYNTHETIC, &[moved("sampleNumber", "core")]);
    repo.accept(BOTH);
    repo.release("v0.3.0");

    // Once it is released there, another step of `core` is free to remove it.
    source(&repo, &CORE, "0.4.0", CORE_TERMS);
    refuse(
        &repo,
        &format!(
            "module core has removed {} since v0.3.0, and no module declares it now",
            oco("sampleNumber")
        ),
    );
}

#[test]
fn moved_term_must_be_declared_somewhere() {
    let repo = removed(&["sampleNumber"]);
    add(&repo, &SYNTHETIC, &[moved("sampleNumber", "core")]);
    refuse(
        &repo,
        "and no module declares it now; list it in \"renamed\"",
    );
}

#[test]
fn successor_must_be_a_live_term() {
    const REC: &str = "https://w3id.org/rec#";
    let unknown =
        "which is neither a term that a module declares now nor a class of the pinned Brick.ttl";
    let repo = removed(&["Sample_Status", "Other_Status", "sampleShape"]);
    add(&repo, &SYNTHETIC, &[retired("Other_Status")]);
    let other = read(&repo, &SYNTHETIC);
    for list in ["renamed", "replaced"] {
        for (target, why) in [
            (oco("Phase"), None),
            (oco("Kept_Status"), None),
            (iri!(brick, "Status").into(), None),
            (format!("{REC}Event"), None),
            // Itself, another removed term, no term, a shape and a module.
            (oco("Sample_Status"), Some(unknown)),
            (oco("Other_Status"), Some(unknown)),
            (oco("Missing"), Some(unknown)),
            (oco("sampleShape"), Some(unknown)),
            (SYNTHETIC.iri.into(), Some(unknown)),
            (String::new(), Some(unknown)),
            (iri!(brick, "Missing").into(), Some(unknown)),
            // Declared by Brick, but as a relation.
            (iri!(brick, "hasTag").into(), Some(unknown)),
            (
                iri!(brick, "Location").into(),
                Some("Brick#Location: deprecated Brick class"),
            ),
            (
                iri!(brick, "Discharge_Air_Temperature_Sensor").into(),
                Some("use the primary Brick class instead of its alias"),
            ),
        ] {
            repo.write(&path(&SYNTHETIC), &other);
            let entry = successor(list, "Sample_Status", &target);
            add(&repo, &SYNTHETIC, &[entry]);
            match why {
                None => repo.accept(BOTH),
                Some(why) => {
                    refuse(&repo, &format!("its \"to\" in {list:?} is {target}"));
                    refuse(&repo, why);
                }
            }
        }
    }
}

#[test]
fn renamed_term_keeps_its_kind() {
    for (old, new, kinds) in [
        (
            "Sample_Status",
            "sampleRelation",
            ["class", "object property"],
        ),
        (
            "sampleRelation",
            "sampleNumber",
            ["object property", "datatype property"],
        ),
        (
            "sampleNumber",
            "PhaseOpen",
            ["datatype property", "individual"],
        ),
        ("PhaseOpen", "Phase", ["individual", "class"]),
    ] {
        let repo = removed(&[old]);
        let empty = read(&repo, &SYNTHETIC);
        add(&repo, &SYNTHETIC, &[successor("renamed", old, &oco(new))]);
        let [old_kind, new_kind] = kinds;
        refuse(
            &repo,
            &format!(
                "it is in \"renamed\", but a {old_kind} cannot have the same meaning as {}, a {new_kind}; list it in \"replaced\"",
                oco(new)
            ),
        );
        repo.write(&path(&SYNTHETIC), &empty);
        add(&repo, &SYNTHETIC, &[successor("replaced", old, &oco(new))]);
        repo.accept(BOTH);
    }
}

/// Declare `sampleRelation` as a datatype property, where `module` has it.
fn change_kind(repo: &Repo, module: &Module) {
    let file = repo.root.join(module.source);
    let text = fs::read_to_string(&file).unwrap();
    let changed = text.replace(
        "oco:sampleRelation a owl:ObjectProperty ; rdfs:domain brick:Equipment ; rdfs:range brick:Class",
        "oco:sampleRelation a owl:DatatypeProperty ; rdfs:domain brick:Equipment ; rdfs:range xsd:integer",
    );
    assert_ne!(changed, text);
    fs::write(file, changed).unwrap();
}

#[test]
fn term_cannot_change_its_kind_in_its_module() {
    let repo = removed(&[]);
    change_kind(&repo, &SYNTHETIC);
    refuse(
        &repo,
        &format!(
            "dist/synthetic.migration.json: {} changed its kind since v0.2.0, from object property to datatype property in module synthetic; use a new IRI for the new term, and list the old one in \"replaced\"",
            oco("sampleRelation")
        ),
    );
}

#[test]
fn term_cannot_change_its_kind_when_it_moves() {
    let repo = removed(&["sampleRelation"]);
    let core = [CORE_TERMS, &["sampleRelation"]].concat();
    source(&repo, &CORE, "0.3.0", &core);
    change_kind(&repo, &CORE);
    add(&repo, &SYNTHETIC, &[moved("sampleRelation", "core")]);
    refuse(
        &repo,
        "from object property to datatype property in module core; use a new IRI",
    );
    source(&repo, &CORE, "0.3.0", &core);
    repo.accept(BOTH);
}

/// What the synthetic module no longer declares at `v0.3.0`, one for each list.
const GONE: &[&str] = &["PhaseOpen", "otherRelation", "otherNumber", "Sample_Status"];

fn with_entries() -> Repo {
    let repo = removed(GONE);
    let core = [CORE_TERMS, &["otherNumber"]].concat();
    source(&repo, &CORE, "0.3.0", &core);
    add(
        &repo,
        &SYNTHETIC,
        &[
            successor("renamed", "PhaseOpen", &oco("PhaseClosed")),
            successor("replaced", "otherRelation", &oco("sampleRelation")),
            moved("otherNumber", "core"),
            retired("Sample_Status"),
        ],
    );
    repo.accept(BOTH);
    repo.release("v0.3.0");
    repo
}

/// Tagging a release moves the base, and nothing else.
#[test]
fn release_leaves_the_records_as_they_are() {
    let repo = with_entries();
    let records = || [&CORE, &SYNTHETIC].map(|module| read(&repo, module));
    let before = records();
    for tag in ["v0.4.0", "v0.5.0"] {
        repo.run(Mode::Check, BOTH).unwrap();
        repo.accept(BOTH);
        assert_eq!(records(), before);
        repo.release(tag);
    }
    repo.run(Mode::Check, BOTH).unwrap();
}

#[test]
fn unchanged_module_keeps_the_released_record() {
    let repo = with_entries();
    let released = read(&repo, &SYNTHETIC);
    let mut fewer: Value = serde_json::from_str(&released).unwrap();
    fewer["retired"] = json!([]);
    for edited in [
        fewer.to_string(),
        released.replace("\"0.1.0\"", "null"),
        released.replace("  ", " "),
        format!("{released}\n"),
    ] {
        repo.write(&path(&SYNTHETIC), &edited);
        stale(&repo);
        assert_eq!(read(&repo, &SYNTHETIC), released);
    }
    // Entries that an author wrote are refused, not overwritten.
    for entry in [
        retired("sampleNumber"),
        retired("PhaseOpen"),
        // Released with another successor or module.
        successor("renamed", "PhaseOpen", &oco("Phase")),
        successor("replaced", "otherRelation", &oco("sampleNumber")),
        moved("otherNumber", "synthetic"),
    ] {
        repo.write(&path(&SYNTHETIC), &released);
        add(&repo, &SYNTHETIC, &[entry]);
        refuse(
            &repo,
            "but module synthetic has not removed it since v0.3.0; delete the entry",
        );
    }
}

#[test]
fn next_step_starts_from_the_released_version_without_its_entries() {
    let repo = with_entries();
    let terms = without(TERMS, &[GONE, &["sampleNumber"]].concat());
    source(&repo, &SYNTHETIC, "0.3.0", &terms);
    // The author adds to the released record, whose entries are no longer true.
    add(&repo, &SYNTHETIC, &[retired("sampleNumber")]);
    stale(&repo);
    let record: Value = serde_json::from_str(&read(&repo, &SYNTHETIC)).unwrap();
    let expected = json!({
        "revision": 1, "module": "synthetic", "from": "0.2.0", "to": "0.3.0",
        "renamed": [], "replaced": [], "moved": [],
        "retired": [{"iri": oco("sampleNumber")}],
    });
    assert_eq!(record, expected);

    // A second change before the release adds to the same step.
    source(
        &repo,
        &SYNTHETIC,
        "0.3.0",
        &without(&terms, &["Other_Status"]),
    );
    add(
        &repo,
        &SYNTHETIC,
        &[successor("replaced", "Other_Status", &oco("Kept_Status"))],
    );
    repo.accept(BOTH);
    let record: Value = serde_json::from_str(&read(&repo, &SYNTHETIC)).unwrap();
    assert_eq!(record["from"], "0.2.0");
    assert_eq!(record["replaced"].as_array().unwrap().len(), 1);
    assert_eq!(record["retired"], expected["retired"]);

    // Taking every change back takes the step back too.
    source(&repo, &SYNTHETIC, "0.2.0", &without(TERMS, GONE));
    refuse(&repo, "is in \"replaced\", but module synthetic has not");
}

#[test]
fn version_that_moves_for_other_reasons_has_an_empty_record() {
    let repo = with_entries();
    let terms = without(TERMS, GONE);
    source(
        &repo,
        &SYNTHETIC,
        "0.3.0",
        &[&terms[..], &["New_Status"]].concat(),
    );
    stale(&repo);
    let record = read(&repo, &SYNTHETIC);
    assert!(record.contains("\"from\": \"0.2.0\",\n  \"to\": \"0.3.0\""));
    assert_eq!(record.matches("[]").count(), 4);
}

#[test]
fn record_must_be_complete_canonical_and_present() {
    let repo = removed(&["PhaseOpen", "PhaseClosed"]);
    add(
        &repo,
        &SYNTHETIC,
        &[retired("PhaseOpen"), retired("PhaseClosed")],
    );
    let file = "dist/synthetic.migration.json";
    // Unsorted, and still with the released versions.
    stale(&repo);
    let good = read(&repo, &SYNTHETIC);
    for (old, new) in [
        ("\"revision\": 1", "\"revision\": 2"),
        ("\"module\": \"synthetic\"", "\"module\": \"core\""),
        ("\"from\": \"0.1.0\"", "\"from\": null"),
        ("\"from\": \"0.1.0\",", ""),
        ("\"to\": \"0.2.0\"", "\"to\": \"0.1.0\""),
    ] {
        repo.write(file, &good.replace(old, new));
        stale(&repo);
    }
    for (old, new, reason) in [
        ("  \"moved\": [],\n", "", "missing field `moved`"),
        (
            "\"moved\": []",
            "\"moved\": [], \"added\": []",
            "unknown field `added`",
        ),
        ("}\n", "", "EOF"),
    ] {
        let edited = match good.rsplit_once(old) {
            Some((before, after)) => format!("{before}{new}{after}"),
            None => panic!("{old}"),
        };
        repo.write(file, &edited);
        refuse(
            &repo,
            &format!("{file}: invalid migration record: {reason}"),
        );
    }

    // Only a module that removed nothing can do without the file.
    fs::remove_file(repo.root.join(file)).unwrap();
    refuse(&repo, "and no module declares it now; list it in");
    source(&repo, &SYNTHETIC, "0.1.0", TERMS);
    repo.accept(BOTH);
    fs::remove_file(repo.root.join(file)).unwrap();
    repo.refuse(BOTH, &format!("{file}: No such file"));
    repo.accept(BOTH);
}

/// What a record cannot hold would be lost when it is written again.
#[test]
fn what_an_author_wrote_is_never_dropped() {
    let repo = removed(&["Sample_Status"]);
    let released = read(&repo, &SYNTHETIC);
    for (list, mut entry) in [
        successor("renamed", "Sample_Status", &oco("Other_Status")),
        successor("replaced", "Sample_Status", &oco("Other_Status")),
        moved("Sample_Status", "core"),
        retired("Sample_Status"),
    ] {
        entry["note"] = "why".into();
        repo.write(&path(&SYNTHETIC), &released);
        add(&repo, &SYNTHETIC, &[(list, entry)]);
        refuse(
            &repo,
            "dist/synthetic.migration.json: invalid migration record: unknown field `note`",
        );
    }
    repo.write(&path(&SYNTHETIC), "");
    refuse(&repo, "dist/synthetic.migration.json: empty file");
}

#[test]
fn unreadable_released_record_is_refused() {
    let file = "dist/synthetic.migration.json";
    for (text, reason) in [
        (Some("{}"), "invalid migration record: missing field"),
        (Some("\n"), "invalid migration record: EOF"),
        (None, "missing"),
    ] {
        let repo = released();
        match text {
            Some(text) => repo.write(file, text),
            None => fs::remove_file(repo.root.join(file)).unwrap(),
        }
        repo.release("v0.3.0");
        if text.is_some() {
            fs::remove_file(repo.root.join(file)).unwrap();
        }
        refuse(&repo, &format!("{file} at v0.3.0: {reason}"));
    }
}
