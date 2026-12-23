---
paths:
  - "src/**"
  - "resources/js/**"
  - "database/**"
  - "tests/**"
---

# Code quality

## Keep it simple
- Implement today's requirement. No speculative options, traits, generics, event buses, repositories, or wrappers with one caller.
- Prefer the framework feature, then the standard library, then a small function. Add a dependency only when it removes real risk or substantial code, and name the reason in the plan.
- Prefer clear duplication over the wrong abstraction. Extract at the third repetition, or at the second when both must change together.
- No premature caching or optimization. Fix obvious N+1 queries and unbounded lists.

## Correctness
- Represent states with enums and make invalid states hard to build. Handle every variant explicitly.
- No `unwrap`, `expect`, or `panic!` in request, job, or service paths. No TypeScript `any`, non-null `!`, or lint suppression without a one-line reason.
- Money is integer rupiah. Time is UTC in storage and WIB on screen.
- Multi-write operations run in one transaction. External calls never happen inside it.
- Jobs are idempotent. A retry must not duplicate data, cost, or messages.
- Comments explain why, never what.

## Tests
- Test behavior and failure paths, not framework internals. Every business rule has a passing and a failing case.
- Each test must be able to fail for the reason it names. Use fixed time and fixed data.

## Leave nothing behind
Before finishing, search the change for:
- unused functions, exports, props, types, routes, columns, variables, translations, assets, and dependencies;
- unreachable branches, permanent flags, commented-out code, debug output, and TODOs without a task;
- replaced files, empty folders, temporary scripts, screenshots, and example code from the starter kit.

When behavior is replaced, delete the old path in the same task. `cargo clippy` misses unused public items, so search each new public name for a real caller.
