---
name: save
description: Save one tested task with a final gate, progress update, plan cleanup, and a commit
argument-hint: "[task ID, e.g. T01]"
disable-model-invocation: true
model: claude-sonnet-5-6
effort: low
---

Save task **$ARGUMENTS**. The owner has tested it.

1. Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --quiet`, `npm run types:check`, `npm run check`, and `npm run build`. Stop and report if anything fails.
2. Inspect `git status --short`. Stop if secrets, files from `storage/app` or `backup`, screenshots, or unrelated changes are present.
3. Record lasting choices from the plan as Accepted in `docs/workflow/decisions.md`, only if the owner approved them and the code does not make them obvious. Then delete `docs/plans/$ARGUMENTS.md`.
4. In `docs/workflow/progress.md`, set the task to `Done (YYYY-MM-DD)` and add at most 3 lines of notes the next session needs.
5. Commit in English using Conventional Commits: `<type>(<scope>): <result> [$ARGUMENTS]`. Do not push.

Reply in Indonesian, 3 lines: commit hash, next task, and its launch command from `docs/panduan.md`.
