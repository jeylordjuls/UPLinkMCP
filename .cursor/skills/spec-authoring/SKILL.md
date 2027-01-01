---
name: spec-authoring
description: >-
  Write or update a UPLinkMCP spec leaf and register it in specs/AGENTS.md.
  Use when adding a behavior, an MCP server, a design decision, or when the
  user asks for a spec.
---

# Spec authoring

Specs are the contract. Code follows the leaf, or the leaf changes first when the intent changed.

## Steps

1. Read `specs/AGENTS.md`. If a leaf's Condition already matches the change, edit that leaf.
2. Otherwise add `specs/<name>.md`. Names are lowercase and hyphenated. Do not add subfolders.
3. Use this shape:

```markdown
---
title: Title Case Name
status: draft
owner: jeylordjuls
source_anchors:
  - core/src/domain/<module>.rs
  - servers/<name>/
---

## Summary

One short paragraph: what AI assistants or users can do, and why.

## Requirements

**When** ...
**Then** ...

## Related specs

- `other.md`
```

`status` is free text that starts with one of `draft`, `proposed`, `in-progress`, `implemented`, or `built`. Say what is partial: `implemented (increment 1)`. `source_anchors` lists the files a reader should open next; leave it `[]` until code exists.

Add Rationale, Decisions, Security considerations, or Not yet only when they constrain a later choice.

4. Register the leaf in `specs/AGENTS.md`, under the section it belongs to:

```markdown
- **Title** — [`name.md`](name.md)
  - Condition: when this leaf applies
  - Signals: type names, tool names, file paths, and words that mark the change
```

5. Link related specs from the new leaf and from the leaves it affects.
6. Run `make specs`.

## Rules

- One behavior or server contract lives in one leaf. Extend the leaf instead of adding a second file for the same condition.
- Vocabulary comes from `specs/glossary.md` and the Vocabulary in `AGENTS.md`. Add a term there before using a new public name in a leaf.
- A requirement names an observable outcome: what a tool accepts, returns, rejects, or stores.
- An unresolved choice goes in `specs/open-decisions.md` as the next `D<n>`, with the assumption to use until it is resolved. Refer to it by number from the leaf.
