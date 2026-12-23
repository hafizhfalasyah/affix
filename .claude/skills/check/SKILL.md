---
name: check
description: Independently review one task against its plan, spec, and rules without changing code
argument-hint: "[task ID, e.g. T01]"
disable-model-invocation: true
context: fork
agent: general-purpose
background: false
model: claude-opus-5-6
effort: high
disallowed-tools: Edit Write NotebookEdit
---

Review task **$ARGUMENTS** as an independent senior engineer. Do not modify files.

1. Read `docs/tasks/$ARGUMENTS-*.md`, `docs/plans/$ARGUMENTS.md`, the spec sections they name, and `.claude/rules/`.
2. Inspect `git status --short` and `git diff HEAD`, including untracked files.
3. Look for real problems, in this order:
   1. security and private data exposure;
   2. unmet "Done when" items and wrong business rules;
   3. data loss, races, duplicate jobs, and external failure handling;
   4. tests that pass without proving the behavior;
   5. dead or duplicated code, leftover files, and unused dependencies;
   6. needless abstraction, misplaced files, and inconsistent names.
4. Prove each finding with a code path or a concrete scenario. Drop guesses and matters of taste.

Reply in Indonesian with at most 10 findings, worst first:
`[WAJIB|SARAN] path:line — masalah — skenario — perbaikan singkat`

End with one line: `LAYAK DISIMPAN` when nothing is WAJIB, otherwise `PERBAIKI DULU`.
