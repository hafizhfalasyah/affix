---
name: save
description: Finish one task, fix, or direct request with a final gate, documentation check, commit, and verified push to staging and then main
argument-hint: "[task ID, e.g. T01, or a short description of the change]"
model: claude-sonnet-5-6
effort: medium
---

Save **$ARGUMENTS**. Read `.claude/rules/delivery.md` first and follow it exactly. Steps marked "task" apply only when the argument is a task ID.

1. Task: stop unless `/check` ended with `LAYAK DISIMPAN` and nothing changed since.
2. Task: record lasting choices from the plan as Accepted in `docs/workflow/decisions.md`, only if the owner approved them and the code does not make them obvious. Then delete `docs/plans/$ARGUMENTS.md`.
3. Task: in `docs/workflow/progress.md`, set the task to `Done (YYYY-MM-DD)`, add at most 3 lines of notes the next session needs, and remove notes that no longer hold.
4. Do "1. Documentation". Always open `README.md`, even if you expect no change.
5. Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --quiet`, `npm run types:check`, `npm run check`, and `npm run build`. Stop and report if anything fails.
6. Do "2. Commit", including its verification.
7. Do "3. Push": `staging`, its verification and CI, then `main` and its verification. If the histories differ, do "Conflicts".

Do not report success while any verification is missing. If a step is blocked, say which step, why, and what is already on each branch.

Reply in Indonesian, at most 6 lines: commit hash and message, state of `staging` and `main`, CI result, and documents updated. Then add **Langkah Anda sekarang**, following "Closing every report" in `CLAUDE.md`. If `/build` or `/fix` started this skill, continue with its report instead.
