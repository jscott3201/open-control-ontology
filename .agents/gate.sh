#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
mode=${1:-pr}
if [[ $# -gt 1 || ( $mode != pr && $mode != full ) ]]; then
  echo 'usage: bash .agents/gate.sh [pr|full]' >&2
  exit 2
fi

if [[ $mode == full ]]; then
  cargo clean --manifest-path tools/Cargo.toml --target-dir tools/target
fi
bash .github/scripts/check-no-secrets.sh
bash .github/scripts/test-scan.sh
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
  checks/classes.ttl dist/brick-extension.nt{,.sha256} >/dev/null
check_vendor_set
"$root/tools/target/debug/pins" --check-extension
(
  source .github/scripts/test-pins.sh
)
echo "Gate OK ($mode): tracked-file scan, fmt, clippy, tests, workflows, Turtle, upstream pins and extension."
