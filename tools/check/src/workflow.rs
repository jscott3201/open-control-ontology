//! Check the two required-status workflows and the separate Pages deployment.

use yaml_serde::Value;

pub const PR: &str = ".github/workflows/pr-gate.yml";
pub const RELEASE: &str = ".github/workflows/release-gate.yml";
pub const PAGES: &str = ".github/workflows/pages.yml";

mod pages;

fn check_action(action: &str) -> Result<&str, String> {
    let (name, sha) = action.split_once('@').ok_or("missing action pin")?;
    if !name.contains('/')
        || name.split('/').any(|part| {
            matches!(part, "" | "." | "..")
                || !part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        })
    {
        return Err("expected owner/repo[/path]".into());
    }
    if sha.len() != 40 || !sha.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err("uses must pin a full lowercase commit SHA".into());
    }
    Ok(name)
}

fn check_node(node: &Value, aggregate: bool) -> Result<(), String> {
    if let Some(action) = node.get("uses") {
        check_action(action.as_str().ok_or("invalid uses")?)?;
    }
    for key in ["continue-on-error", "permissions", "defaults"] {
        if node.get(key).is_some() {
            return Err(format!("forbidden job or step override: {key}"));
        }
    }
    if aggregate {
        if node["if"] != "always()" {
            return Err("ci-ok must run with if: always()".into());
        }
    } else if node.get("if").is_some() {
        return Err("unexpected if on job or step".into());
    }
    Ok(())
}

fn yaml(text: &str) -> Result<Value, String> {
    yaml_serde::from_str(text).map_err(|e| e.to_string())
}

pub fn validate(path: &str, text: &str) -> Result<(), String> {
    let (triggers, command) = match path {
        PAGES => return pages::validate(yaml(text)?),
        PR => (
            "pull_request: {branches: [development]}\nworkflow_dispatch:",
            "bash .agents/gate.sh",
        ),
        RELEASE => (
            "push: {branches: [development, main]}\n\
             pull_request: {branches: [main]}\n\
             schedule: [{cron: '23 6 * * *'}]\n\
             workflow_dispatch:",
            "bash .agents/gate.sh full",
        ),
        _ => return Err("a new workflow needs its own contract in workflow.rs first".into()),
    };
    let doc = yaml(text)?;
    let jobs = doc["jobs"].as_mapping().ok_or("missing jobs")?;
    for (id, job) in jobs {
        check_node(job, id == "ci-ok")?;
        if let Some(steps) = job["steps"].as_sequence() {
            for step in steps {
                check_node(step, false)?;
            }
        }
    }
    if doc["on"] != yaml(triggers)? {
        return Err("unexpected workflow triggers (on)".into());
    }
    if doc["permissions"] != yaml("contents: read")? {
        return Err("permissions must be contents: read only".into());
    }
    if doc["defaults"] != yaml("run: {shell: bash}")? {
        return Err("expected default bash shell".into());
    }
    let ci = &doc["jobs"]["ci-ok"];
    if jobs.len() != 2 || ci["name"] != "CI OK" || ci["needs"] != yaml("[gate]")? {
        return Err("CI OK must need every other job (gate)".into());
    }
    for (id, minutes) in [("gate", 20), ("ci-ok", 5)] {
        let job = &doc["jobs"][id];
        if job["runs-on"] != "ubuntu-latest" {
            return Err(format!("{id} requires runs-on: ubuntu-latest"));
        }
        if job["timeout-minutes"] != minutes {
            return Err(format!("{id} requires timeout-minutes: {minutes}"));
        }
    }
    let results = yaml(
        r#"
- env:
    RESULTS: ${{ join(needs.*.result, ' ') }}
  run: '[[ "$RESULTS" =~ ^success([[:space:]]success)*$ ]]'
"#,
    )?;
    if ci["steps"] != results {
        return Err("CI OK must check RESULTS exactly".into());
    }
    let steps = doc["jobs"]["gate"]["steps"]
        .as_sequence()
        .ok_or("missing gate steps")?;
    let [checkout, python, run] = steps.as_slice() else {
        return Err("expected only checkout, setup-python and gate".into());
    };
    if !python["uses"]
        .as_str()
        .is_some_and(|s| s.starts_with("actions/setup-python@"))
        || python["with"] != yaml("python-version-file: tools/.python-version")?
        || python.as_mapping().is_none_or(|m| m.len() != 2)
    {
        return Err("expected setup-python with the qualification version file".into());
    }
    let options = if path == RELEASE {
        yaml(
            "persist-credentials: false\nfetch-depth: 0\nref: ${{ github.event_name == 'schedule' && 'development' || github.sha }}",
        )?
    } else {
        yaml("persist-credentials: false\nfetch-depth: 0")?
    };
    if !checkout["uses"]
        .as_str()
        .is_some_and(|s| s.starts_with("actions/checkout@"))
        || checkout["with"] != options
        || checkout.as_mapping().is_none_or(|m| m.len() != 2)
    {
        return Err(
            "expected checkout with persist-credentials: false, fetch-depth: 0 and correct ref"
                .into(),
        );
    }
    if run != &yaml(&format!("run: {command}"))? {
        return Err(format!("gate must run exactly {command}"));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
