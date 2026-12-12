# Exercise the real offline verifier on disposable copies of the pinned inputs.
repo=$(mktemp -d)
trap 'rm -rf "$repo"' EXIT
cd "$repo"
mkdir pins third_party
cp "$root"/third_party/{Brick.ttl,unit.ttl,quantitykind.ttl,README.md} third_party/
git init -q
git add third_party/
check_vendor_set
touch third_party/extra
git add third_party/extra
if check_vendor_set >/dev/null; then
  echo 'Accepted an extra tracked vendor file' >&2
  exit 1
fi
git rm -qf third_party/extra
manifest=pins/upstream.json
verifier="$root/tools/target/debug/pins"
status=0
output=$("$verifier" --qualify 2>&1) || status=$?
if [[ $status != 2 || $output != *'--qualify scratch-directory'* ]]; then
  echo "Missing qualification directory: expected usage and exit 2; got $status: $output" >&2
  exit 1
fi
cp "$root/$manifest" "$manifest"

reject() {
  local output status=0
  output=$("$verifier" "${@:2}" 2>&1) || status=$?
  if [[ $status != 1 || $output != *"$1"* ]]; then
    echo "Expected rejection for $1; got $status: $output" >&2
    exit 1
  fi
}

mkdir extensions dist
cp "$root/extensions/brick_extension_oco.ttl" extensions/
cp "$root"/dist/brick-extension.nt{,.sha256} dist/
echo stale >> dist/brick-extension.nt
reject 'dist/brick-extension.nt: stale output' --check-extension

sed '/"brick": {/a\
    "unexpected": true,
' "$root/$manifest" > "$manifest"
reject 'unknown field `unexpected`'
# Change both Brick and REC so the inlining check passes before hashing.
sed 's/"sha256": "[^"]*"/"sha256": "0000000000000000000000000000000000000000000000000000000000000000"/' "$root/$manifest" > "$manifest"
reject 'Brick.ttl SHA-256 mismatch'
sed 's/"reference_only": true/"reference_only": false/' "$root/$manifest" > "$manifest"
reject 's223 requires a commit-pinned reference only'
cp "$root/$manifest" "$manifest"
rm third_party/Brick.ttl
reject 'third_party/Brick.ttl: No such file'
cp "$root/third_party/Brick.ttl" third_party/
printf 'X' | dd of=third_party/Brick.ttl bs=1 count=1 conv=notrunc 2>/dev/null
reject 'third_party/Brick.ttl SHA-256 mismatch'
echo 'Upstream pin probes passed.'
