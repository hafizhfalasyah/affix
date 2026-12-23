---
name: fix
description: Fix one bug at its root cause and add a regression test
argument-hint: "[symptom or error message]"
disable-model-invocation: true
---

Symptom: $ARGUMENTS

1. Search for the related code path. Reproduce the bug with a failing test, or with Playwright MCP for a visual bug. If you cannot reproduce it, name the missing information and stop.
2. State the root cause in one sentence with evidence.
3. Fix the cause with the smallest complete change. Delete anything the fix makes obsolete. Do not refactor unrelated code.
4. Run the new test, `cargo clippy --all-targets -- -D warnings`, and `cargo test --quiet`. Add `npm run types:check` and `npm run check` for frontend changes.

If the fix needs a change to behavior in the spec, schema, or security, stop and ask.

Do not commit. Reply in Indonesian, at most 8 lines: root cause, fix, test, and how to check it by hand.
