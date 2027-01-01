#!/usr/bin/env bash
# Enforces hexagonal architecture fitness functions:
#   1. uplink-core declares no runtime/IO/HTTP/MCP SDK dependency
#   2. no module under core/src/domain/ imports a forbidden module
#   3. only mcp-kit/Cargo.toml may declare rmcp directly
#   4. no adapter crate under adapters/ may depend on a sibling adapter
set -euo pipefail

cd "$(dirname "$0")/.."

FORBIDDEN_CRATES=(tokio axum hyper reqwest tower async-trait rmcp)
FORBIDDEN_IMPORTS=(tokio axum hyper reqwest tower async_trait rmcp std::fs std::net std::process)
status=0

manifest="core/Cargo.toml"
echo "Checking $manifest for forbidden dependencies..."
for crate in "${FORBIDDEN_CRATES[@]}"; do
  if grep -qE "^[[:space:]]*${crate}[[:space:]]*=" "$manifest"; then
    echo "FAIL: $manifest declares forbidden dependency '$crate'"
    status=1
  fi
done

echo "Checking core/src/domain/ for forbidden imports..."
while IFS= read -r file; do
  for pattern in "${FORBIDDEN_IMPORTS[@]}"; do
    if grep -qE "(use|extern crate)[[:space:]].*${pattern}" "$file" 2>/dev/null; then
      echo "FAIL: $file imports forbidden module '$pattern'"
      status=1
    fi
  done
done < <(find core/src/domain -name "*.rs" 2>/dev/null)

echo "Checking rmcp is isolated to mcp-kit/..."
while IFS= read -r m; do
  [ "$m" = "mcp-kit/Cargo.toml" ] && continue
  if grep -qE "^[[:space:]]*rmcp[[:space:]]*=" "$m"; then
    echo "FAIL: $m declares rmcp directly (must depend on uplink-mcp-kit)"
    status=1
  fi
done < <(find . -mindepth 2 -name "Cargo.toml" -not -path "./target/*" | sed 's|^\./||')

echo "Checking adapters do not depend on sibling adapters..."
while IFS= read -r m; do
  if grep -qE "^[[:space:]]*uplink-adapter-" "$m"; then
    echo "FAIL: $m depends on a sibling adapter crate"
    status=1
  fi
done < <(find adapters -mindepth 2 -name "Cargo.toml" 2>/dev/null)

if [ $status -eq 0 ]; then
  echo "OK: domain purity & boundary checks passed"
fi

exit $status
