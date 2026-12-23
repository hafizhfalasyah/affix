# T15: Backup and one-click start

**Requires**: T14
**Read**: `docs/spec/01-features.md` non-functional requirements
**Framework skills**: `writing-laravel-rust-apps`, `testing-laravel-rust-apps`
**UI task**: no

## Scope
- Add `scripts/backup.ps1`: `pg_dump` in custom format plus private media into `backup/<timestamp>`, keeping the latest 7.
- Add `scripts/restore.ps1`, which restores into a new database and never overwrites the current one.
- Add `scripts/start.ps1`: check PostgreSQL, run the release build and queue worker, and open the browser. Closing it stops both.
- Show the last backup time in Settings, with a warning after 7 days.
- Complete the README: run, back up, restore, update.

## Done when
- A real backup is restored and row counts match for every table.
- The database password never appears in scripts, arguments, or output.
- Paths containing spaces work.
- The README warns that backups contain private data and that `APP_KEY` must be stored separately.

## Manual check
1. Right-click `scripts/backup.ps1`, choose Run with PowerShell, and check the `backup` folder.
2. Run `scripts/start.ps1` and confirm the browser opens.
3. Copy the latest backup to private storage.

## Out of scope
Automatic cloud upload.
