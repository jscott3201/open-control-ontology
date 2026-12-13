# Sourced in a subshell by gate.sh to exercise its actual Git pathspec and binary.
repo=$(mktemp -d)
trap 'rm -rf "$repo"' EXIT
git init -q "$repo"
cd "$repo"

reject() {
  local output status=0
  output=$(check_tracked 2>&1) || status=$?
  if [[ $status != 1 || $output != *"$1"* ]]; then
    echo "Expected rejection for $1; got $status: $output" >&2
    exit 1
  fi
}

reject 'missing required workflows'
mkdir -p .github/workflows
cp "$root"/.github/workflows/{pr,release}-gate.yml .github/workflows/
git add .github/workflows/pr-gate.yml
reject 'missing required workflows: .github/workflows/release-gate.yml'
git add .github/workflows/release-gate.yml
reject 'missing required workflows: .github/workflows/pages.yml'
cp "$root"/.github/workflows/pages.yml .github/workflows/
git add .github/workflows/pages.yml
git rm -q --cached .github/workflows/pr-gate.yml
reject 'missing required workflows: .github/workflows/pr-gate.yml'
git add .github/workflows/pr-gate.yml

# A second CI OK must be rejected by the real Git pathspec and checker together.
for ext in yml yaml YML YAML; do
  extra=".github/workflows/extra.$ext"
  cat > "$extra" <<'EOF'
on: pull_request
permissions: write-all
jobs:
  rogue:
    name: CI OK
    runs-on: ubuntu-latest
    steps:
      - run: "true"
EOF
  git add "$extra"
  reject "$extra: a new workflow needs its own contract in workflow.rs first"
  git rm -qf "$extra"
done

fixtures=tools/check/tests/fixtures
mkdir -p "$fixtures"
cp "$root/$fixtures/good.ttl" "$fixtures/bad.ttl"
git add "$fixtures/bad.ttl"
reject 'negative fixture unexpectedly parsed'
cp "$root/$fixtures/bad.ttl" "$fixtures/bad.ttl"

cp "$fixtures/bad.ttl" probe.ttl
git add probe.ttl
reject 'probe.ttl: Parser error'
git rm -qf probe.ttl
cp "$root/tools/check/tests/fixtures/bad.ttl" probe.TTL
git add probe.TTL
reject 'probe.TTL: Parser error'
rm probe.TTL
reject 'probe.TTL: No such file'
ln -s "$root/tools/check/tests/fixtures/good.ttl" probe.TTL
reject 'probe.TTL: expected a regular file'
echo 'Checker probes passed.'
