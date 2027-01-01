#!/usr/bin/env bash
# Assemble the static GitHub Pages bundle (docs/ + branding/) into dist/pages/.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="$ROOT/dist/pages"

rm -rf "$OUT"
mkdir -p "$OUT"

cp -R "$ROOT/docs/." "$OUT/"
cp -R "$ROOT/branding" "$OUT/branding"
rm -f "$OUT/branding/README.md"
touch "$OUT/.nojekyll"

echo "Built GitHub Pages site at $OUT"
