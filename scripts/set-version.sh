#!/bin/sh
# Sets the plugin's version everywhere it is written.
#   scripts/set-version.sh 0.2.0      (a leading "v", as in a tag name, is dropped)
# The release workflow runs this with the version you type, so the .kpz and the
# builder binaries attached to a release always carry that release's number.
set -eu
cd "$(dirname "$0")/.."
v=${1#v}
echo "$v" | grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+$' || { echo "not a version: ${1:-}" >&2; exit 1; }
today=$(date -u +%Y-%m-%d)

f=plugin/Koha/Plugin/Pro/Koha/CarouselPlus.pm
sed -i.bak -e "s/^our \$VERSION *= *'[^']*';/our \$VERSION         = '$v';/" \
           -e "s/date_updated    => '[^']*'/date_updated    => '$today'/" "$f" && rm -f "$f.bak"
grep -q "^our \$VERSION *= *'$v';" "$f" || { echo "no version found in $f" >&2; exit 1; }

c=builder/Cargo.toml
sed -i.bak "0,/^version = \"[^\"]*\"/s//version = \"$v\"/" "$c" && rm -f "$c.bak"
grep -q "^version = \"$v\"" "$c" || { echo "no version found in $c" >&2; exit 1; }

p=frontend/package.json
sed -i.bak "s/^  \"version\": \"[^\"]*\"/  \"version\": \"$v\"/" "$p" && rm -f "$p.bak"
grep -q "\"version\": \"$v\"" "$p" || { echo "no version found in $p" >&2; exit 1; }

echo "version set to $v"
