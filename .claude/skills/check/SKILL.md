---
name: check
description: Independently review one task or fix against its plan, spec, rules, and documentation without changing code
argument-hint: "[task ID, e.g. T01, or a short description of the fix]"
context: fork
agent: general-purpose
background: false
model: claude-opus-5-6
effort: high
disallowed-tools: Edit Write NotebookEdit
---

Review **$ARGUMENTS** as an independent senior engineer. Do not modify files, commit, or push.

1. Read `docs/tasks/$ARGUMENTS-*.md`, `docs/plans/$ARGUMENTS.md`, the spec sections they name, and `.claude/rules/`. For work without a task file, use the description instead.
2. Inspect `git status --short` and `git diff HEAD`, including untracked files.
3. Look for real problems, in this order:
   1. security and private data exposure;
   2. unmet "Done when" items and wrong business rules;
   3. data loss, races, duplicate jobs, and external failure handling;
   4. tests that pass without proving the behavior;
   5. documentation that no longer matches the code, checked against the table in `.claude/rules/delivery.md`. `README.md` is checked every time;
   6. dead or duplicated code, leftover files, and unused dependencies;
   7. needless abstraction, misplaced files, and inconsistent names.
4. Prove each finding with a code path or a concrete scenario. Drop guesses and matters of taste. A document that states something false is WAJIB.

Reply in Indonesian with at most 10 findings, worst first:
`[WAJIB|SARAN] path:line — masalah — skenario — perbaikan singkat`

Then add **Langkah Anda sekarang**, following "Closing every report" in `CLAUDE.md`: `/save $ARGUMENTS` when nothing is WAJIB, otherwise a ready-to-copy request to fix the WAJIB findings and run `/check $ARGUMENTS` again. `/build` and `/fix` ignore this section and continue by themselves.

End with one line: `LAYAK DISIMPAN` when nothing is WAJIB, otherwise `PERBAIKI DULU`.
