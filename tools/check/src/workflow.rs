//! Check action pins and the two workflows that supply the required status.

use yaml_serde::Value;

pub const PR: &str = ".github/workflows/pr-gate.yml";
pub const RELEASE: &str = ".github/workflows/release-gate.yml";

fn check_action(action: &str) -> Result<(), String> {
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
    Ok(())
}

fn check_node(node: &Value, gating: bool, aggregate: bool) -> Result<(), String> {
    if let Some(action) = node.get("uses") {
        check_action(action.as_str().ok_or("invalid uses")?)?;
    }
    if gating {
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
    }
    Ok(())
}

fn yaml(text: &str) -> Result<Value, String> {
    yaml_serde::from_str(text).map_err(|e| e.to_string())
}

pub fn validate(path: &str, text: &str) -> Result<(), String> {
    let doc = yaml(text)?;
    let jobs = doc["jobs"].as_mapping().ok_or("missing jobs")?;
    let gating = matches!(path, PR | RELEASE);
    for (id, job) in jobs {
        check_node(job, gating, id == "ci-ok")?;
        if let Some(steps) = job["steps"].as_sequence() {
            for step in steps {
                check_node(step, gating, false)?;
            }
        }
    }
    if !gating {
        return Ok(());
    }
    if doc["permissions"] != yaml("contents: read")? {
        return Err("permissions must be contents: read only".into());
    }
    if doc["defaults"] != yaml("run: {shell: bash}")? {
        return Err("expected default bash shell".into());
    }
    let (branches, command) = if path == PR {
        ("[development]", "bash .agents/gate.sh")
    } else {
        ("[main]", "bash .agents/gate.sh full")
    };
    if doc["on"]["pull_request"] != yaml(&format!("branches: {branches}"))? {
        return Err("unexpected pull request trigger".into());
    }
    let ci = &doc["jobs"]["ci-ok"];
    if jobs.len() != 2 || ci["name"] != "CI OK" || ci["needs"] != yaml("[gate]")? {
        return Err("CI OK must need every other job (gate)".into());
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
    let [checkout, run] = steps.as_slice() else {
        return Err("expected only checkout and gate".into());
    };
    let options = if path == RELEASE {
        yaml(
            "persist-credentials: false\nref: ${{ github.event_name == 'schedule' && 'development' || github.sha }}",
        )?
    } else {
        yaml("persist-credentials: false")?
    };
    if !checkout["uses"]
        .as_str()
        .is_some_and(|s| s.starts_with("actions/checkout@"))
        || checkout["with"] != options
        || checkout.as_mapping().is_none_or(|m| m.len() != 2)
    {
        return Err("expected checkout with persist-credentials: false and correct ref".into());
    }
    if run != &yaml(&format!("run: {command}"))? {
        return Err(format!("gate must run exactly {command}"));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
