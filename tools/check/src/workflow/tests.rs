//! Mutate the checked-in workflows so the probes exercise the current CI contract.

use super::*;

const DEV: &str = include_str!("../../../../.github/workflows/pr-gate.yml");
const PROD: &str = include_str!("../../../../.github/workflows/release-gate.yml");
const SITE: &str = include_str!("../../../../.github/workflows/pages.yml");

fn reject(path: &str, old: &str, new: &str, reason: &str) {
    let source = match path {
        PR => DEV,
        RELEASE => PROD,
        PAGES => SITE,
        _ => panic!("unknown workflow"),
    };
    let edited = source.replacen(old, new, 1);
    assert_ne!(edited, source, "missing mutation target: {old}");
    let error = validate(path, &edited).unwrap_err();
    assert!(error.contains(reason), "expected {reason}, got {error}");
}

#[test]
fn all_workflows_pass() {
    validate(PR, DEV).unwrap();
    validate(RELEASE, PROD).unwrap();
    validate(PAGES, SITE).unwrap();
}

#[test]
fn pages_limits_authority_to_deployment() {
    reject(PAGES, "deploy-pages@", "deploy-pages@v5 # ", "commit SHA");
    reject(PAGES, "contents: read", "contents: write", "permissions");
    reject(
        PAGES,
        "pages: write",
        "pages: write\n      contents: write",
        "deploy permissions",
    );
    reject(
        PAGES,
        "  build:",
        "  build:\n    permissions: write-all",
        "build permissions",
    );
    reject(PAGES, "needs: build", "needs: []", "settings");
    reject(PAGES, "required: true", "required: false", "Pages on");
    reject(
        PAGES,
        "cancel-in-progress: false",
        "cancel-in-progress: true",
        "concurrency",
    );
}

#[test]
fn pages_requires_the_verified_tag_and_exact_artifact() {
    reject(PAGES, "refs/tags/${{ env.TAG }}", "main", "checkout");
    reject(PAGES, "fetch-depth: 0", "fetch-depth: 1", "checkout");
    for command in [
        "git merge-base --is-ancestor",
        "git cat-file -t",
        "jq -es",
        "[[ -f $manifest",
        "export LC_ALL=C\n          fail",
        "(cd dist && sha256sum",
        "verify \"$union\"",
        "[[ $name =~",
        "verify \"$triples\"",
        "[[ ! -e _site/$2 ]]",
        "cmp \"$1\" \"_site/$2\"",
        "[[ -f _site/brick.ttl ]]",
        "sort -u",
    ] {
        reject(PAGES, command, &format!("# {command}"), "Verify release");
    }
    reject(
        PAGES,
        "include-hidden-files: true",
        "include-hidden-files: false",
        "upload-pages-artifact",
    );
}

#[test]
fn pages_publishes_only_the_staged_files() {
    reject(
        PAGES,
        "touch _site/.nojekyll",
        "touch _site/.nojekyll _site/index.html",
        "Verify release",
    );
    reject(
        PAGES,
        "      - uses: actions/upload-pages-artifact@",
        "      - run: touch _site/index.html\n      - uses: actions/upload-pages-artifact@",
        "upload-pages-artifact",
    );
}

#[test]
fn pages_restricts_triggers_and_jobs() {
    reject(PAGES, "  push:", "  pull_request:\n  push:", "Pages on");
    reject(PAGES, "['v*']", "['*']", "Pages on");
    reject(
        PAGES,
        "jobs:",
        "jobs:\n  extra:\n    runs-on: ubuntu-latest\n    steps:\n      - run: echo extra",
        "settings",
    );
    reject(
        PAGES,
        "permissions:\n  contents: read",
        "permissions: write-all",
        "permissions",
    );
}

#[test]
fn pages_fixes_execution_and_deployment_settings() {
    reject(
        PAGES,
        "runs-on: ubuntu-latest",
        "runs-on: self-hosted",
        "settings",
    );
    reject(
        PAGES,
        "timeout-minutes: 15",
        "timeout-minutes: 60",
        "settings",
    );
    reject(PAGES, "shell: bash", "shell: sh", "defaults");
    reject(PAGES, "name: github-pages", "name: staging", "settings");
    reject(
        PAGES,
        "needs: build",
        "needs: build\n    if: always()",
        "settings",
    );
    reject(
        PAGES,
        "name: Verify release and stage Turtle",
        "name: Verify release and stage Turtle\n        continue-on-error: true",
        "Verify release",
    );
}

#[test]
fn pages_requires_semver_and_the_pushed_commit() {
    reject(
        PAGES,
        "persist-credentials: false",
        "persist-credentials: true",
        "checkout",
    );
    let semver = &SITE[SITE.find("      - name: Require a SemVer tag").unwrap()
        ..SITE.find("      - uses: actions/checkout@").unwrap()];
    reject(PAGES, semver, "", "Require a SemVer tag");
    let moved = &SITE[SITE
        .find("          if [[ $GITHUB_EVENT_NAME == push")
        .unwrap()..SITE.find("          git merge-base").unwrap()];
    assert!(moved.contains("$GITHUB_SHA^{commit}"));
    reject(PAGES, moved, "", "Verify release");
}

