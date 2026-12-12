//! Enforce full action pins and complete CI OK dependencies in gate workflows.

use std::collections::BTreeSet;
use yaml_serde::Value;

fn check_action(node: &Value) -> Result<(), String> {
    if let Some(action) = node.get("uses") {
        let pinned = action
            .as_str()
            .and_then(|s| s.rsplit_once('@'))
            .is_some_and(|(_, sha)| sha.len() == 40 && sha.bytes().all(|b| b.is_ascii_hexdigit()));
        if !pinned {
            return Err("uses must pin a full commit SHA".into());
        }
    }
    Ok(())
}

pub fn validate(text: &str) -> Result<(), String> {
    let doc: Value = yaml_serde::from_str(text).map_err(|e| e.to_string())?;
    let jobs = doc["jobs"].as_mapping().ok_or("missing jobs")?;
    let mut expected = BTreeSet::new();
    for (id, job) in jobs {
        check_action(job)?;
        if let Some(steps) = job["steps"].as_sequence() {
            for step in steps {
                check_action(step)?;
            }
        }
        let id = id.as_str().ok_or("invalid job ID")?;
        if id != "ci-ok" {
            expected.insert(id);
        }
    }
    let aggregate = &doc["jobs"]["ci-ok"];
    if aggregate["name"] != "CI OK" || aggregate["if"] != "always()" {
        return Err("ci-ok must always run as CI OK".into());
    }
    let needs = aggregate["needs"]
        .as_sequence()
        .ok_or("CI OK needs a job list")?
        .iter()
        .map(|id| id.as_str().ok_or("invalid needs entry"))
        .collect::<Result<BTreeSet<_>, _>>()?;
    if expected.is_empty() || needs != expected {
        return Err("CI OK must need every other job".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const GATE: &str = include_str!("../../../.github/workflows/pr-gate.yml");

    #[test]
    fn refuses_tag_instead_of_commit() {
        let edited = GATE.replace("checkout@", "checkout@v6 # ");
        assert!(validate(&edited).unwrap_err().contains("full commit SHA"));
    }

    #[test]
    fn refuses_unaccounted_job() {
        let edited = GATE.replace("jobs:", "jobs:\n  another: {runs-on: ubuntu-latest}");
        assert!(validate(&edited).unwrap_err().contains("every other job"));
    }
}
