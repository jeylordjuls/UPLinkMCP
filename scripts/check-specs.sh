#!/usr/bin/env bash
# Spec hygiene: flat layout, title/status front matter, and valid index links.
set -euo pipefail
shopt -s nullglob

cd "$(dirname "$0")/../specs"
fail=0
report() { echo "specs: $*" >&2; fail=1; }

if [ -n "$(find . -mindepth 1 -type d)" ]; then
  report "subfolders are not allowed: $(find . -mindepth 1 -type d | tr '\n' ' ')"
fi

for leaf in *.md; do
  [ "$leaf" = "AGENTS.md" ] && continue
  read -r opened closed has_title has_status < <(awk '
    NR == 1 { if ($0 == "---") opened = 1; next }
    opened && !closed {
      if ($0 == "---") { closed = 1; exit }
      if ($0 ~ /^title: /) title = 1
      if ($0 ~ /^status: /) status = 1
    }
    END { printf "%d %d %d %d\n", opened+0, closed+0, title+0, status+0 }
  ' "$leaf")
  if [ "$opened" -eq 0 ]; then
    report "$leaf: missing front matter"
  elif [ "$closed" -eq 0 ]; then
    report "$leaf: unclosed front matter"
  else
    [ "$has_title" -eq 1 ] || report "$leaf: front matter has no title"
    [ "$has_status" -eq 1 ] || report "$leaf: front matter has no status"
  fi
  grep -q "](${leaf})" AGENTS.md || report "$leaf: not linked from specs/AGENTS.md"
done

while IFS= read -r target; do
  [ -f "$target" ] || report "AGENTS.md links to a missing file: $target"
done < <(grep -o ']([^)]*)' AGENTS.md | sed 's/^](//; s/)$//' | grep -v '^[a-z]*://' | sed 's/#.*//' | sort -u)

exit "$fail"
