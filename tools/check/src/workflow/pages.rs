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
          export LC_ALL=C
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
          # A file of triples and the sidecar that repeats its SHA-256.
          verify() {
            for file in "$1" "$1.sha256"; do
              [[ -f $file && ! -L $file ]] || fail "Release has no $file"
            done
            (cd dist && sha256sum "${1#dist/}") | cmp - "$1.sha256" || fail "$1 does not match its checksum"
          }
          publish() {
            [[ -f $1 && ! -L $1 ]] || fail "Release has no $1"
            [[ ! -e _site/$2 ]] || fail "Two sources for $2"
            git show "$commit:$1" > "_site/$2"
            cmp "$1" "_site/$2"
          }
          union=dist/open-control.nt
          verify "$union"
          mkdir _site
          # N-Triples is Turtle.
          publish "$union" open-control.ttl
          modules=$(jq -r '.modules | to_entries[] | [.key, .value.namespace] | @tsv' "$manifest") ||
            fail 'The manifest lists no modules'
          parts=(/dev/null)
          while IFS=$'\t' read -r name namespace; do
            # The name becomes part of a path.
            [[ $name =~ ^[a-z][a-z0-9]*(-[a-z0-9]+)*$ ]] || fail "Bad module name in the manifest: $name"
            triples=dist/$name.nt source=extensions/$name.ttl page=$name.ttl
            if [[ $name == core ]]; then
              triples=dist/brick-extension.nt source=extensions/brick_extension_oco.ttl page=brick.ttl
            fi
            verify "$triples"
            publish "$source" "$page"
            if [[ $namespace == 'https://w3id.org/open-control/brick#' ]]; then parts+=("$triples"); fi
          done <<< "$modules"
          [[ -f _site/brick.ttl ]] || fail 'The manifest has no core module'
          sort -u "${parts[@]}" | cmp - "$union" || fail "$union is not the union of its modules"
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
