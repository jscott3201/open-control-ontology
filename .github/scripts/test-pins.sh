# Exercise the real offline verifier on disposable copies of the pinned inputs.
repo=$(mktemp -d)
trap 'rm -rf "$repo"' EXIT
cd "$repo"
mkdir pins third_party
cp "$root"/third_party/{Brick,unit,quantitykind}.ttl.gz third_party/
manifest=pins/upstream.json
verifier="$root/tools/target/debug/pins"
cp "$root/$manifest" "$manifest"
"$verifier" >/dev/null

reject() {
  local output status=0
  output=$("$verifier" 2>&1) || status=$?
  if [[ $status != 1 || $output != *"$1"* ]]; then
    echo "Expected rejection for $1; got $status: $output" >&2
    exit 1
  fi
}

sed '/"brick": {/a\
    "unexpected": true,
' "$root/$manifest" > "$manifest"
reject 'unknown field `unexpected`'
sed '/"qudt_unit": {/,/^  }/s/"sha256": "[^"]*"/"sha256": "0000000000000000000000000000000000000000000000000000000000000000"/' "$root/$manifest" > "$manifest"
reject 'unit SHA-256 mismatch'
sed 's/"reference_only": true/"reference_only": false/' "$root/$manifest" > "$manifest"
reject 's223 requires a commit-pinned reference only'
cp "$root/$manifest" "$manifest"
rm third_party/Brick.ttl.gz
reject 'third_party/Brick.ttl.gz: No such file'
cp "$root/third_party/Brick.ttl.gz" third_party/
printf 'X' | dd of=third_party/Brick.ttl.gz bs=1 count=1 conv=notrunc 2>/dev/null
reject 'third_party/Brick.ttl.gz SHA-256 mismatch'
echo 'Upstream pin probes passed.'
