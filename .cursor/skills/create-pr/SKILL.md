---
name: create-pr
description: >-
  Create a pull request with a Conventional Commit title and a structured
  description covering Summary, Changes, and Test plan. Use when opening a
  pull request, drafting PR copy, or when the user asks to create a PR.
---

# Create PR

Create a pull request from the current branch with a Conventional Commit title and the required body. Follows `.cursor/rules/conventional-commits.mdc` and `.cursor/rules/pull-requests.mdc`. This repository is `github.com/jeylordjuls/UPLinkMCP`; use `gh`.

## Workflow

1. **Inspect branch and changes**
   - Confirm the current branch is not `main` (create a `<type>/<short-kebab-description>` branch first if needed).
   - Check `git status --short`, `git log main..HEAD --oneline`, and `git diff main...HEAD --stat` so the PR reflects every committed change.
   - Ensure the branch is pushed to the remote (`git push -u origin HEAD`) before creating the PR.

2. **Verify before opening**
   - Run `make check` and any additional relevant checks.
   - Record exact commands and outcomes for `Test plan`; never claim a check ran if it did not.

3. **Write a Conventional Commit title**
   - Follow `.cursor/rules/conventional-commits.mdc`: `<type>[optional scope]: <description>`.
   - Imperative, lowercase start, no trailing period, <= 72 characters.
   - Add `!` before the colon for breaking changes.

4. **Structure the PR description**
   Use these exact sections in this exact order:

```markdown
## Summary
- Why this change is needed and any relevant issue or spec links (`Refs: #n` / `Closes #n`).

## Changes
- What changed, based on the actual git diff.

## Test plan
- Exact commands and checks executed (for example `make check`) and their observed results.
- State any unrun check explicitly as `Not verified`.
```

5. **Open the PR with `gh`**

```bash
gh pr create --title "<type>(<scope>): <description>" --body "$(cat <<'EOF'
## Summary
...

## Changes
...

## Test plan
...
EOF
)"
```

Return the created pull request URL to the user.

## Rules

- Keep every section heading verbatim and in order: `Summary`, `Changes`, `Test plan`.
- Never leave placeholder text or empty sections.
- Base `Changes` on the actual git diff, not memory.
- Mark breaking changes with `!` in the title and a `BREAKING CHANGE:` line in the description.
- Link issues with `Refs: #n` or `Closes #n`.
