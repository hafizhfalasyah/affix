---
name: build
description: Implement one approved plan step by step until every check passes
argument-hint: "[task ID, e.g. T01]"
disable-model-invocation: true
---

Build task **$ARGUMENTS** from its approved plan.

1. Read `docs/plans/$ARGUMENTS.md`. Stop unless it says `Status: Approved`. Then read `docs/tasks/$ARGUMENTS-*.md`, and only the spec sections and framework skills the current step needs.
2. Work through the steps in order. For business rules and security behavior, write the failing test first. Run the step's check before moving on.
3. If reality contradicts the plan, make small corrections and record them in one line under `## Deviations`. For a change in behavior, schema, dependency, or security, stop and ask.
4. Follow `.claude/rules/`. For screens, follow `DESIGN.md` and existing components.
5. Sweep your own diff using "Leave nothing behind" in `.claude/rules/code-quality.md`.
6. Run the full gate once: `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test --quiet`, `npm run types:check`, `npm run check`, `npm run build`. Fix causes, not symptoms.
7. Prove each "Done when" item. Anything unproven is reported as not done.

If the same error survives three attempts, stop. Report the likely cause and two options.

Do not commit or update progress. Reply in Indonesian, at most 15 lines:
- **Hasil**: selesai atau belum, beserta butir yang belum.
- **Berubah**: berkas utama.
- **Pemeriksaan**: hasil gate.
- **Uji manual**: langkah klik dengan hasil yang diharapkan.
- **Berikutnya**: `/style $ARGUMENTS` for UI tasks, otherwise `/check $ARGUMENTS`.
