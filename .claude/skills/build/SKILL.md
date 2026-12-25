---
name: build
description: Implement one approved plan, then carry the task through review, commit, and push
argument-hint: "[task ID, e.g. T01]"
disable-model-invocation: true
---

Build task **$ARGUMENTS** from its approved plan.

1. Do "Before starting" in `.claude/rules/delivery.md`. Read `docs/plans/$ARGUMENTS.md`. Stop unless it says `Status: Approved`. Then read `docs/tasks/$ARGUMENTS-*.md`, and only the spec sections and framework skills the current step needs.
2. Work through the steps in order. For business rules and security behavior, write the failing test first. Run the step's check before moving on.
3. If reality contradicts the plan, make small corrections and record them in one line under `## Deviations`. For a change in behavior, schema, dependency, or security, stop and ask.
4. Follow `.claude/rules/`. For screens, follow `DESIGN.md` and existing components.
5. Sweep your own diff using "Leave nothing behind" in `.claude/rules/code-quality.md`.
6. Update every affected document: follow "1. Documentation" in `.claude/rules/delivery.md`.
7. Run the full gate once: `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test --quiet`, `npm run types:check`, `npm run check`, `npm run build`. Fix causes, not symptoms.
8. Prove each "Done when" item. Anything unproven is reported as not done.
9. If every item is proven, continue without waiting for the owner:
   1. UI tasks only: run `/style $ARGUMENTS`.
   2. Run `/check $ARGUMENTS`. Fix every WAJIB finding, run the related checks, and run `/check` again until it ends with `LAYAK DISIMPAN`.
   3. Run `/save $ARGUMENTS`. The task is finished only when `/save` has verified both pushes.

If the same error, or the same WAJIB finding, survives three attempts, stop. Report the likely cause and two options, and say which one you recommend.

Reply in Indonesian, at most 15 lines:
- **Hasil**: selesai atau belum, beserta butir yang belum.
- **Berubah**: berkas utama.
- **Pemeriksaan**: hasil gate dan `/check`.
- **Dokumentasi**: dokumen yang diperbarui.
- **Commit dan push**: hash, lalu status `staging` dan `main`.
- **Uji manual**: langkah klik dengan hasil yang diharapkan.
- **Langkah Anda sekarang**: follow "Closing every report" in `CLAUDE.md`. After a finished task: do the manual test, type `/fix <gejala>` if something is wrong, otherwise `/exit`, open the next task's session, and type `/draft <next task>`.
