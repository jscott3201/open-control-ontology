#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
mode=${1:-pr}
if [[ $# -gt 1 || ( $mode != pr && $mode != full ) ]]; then
  echo 'usage: bash .agents/gate.sh [pr|full]' >&2
  exit 2
fi

version=$(cat tools/.python-version)
python=python3
if ! actual=$("$python" --version 2>/dev/null) || [[ $actual != "Python $version" ]]; then
  python=$(uv python find "$version" 2>/dev/null) || python=''
  if [[ -z $python ]] || ! actual=$("$python" --version 2>/dev/null) || [[ $actual != "Python $version" ]]; then
    echo "The gate requires Python $version on PATH or discoverable by uv" >&2
    exit 1
  fi
fi

if [[ $mode == full ]]; then
  cargo clean --manifest-path tools/Cargo.toml --target-dir tools/target
fi
bash .github/scripts/check-no-secrets.sh
bash .github/scripts/test-scan.sh
git ls-files --error-unmatch CHANGELOG.md changelog.d/README.md \
  scripts/{changelog,changelog_pin_commits,test_changelog}.py \
  scripts/release/{changelog_notes,test_changelog_notes}.py >/dev/null
"$python" scripts/changelog.py check
"$python" -m unittest discover -s scripts -p 'test_changelog.py'
"$python" -m unittest discover -s scripts/release
(
  cd tools
  cargo fmt --all -- --check
  cargo clippy --workspace --all-targets --locked -- -D warnings
  cargo test --workspace --locked
  cargo build --locked --bins --target-dir target
)
root=$PWD
check_tracked() {
  # Only pins parses vendored graphs and the extension, without a base IRI.
  git ls-files -z -- ':(icase)*.ttl' ':(icase).github/workflows/*.yml' ':(icase).github/workflows/*.yaml' \
    ':(exclude)third_party/' ':(exclude)extensions/brick_extension_oco.ttl' |
    "$root/tools/target/debug/check"
}
check_tracked
(
  source .github/scripts/test-checker.sh
)
check_vendor_set() {
  git ls-files -- third_party/ | diff -u <(printf '%s\n' third_party/{Brick.ttl,README.md,quantitykind.ttl,unit.ttl}) -
}
git ls-files --error-unmatch pins/upstream.json extensions/brick_extension_oco.ttl \
  checks/classes.ttl dist/{brick-extension,open-control}.nt{,.sha256} \
  dist/modules.json dist/core.migration.json \
  extensions/operations.ttl dist/operations.nt{,.sha256} dist/operations.migration.json \
  tests/operations/instances/{cases,claims,wrong-case,wrong-state,wrong-revision,wrong-claim}.ttl \
  tests/operations/expected/{declarations,cases,claims,wrong-case,wrong-state,wrong-revision,wrong-claim}.json >/dev/null
check_vendor_set
git ls-files --error-unmatch tools/{.python-version,requirements.in,requirements.txt} \
  tests/declarations/{derived,metadata,invalid}.ttl \
  tests/instances/signals.ttl tests/expected/{derived,signals}.json \
  tests/instances/{measured,wrong-observation}.ttl tests/expected/{measured,wrong-observation}.json \
  tests/instances/equipment.ttl tests/expected/equipment.json \
  tests/instances/{bounds,out-of-bounds,reading-value,reading-time}.ttl \
  tests/expected/{bounds,out-of-bounds,reading-value,reading-time}.json \
  tests/instances/demand-override{,-multiple-values}.ttl \
  tests/expected/demand-override{,-multiple-values}.json \
  tests/instances/{valid,wrong-unit,orphan,quantity,disjoint,decks,sparql}.ttl \
  tests/expected/{declarations,metadata,invalid,valid,wrong-unit,orphan,quantity,disjoint,decks,sparql}.json \
  tools/check/tests/modules/synthetic/{extension,declarations/incomplete,instances/{open,wrong}-event}.ttl \
  tools/check/tests/modules/synthetic/expected/{declarations,incomplete,{open,wrong}-event}.json >/dev/null
(
  scratch=$(mktemp -d)
  trap 'rm -rf "$scratch"' EXIT
  "$python" -m venv "$scratch/venv"
  export PATH="$scratch/venv/bin:$PATH"
  python -m pip install --disable-pip-version-check -q --require-hashes --only-binary=:all: -r tools/requirements.txt
  "$root/tools/target/debug/pins" --qualify "$scratch/pairs"
  # A synthetic module beside core, in a test tree. It is ignored elsewhere,
  # because it needs pySHACL.
  synthetic=extension::synthetic::synthetic_module_passes_the_gate
  cargo test --locked --manifest-path "$root/tools/Cargo.toml" --bin pins -- --ignored |
    tee "$scratch/ignored.log"
  if ! grep -Fxq "test $synthetic ... ok" "$scratch/ignored.log"; then
    echo "The synthetic module was not tested: expected $synthetic to pass" >&2
    exit 1
  fi
)
(
  source .github/scripts/test-pins.sh
)
echo "Gate OK ($mode): tracked-file scan, changelog, fmt, clippy, tests, workflows, Turtle, upstream pins, extension, module rules and versions, migration records, union, release manifest and SHACL parity."
