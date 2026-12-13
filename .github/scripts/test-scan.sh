#!/usr/bin/env bash
# Invoke the real scanner from below a throwaway repository's root.
set -euo pipefail
scanner="$PWD/.github/scripts/check-no-secrets.sh"
repo=$(mktemp -d)
trap 'rm -rf "$repo"' EXIT
git init -q "$repo"
mkdir "$repo/subdir"
cd "$repo/subdir"
touch ../probe
git add ../probe

reject() {
  printf '%s\n' "$1" > "${3:-../probe}"
  local output status=0
  output=$(bash "$scanner" 2>&1) || status=$?
  if [[ $status != 1 || $output != *"FAIL: $2 in tracked files"* ]]; then
    echo "Expected rejection for $2; got $status: $output" >&2
    exit 1
  fi
}

for path in /Users /home; do
  reject "$path/example" 'absolute home path'
done
reject 'path=/root'/project 'absolute home path'
reject 'C:\Users''\example\project' 'absolute home path'
reject 'D:/Users''/example' 'absolute home path'
reject 'token=sk-''abcdefghijklmnopqrstuvwxyz' 'API token'
reject 'AKIA''0123456789ABCDEF' 'AWS access key ID'
reject 'xoxb-''0123456789' 'Slack token'
reject 'ghp_''abcdefghijklmnopqrstuvwxyz0123456789' 'GitHub token'
reject '01234567-89ab-cdef-''0123-456789abcdef' 'UUID shape'
for kind in '' 'DSA ' 'ENCRYPTED ' 'RSA ' 'PGP '; do
  reject "-----BEGIN ${kind}PRIVATE KEY-----" 'private key'
done
cat > ../probe <<'EOF'
task-abcdefghijklmnopqrstuvwxyz
brick:desk-occupancy-temperature-sensor
https://example.org/home/overview
relative/root/file
-----BEGIN PUBLIC KEY-----
EOF
mkdir ../third_party
unit=../third_party/unit.ttl
other=../third_party/other.ttl
uuid='01234567-89ab-cdef-''0123-456789abcdef'
echo "$uuid" > "$unit"
touch "$other"
git add "$unit" "$other"
bash "$scanner"
reject "$uuid" 'UUID shape' "$other"
: > "$other"
reject /home'/example' 'absolute home path' "$unit"
echo 'Scanner probes passed.'
