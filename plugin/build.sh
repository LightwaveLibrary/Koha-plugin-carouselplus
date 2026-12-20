#!/bin/sh
# Packages the Koha plugin as a .kpz (a zip of the Koha/ tree) in ../dist/.
#
# Build the parts first (the release workflow does all of this):
#   (cd ../frontend && npm ci && npm run build)          -> CarouselPlus/dist/
#   Rust builder for each CPU, copied into CarouselPlus/bin/ as
#   carouselplus-builder-x86_64 and carouselplus-builder-aarch64
set -eu
cd "$(dirname "$0")"
P=Koha/Plugin/Pro/Koha/CarouselPlus
VERSION=$(sed -n "s/^our \$VERSION *= *'\(.*\)';/\1/p" "$P.pm")

[ -f "$P/dist/carousel.js" ] && [ -f "$P/dist/configure.js" ] || {
  echo "The front end is not built: run 'npm run build' in frontend/ first." >&2; exit 1; }
ls "$P"/bin/carouselplus-builder-* >/dev/null 2>&1 || \
  echo "Warning: no builder binaries in $P/bin/; this .kpz can't build carousels." >&2
chmod 0755 "$P"/bin/carouselplus-builder-* 2>/dev/null || true

mkdir -p ../dist
OUT="../dist/koha-carouselplus-$VERSION.kpz"
rm -f "$OUT"
zip -rq "$OUT" Koha -x '*.DS_Store' -x '*/.gitkeep'
echo "Built $OUT"
