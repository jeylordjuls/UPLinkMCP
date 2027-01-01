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

python3 - "$OUT" <<'PY'
import pathlib, sys
out = pathlib.Path(sys.argv[1])
for name in ("index.html", "app.js"):
    p = out / name
    p.write_text(p.read_text(encoding="utf-8").replace("../branding/", "./branding/"), encoding="utf-8")
PY

touch "$OUT/.nojekyll"

echo "Built GitHub Pages site at $OUT"
