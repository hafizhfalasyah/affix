# AFFIX

Private, single-owner app that plans, briefs, and tracks faceless men's fashion videos for TikTok Affiliate. It runs locally and listens on `127.0.0.1` only.

Built with Laravel for Rust, Inertia React, TypeScript, Tailwind, and PostgreSQL.

## Status

In development, one task at a time. See [`docs/workflow/progress.md`](docs/workflow/progress.md).

- Works now: one owner account, email sign-in, the application shell, Home, and products: facts, commission per order, material source, purchase cost, up to 8 private photos each, archive, and delete.
- In place without screens yet: the database schema and models for references, contents, briefs, metrics, costs, and evaluations; and the content status engine, which decides every status change and logs it.

## Setup

Requires Rust, Node.js, PostgreSQL, and the `laravel` CLI. Pushing also needs the GitHub CLI (`gh`), signed in, to read CI results.

1. Copy `.env.example` to `.env`, then set `DATABASE_URL`. Percent-encode special characters in the password.
2. Create an empty `affix` database.
3. Run:

```powershell
git config core.hooksPath .githooks
npm install
laravel key:generate
laravel migrate
laravel owner:create
laravel dev
```

Open `http://localhost:8000` and sign in.

After pulling changes, run `laravel migrate` to add new tables.

To try the app with sample data, run `laravel db:seed`. It adds 2 products, 3 references, and 4 ideas. It refuses to run outside `APP_ENV=local` or when a product already exists.

## Structure

| Path | Content |
|---|---|
| `src/` | Rust application: routes, handlers, middleware, business rules, services, models, configuration, console commands |
| `database/migrations/`, `database/seeders/` | Schema and sample data |
| `resources/` | React pages, components, styles, fonts, and images |
| `lang/` | Indonesian validation and sign-in messages |
| `storage/app/private/` | Uploaded photos, private to the app and never committed |
| `tests/` | Feature, schema, model, and status rule tests |
| `docs/` | Owner guide, specification, tasks, decisions |
| `.claude/`, `.agents/`, `.githooks/` | Agent workflow, framework skills, and Git hooks |

## Checks

```powershell
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
npm run types:check
npm run check
npm run build
```

Tests run against the server in `DATABASE_URL`, in a separate database copy.

## Commits and branches

- Commit messages use `(type) specific summary`, in English and without a co-author.
- Push to `staging` first. When CI passes there, push the same commit to `main`.
- The hooks in `.githooks/` refuse anything else. The full procedure is in [`.claude/rules/delivery.md`](.claude/rules/delivery.md).

## Documentation

- Owner guide: [`docs/panduan.md`](docs/panduan.md)
- Specification: [`docs/spec/`](docs/spec/)
- Decisions and progress: [`docs/workflow/`](docs/workflow/)
