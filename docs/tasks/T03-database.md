# T03: Database schema and models

**Requires**: T01
**Read**: `docs/spec/02-database.md`
**Framework skills**: `database-and-models`, `testing-laravel-rust-apps`
**UI task**: no

## Scope
- Translate the full DDL into migrations in dependency order, including `CHECK` constraints and partial indexes.
- Add models, relations, Rust enums, and factories. Token fields use `Encrypted<String>` and are not serialized.
- Add typed structs for `facts` and `score_breakdown`. Keep `briefs.payload` as JSON until T08.
- Create the single `app_settings` row in a migration.
- Add a local-only sample seeder: 2 products, 3 references, 4 ideas. It refuses to run outside the local environment.

## Done when
- Migrations run cleanly on an empty database.
- Tests prove the key constraints: mode required after `selected`, one active brief, one current final video, permission required for `seller_footage`.
- Indonesian enum labels live in one place.

## Manual check
1. Run `laravel migrate`, then the seeder command from the report.
2. Confirm both finish without errors.

## Out of scope
Screens and transition logic.
