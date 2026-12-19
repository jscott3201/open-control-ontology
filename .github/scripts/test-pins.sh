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

cp -R "$root"/{extensions,dist,CHANGELOG.md} .
reject 'no base release to compare versions with' --check-extension

# Release the files as they stand, under a version that no real tag has.
printf '## [1.2.3] - 2026-12-19\n' > CHANGELOG.md
sed 's/^  "release": .*/  "release": "1.2.3",/' "$root/dist/modules.json" > dist/modules.json
git add .
git -c user.name=Test -c user.email=test@example.com -c commit.gpgSign=false commit -qm release
git -c tag.gpgSign=false tag v1.2.3
git update-ref refs/remotes/origin/main HEAD
"$verifier" --check-extension >/dev/null

# Change, remove and add one triple of a class in the shipped Turtle, then
# change one of a term that is not a class.
source=extensions/brick_extension_oco.ttl
differs='module core: triples differ from v1.2.3: expected owl:versionInfo higher than'
sed 's/"Demand Override Status"@en/"Changed"@en/' "$root/$source" > "$source"
reject "$differs" --check-extension
sed 's/tag:Demand, tag:Overridden,/tag:Overridden,/' "$root/$source" > "$source"
reject "$differs" --check-extension
cp "$root/$source" "$source"
echo 'oco:Demand_Override_Status rdfs:comment "Added"@en .' >> "$source"
reject "$differs" --check-extension
sed 's/"Maximum Value"@en/"Changed"@en/' "$root/$source" > "$source"
reject "$differs" --check-extension
cp "$root/$source" "$source"

# Rename a class of the shipped Turtle under a higher version, and do not say so.
# With an entry for it, only the generated files are left to write.
sed 's/Demand_Override_Status/Demand_Event_Status/; s/versionInfo "0.1.0"/versionInfo "0.2.0"/' "$root/$source" > "$source"
record=dist/core.migration.json
oco='https://w3id.org/open-control/brick#'
reject "$record: module core has removed ${oco}Demand_Override_Status since v1.2.3" --write-extension
git diff --quiet -- dist
sed "s|\"renamed\": \[\]|\"renamed\": [{\"from\": \"${oco}Demand_Override_Status\", \"to\": \"${oco}Demand_Event_Status\"}]|" \
  "$root/$record" > "$record"
"$verifier" --write-extension >/dev/null
"$verifier" --check-extension >/dev/null
grep -Fq '"from": "0.1.0"' "$record"
git restore "$source" dist

for name in dist/{brick-extension.nt,open-control.nt,modules.json}; do
  echo stale >> "$name"
  reject "$name: stale output" --check-extension
  git restore "$name"
done
echo stale >> "$record"
reject "$record: invalid migration record" --check-extension
git restore "$record"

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
