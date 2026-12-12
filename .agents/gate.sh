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
  cargo build --locked --bin check --target-dir target
)
root=$PWD
check_tracked() {
  git ls-files -z -- ':(icase)*.ttl' ':(icase).github/workflows/*.yml' ':(icase).github/workflows/*.yaml' |
    "$root/tools/target/debug/check"
}
check_tracked
(
  source .github/scripts/test-checker.sh
)
echo "Gate OK ($mode): tracked-file scan, fmt, clippy, tests, workflows and Turtle."
