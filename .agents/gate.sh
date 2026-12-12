#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
mode=${1:-pr}
if [[ $# -gt 1 || ( $mode != pr && $mode != full ) ]]; then
  echo 'usage: bash .agents/gate.sh [pr|full]' >&2
  exit 2
fi

# Both modes run the same checks until a check needs a release-only budget.
bash .github/scripts/check-no-secrets.sh
(
  cd tools
  cargo fmt --all -- --check
  cargo clippy --workspace --all-targets --locked -- -D warnings
  cargo test --workspace --locked
)
git ls-files -z -- '*.ttl' '.github/workflows/*.yml' '.github/workflows/*.yaml' |
  cargo run --quiet --locked --manifest-path tools/Cargo.toml --bin check
echo "Gate OK ($mode): tracked-file scan, fmt, clippy, tests, workflows and Turtle."