#[test]
fn both_gates_use_the_pinned_python() {
    for path in [PR, RELEASE] {
        reject(
            path,
            "actions/setup-python@",
            "other/setup-python@",
            "setup-python",
        );
        reject(
            path,
            "python-version-file: tools/.python-version",
            "python-version: '3.x'",
            "setup-python",
        );
    }
}

#[test]
fn action_requires_owner_repo_and_lowercase_commit() {
    let sha = "a".repeat(40);
    check_action(&format!("owner/repo/sub/path@{sha}")).unwrap();
    for name in [
        "",
        "repo",
        "/repo",
        "owner/",
        "owner//path",
        "owner/repo/",
        "a/..",
        "a/ b",
    ] {
        assert!(check_action(&format!("{name}@{sha}")).is_err());
    }
    for pin in [
        "A".repeat(40),
        "g".repeat(40),
        "a".repeat(39),
        "a".repeat(41),
    ] {
        assert!(check_action(&format!("a/b@{pin}")).is_err());
    }
    assert!(check_action("a/b").is_err());
    reject(PR, "checkout@", "checkout@v6 # ", "commit SHA");
    reject(PR, "actions/checkout@", "false # ", "invalid uses");
}

#[test]
fn only_the_expected_gate_command_runs() {
    reject(PR, "bash .agents/gate.sh", "\"true\"", "gate must run");
    reject(RELEASE, "gate.sh full", "gate.sh", "gate must run");
    reject(PR, "gate.sh", "gate.sh || true", "gate must run");
    reject(
        PR,
        "      - uses:",
        "      - run: echo extra\n      - uses:",
        "only checkout",
    );
    reject(PR, "    steps:", "    other:", "missing gate steps");
}

#[test]
fn read_only_checkout_and_shell_are_fixed() {
    for path in [PR, RELEASE] {
        reject(path, "fetch-depth: 0", "fetch-depth: 1", "checkout");
    }
    reject(PR, "contents: read", "contents: write", "permissions");
    reject(
        PR,
        "contents: read",
        "contents: read\n  issues: write",
        "permissions",
    );
    reject(
        PR,
        "  gate:",
        "  gate:\n    permissions: write-all",
        "permissions",
    );
    reject(PR, "  gate:", "  gate:\n    defaults: {}", "defaults");
    reject(PR, "shell: bash", "shell: sh", "bash shell");
    reject(
        PR,
        "persist-credentials: false",
        "persist-credentials: true",
        "checkout",
    );
    reject(PR, "actions/checkout@", "other/checkout@", "checkout");
    reject(RELEASE, "'development'", "'main'", "checkout");
}

#[test]
fn no_skipping_or_ignoring_failures() {
    for key in [
        "continue-on-error: true",
        "continue-on-error: false",
        "if: false",
    ] {
        let reason = key.split_once(':').unwrap().0;
        reject(PR, "  gate:", &format!("  gate:\n    {key}"), reason);
        reject(
            PR,
            "- run: bash",
            &format!("- {key}\n        run: bash"),
            reason,
        );
        reject(RELEASE, "- env:", &format!("- {key}\n        env:"), reason);
    }
    reject(
        PR,
        "  ci-ok:",
        "  ci-ok:\n    continue-on-error: true",
        "continue-on-error",
    );
    reject(PR, "if: always()", "if: success()", "always()");
}

#[test]
fn aggregate_checks_all_results() {
    reject(PR, "jobs:", "jobs:\n  another: {}", "every other job");
    reject(PR, "needs: [gate]", "needs: []", "every other job");
    reject(PR, "name: CI OK", "name: OK", "every other job");
    reject(PR, "run: '[[", "run: \"true\" # ", "check RESULTS");
    reject(
        RELEASE,
        "join(needs.*.result, ' ')",
        "'success'",
        "check RESULTS",
    );
}

#[test]
fn disjoint_pr_targets_and_valid_yaml() {
    reject(PR, "[development]", "[development, main]", "trigger");
    reject(RELEASE, "[main]", "[development]", "trigger");
    reject(PR, "on:", "on:\n  push:", "workflow triggers");
    reject(
        RELEASE,
        "on:",
        "on:\n  pull_request_target:",
        "workflow triggers",
    );
    reject(RELEASE, "23 6", "24 6", "workflow triggers");
    reject(PR, "  workflow_dispatch:", "", "workflow triggers");
    assert!(validate(PR, "jobs: [").is_err());
    assert!(validate(PR, "{}").unwrap_err().contains("missing jobs"));
}

#[test]
fn both_jobs_require_hosted_runners_and_time_limits() {
    for path in [PR, RELEASE] {
        for (job, minutes) in [("gate", 20), ("ci-ok", 5)] {
            let timeout = format!("timeout-minutes: {minutes}");
            let reason = format!("{job} requires {timeout}");
            reject(path, &timeout, "", &reason);
            reject(path, &timeout, "timeout-minutes: 60", &reason);
            let source = if path == PR { DEV } else { PROD };
            let (before, after) = source.split_once(&timeout).unwrap();
            let changed = after.replacen("ubuntu-latest", "self-hosted", 1);
            let error = validate(path, &format!("{before}{timeout}{changed}")).unwrap_err();
            assert_eq!(error, format!("{job} requires runs-on: ubuntu-latest"));
        }
    }
}
