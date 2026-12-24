# T04: Content status engine

**Requires**: T03
**Read**: `docs/spec/03-content-status.md` except Automatic diagnosis
**Framework skills**: `writing-laravel-rust-apps`, `database-and-models`, `testing-laravel-rust-apps`
**UI task**: no

## Scope
- Implement `transition` exactly as the transition table, in one transaction with a row lock and a log entry.
- Add one typed error per failed requirement with an Indonesian message.
- Add `available_actions(content)`, returning allowed actions and the reason others are locked.
- `content_checks` has no model, because its key spans two columns. Use `db::table`.
- Define required checks as constants. `ai_label` depends on `uses_ai_media`.
- Until T08 supplies full validation, `briefed` requires an active brief for the same mode.

## Done when
- Every table row has a passing test and every requirement has a failing one.
- All pairs outside the table are refused, tested exhaustively.
- A failed transition leaves no change and no log.
- Concurrent transitions cannot both succeed.
- Nothing else writes the `status` column.

## Manual check
1. No screen yet. Read the test results in the report.

## Out of scope
Content screens and diagnosis.
