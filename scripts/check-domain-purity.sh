#!/usr/bin/env bash
# Enforces the domain-purity rule from specs/hexagonal-architecture.md:
#
#   "When a dependency on an I/O, async runtime, HTTP, or MCP SDK crate appears
#    in core/Cargo.toml or core/src/domain/, make check fails."
#
# Two checks:
#   1. uplink-core declares no runtime/IO/HTTP/MCP SDK dependency
#   2. no module under core/src/domain/ imports a forbidden module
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

if [ $status -eq 0 ]; then
  echo "OK: domain purity check passed"
fi

exit $status
