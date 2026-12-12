#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

# Print filenames only: a matched token must not end up in CI logs.
scan() {
  if git grep -lE -e "$1" -- :/ "${@:3}"; then
    echo "FAIL: $2 in tracked files" >&2
    exit 1
  else
    local status=$?
    [[ $status == 1 ]] || exit "$status"
  fi
}

scan '(^|[^[:alnum:]_./-])(/(Users|home)/[^/[:space:]]+|/root[/]|[A-Za-z]:[\\/]Users[\\/][^\\/[:space:]]+)' 'absolute home path'
# The pinned QUDT unit graph cites a public government URL containing a UUID.
scan '[[:xdigit:]]{8}(-[[:xdigit:]]{4}){3}-[[:xdigit:]]{12}' 'UUID shape' ':(top,exclude,literal)third_party/unit.ttl'
scan '(AKIA|ASIA)[0-9A-Z]{16}' 'AWS access key ID'
scan '-----BEGIN ([A-Z0-9]+ )*PRIVATE KEY( BLOCK)?-----' 'private key'
scan 'xox[abprs]-[A-Za-z0-9-]{10,}' 'Slack token'
scan '(gh[pousr]_|github_pat_)[A-Za-z0-9_]{36,}' 'GitHub token'
scan '(^|[^[:alnum:]_])sk-[A-Za-z0-9_-]{20,}' 'API token'
echo 'Tracked-file scan clean.'
