---
name: fix
description: Fix one bug at its root cause, add a regression test, then commit and push
argument-hint: "[symptom or error message]"
disable-model-invocation: true
---

Symptom: $ARGUMENTS

1. Do "Before starting" in `.claude/rules/delivery.md`. Search for the related code path. Reproduce the bug with a failing test, or with Playwright MCP for a visual bug. If you cannot reproduce it, name the missing information and stop.
2. State the root cause in one sentence with evidence.
3. Fix the cause with the smallest complete change. Delete anything the fix makes obsolete. Do not refactor unrelated code.
4. Update every affected document: follow "1. Documentation" in `.claude/rules/delivery.md`.
5. Run the new test and `cargo clippy --all-targets -- -D warnings`. Add `npm run types:check` and `npm run check` for frontend changes.
6. For a large or security-related fix, run `/check` with a short description and fix every WAJIB finding.
7. Run `/save` with a short description, unless the bug belongs to a task that is still being built. In that case the task's own `/save` includes it.

If the fix needs a change to behavior in the spec, schema, or security, stop and ask.

Reply in Indonesian, at most 10 lines: root cause, fix, test, documents updated, commit hash with the state of `staging` and `main`, and how to check it by hand. Then add **Langkah Anda sekarang**, following "Closing every report" in `CLAUDE.md`: test the fix, type `/fix <gejala>` if it still fails, otherwise the command that resumes the current or next task.
