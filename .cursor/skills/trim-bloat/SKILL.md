---
name: trim-bloat
description: >-
  Audit existing git changes for code duplication, unnecessary comments,
  architecture degradation, and duplicate test coverage, then tighten the diff
  without changing intended behavior. Use when the user invokes trim-bloat or
  asks to trim bloat, deduplicate, or clean up current changes before committing
  or opening a PR.
disable-model-invocation: true
---

# Trim Bloat

Ruthlessly audit existing changes and cut bloat without weakening correctness, security invariants, or boundary test guarantees.

## Workflow

1. **Scope the existing changes**
   - Inspect uncommitted changes (`git status --short` and `git diff`). If the working tree is clean, inspect the current branch diff against `main` (`git diff main...HEAD` and `git log main..HEAD --oneline`).
   - Read the full context around modified files—not just diff hunks—so duplication against existing helpers in the repo is caught.

2. **Audit the four categories**

   **a. Code duplication**
   - Flag copy-pasted logic, repeated parsing/validation/formatting routines, and business rules duplicated across `core/`, `mcp-kit/`, `adapters/`, or `servers/`.
   - Consolidate into the single owning module (`core/` for domain rules, `mcp-kit/` for shared MCP plumbing, or a helper inside one adapter).
   - Do not introduce speculative abstractions for two coincidental lines; extract only when the duplicated code shares one source of truth.

   **b. Unnecessary code comments**
   - Remove comments that merely restate what the code does (`// loop over items`, `// return error`), redundant step-by-step narration, commented-out code, and filler banners.
   - Keep comments that explain *why*: security invariants, protocol quirks, rate-limit/retry constraints, or non-obvious workarounds.

   **c. Architecture degradation**
   - Check every touched module against [`specs/hexagonal-architecture.md`](../../../specs/hexagonal-architecture.md) and [`.cursor/rules/hexagonal-architecture.mdc`](../../rules/hexagonal-architecture.mdc):
     - Dependencies point strictly inward (servers/adapters → use-cases → `uplink-core` ports → domain).
     - `uplink-core` remains pure (no OS, filesystem, process, network, storage, or MCP SDK imports).
     - `rmcp` stays encapsulated inside `mcp-kit/`.
     - Adapters do not import or call sibling adapters directly; concrete wiring lives only in each server's composition root.
     - Spec leaves in `specs/` match any boundary or behavior changes in the diff.

   **d. Duplicate test coverage**
   - Flag tests that exercise the exact same code path and assertions with no new boundary condition, and copy-pasted fake adapters/fixtures that already exist in the file.
   - Collapse trivial duplicates into focused table-driven assertions or shared test helpers.
   - Never delete distinct failure-path, auth/permission, `read_only`, security-invariant, or tool-schema contract tests.

3. **Report and tighten**
   - Summarize concrete findings grouped by category with `file:line` references, or explicitly state `None found` for clean categories.
   - Apply the cleanups directly (unless the user asked for a read-only review) while keeping diffs minimal and behavior-preserving.
   - Run `make check` after edits and report exact commands and outcomes.

## Rules

- Preserve public behavior, security checks, and explicit error handling; never silence warnings or weaken assertions to make code shorter.
- Keep diffs tightly scoped to the existing changes—do not refactor unrelated untouched files.
- Prefer deleting redundant code and comments over adding wrapper layers.
