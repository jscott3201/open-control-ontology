//! Pages is not a CI OK provider. Only the job consuming the verified artifact
//! may request deployment permissions. Dispatch selects a tag, not its branch.

use super::{Value, check_action, yaml};

// Compare parsed YAML, not substrings: a commented-out check, an extra step or
// an override of the shell/environment must not satisfy the release contract.
// Action versions can be updated independently, subject to the shared pin rule.
pub(super) fn validate(mut doc: Value) -> Result<(), String> {
    for id in ["build", "deploy"] {
        let steps = doc
            .get_mut("jobs")
            .and_then(|jobs| jobs.get_mut(id))
            .and_then(|job| job.get_mut("steps"))
            .and_then(Value::as_sequence_mut)
            .ok_or_else(|| format!("missing Pages {id} steps"))?;
        for step in steps {
            if let Some(action) = step.get_mut("uses") {
                let pin = action.as_str().ok_or("invalid uses")?;
                *action = Value::String(check_action(pin)?.to_owned());
            }
        }
    }
    let expected = yaml(CONTRACT)?;
    for key in ["on", "permissions", "defaults", "concurrency"] {
        if doc[key] != expected[key] {
            return Err(format!("unexpected Pages {key}"));
        }
    }
    for id in ["build", "deploy"] {
        let job = &doc["jobs"][id];
        let required = &expected["jobs"][id];
        if job["permissions"] != required["permissions"] {
            return Err(format!("unexpected Pages {id} permissions"));
        }
        let steps = required["steps"]
            .as_sequence()
            .ok_or("invalid Pages contract")?;
        for (index, step) in steps.iter().enumerate() {
            if job["steps"][index] != *step {
                let label = step["uses"]
                    .as_str()
                    .or_else(|| step["name"].as_str())
                    .unwrap_or("unknown");
                return Err(format!("unexpected Pages {id} step: {label}"));
            }
        }
    }
    if doc != expected {
        return Err("unexpected Pages workflow or job settings".into());
    }
    Ok(())
}

const CONTRACT: &str = r#"
name: Publish extension Turtle
on:
  push: {tags: ['v*']}
  workflow_dispatch:
    inputs:
      tag: {description: Annotated release tag on main, type: string, required: true}
permissions: {contents: read}
defaults: {run: {shell: bash}}
concurrency: {group: pages, cancel-in-progress: false}
jobs:
  build:
    runs-on: ubuntu-latest
    timeout-minutes: 10
    env:
      TAG: ${{ github.event_name == 'push' && github.ref_name || inputs.tag }}
    steps:
      - name: Require a SemVer tag
        run: |
          export LC_ALL=C
          num='(0|[1-9][0-9]*)'
          pre="($num|[0-9]*[A-Za-z-][0-9A-Za-z-]*)"
          meta='[0-9A-Za-z-]+'
          semver="^v$num\\.$num\\.$num(-$pre(\\.$pre)*)?(\\+$meta(\\.$meta)*)?$"
          [[ $TAG =~ $semver ]] || { echo 'Expected v<semver> release tag' >&2; exit 1; }
      - uses: actions/checkout
        with:
          ref: refs/tags/${{ env.TAG }}
          fetch-depth: 0
          persist-credentials: false
      - name: Verify release and stage Turtle
        run: |
          fail() { echo "$1" >&2; exit 1; }
          ref="refs/tags/$TAG"
          [[ $(git cat-file -t "$ref") == tag ]] || fail 'Expected an annotated tag'
          commit=$(git rev-parse --verify "$ref^{commit}")
          [[ $(git rev-parse HEAD) == "$commit" ]] || fail 'Checkout does not match tag'
          if [[ $GITHUB_EVENT_NAME == push ]]; then
            [[ $(git rev-parse --verify "$GITHUB_SHA^{commit}") == "$commit" ]] || fail 'Tag moved since push'
          fi
          git merge-base --is-ancestor "$commit" origin/main || fail 'Release is not on origin/main'
          manifest=dist/modules.json
          [[ -f $manifest && ! -L $manifest ]] || fail 'Release has no manifest'
          jq -es --arg release "${TAG#v}" 'length == 1 and .[0].release == $release' "$manifest" > /dev/null ||
            fail 'The manifest release must match the tag'
          (
            cd dist
            sha256sum -c brick-extension.nt.sha256
            sha256sum brick-extension.nt | cmp - brick-extension.nt.sha256
          )
          source=extensions/brick_extension_oco.ttl
          [[ -f $source && ! -L $source ]] || fail 'Expected a regular Turtle file'
          mkdir _site
          git show "$commit:$source" > _site/brick.ttl
          cmp "$source" _site/brick.ttl
          touch _site/.nojekyll
      - uses: actions/upload-pages-artifact
        with: {path: _site/, include-hidden-files: true}
  deploy:
    needs: build
    runs-on: ubuntu-latest
    timeout-minutes: 15
    permissions: {pages: write, id-token: write}
    environment:
      name: github-pages
      url: ${{ steps.deployment.outputs.page_url }}
    steps:
      - uses: actions/deploy-pages
        id: deployment
"#;
