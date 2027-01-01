#!/usr/bin/env bash
# Fail when Cargo.lock is missing or out of date with workspace Cargo.toml files.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

if ! command -v cargo >/dev/null 2>&1; then
  echo "check-cargo-lock: cargo not found — skipping (run 'rustup show' to initialise)" >&2
  exit 0
fi

if [ -f Cargo.lock ] && cargo check --workspace --locked --quiet 2>/dev/null; then
  exit 0
fi

echo "ERROR: Cargo.lock is missing or out of date with the workspace." >&2
echo "  Run: cargo generate-lockfile (or cargo check --workspace) and commit Cargo.lock." >&2
exit 1
