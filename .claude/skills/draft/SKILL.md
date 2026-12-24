---
name: draft
description: Plan one task from docs/tasks and save it for owner approval, without writing application code
argument-hint: "[task ID, e.g. T01]"
disable-model-invocation: true
model: claude-opus-5-6
effort: high
---

Plan task **$ARGUMENTS**. Write only `docs/plans/$ARGUMENTS.md`.

1. Do "Before starting" in `.claude/rules/delivery.md`. Then read `docs/workflow/progress.md` and `docs/tasks/$ARGUMENTS-*.md`. Stop if a prerequisite is not Done.
2. Read the spec sections, decisions, and framework skills the task names, then the files in `.claude/rules/`.
3. Inspect the existing code the task touches. Confirm every framework API you intend to use in the installed docs.
4. Compare realistic approaches only where the choice matters. Pick the simplest one that meets the spec.
5. Write the plan, at most 90 lines:

```markdown
# <ID> plan
Status: Draft

## Outcome
## Approach            (key choices, each with a one-line reason)
## Files               (table: path | create, change, delete | responsibility)
## Contracts           (routes, props, types, tables, errors)
## Security            (assets, entry points, protections)
## Steps               (ordered, each small and independently verifiable, with its check)
## Tests               (behavior and failure cases)
## UI states           (UI tasks only: layout, states, keyboard, small screen)
## Cleanup             (what becomes obsolete and is deleted)
## Documentation       (documents this change makes wrong, from the table in delivery.md)
## Open questions      (only choices the owner must make)
```

6. Check the plan against every "Done when" item, the file map, and the simplicity rules. Remove anything the task does not need.

Reply in Indonesian, at most 12 lines: outcome, main choices, files touched, risks, and questions with your recommended answer. End by asking the owner to reply `setuju` or request changes.

After approval, set `Status: Approved`, then tell the owner to run `/clear` and `/build $ARGUMENTS`. Do not start building.
