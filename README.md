# AFFIX

Private, single-owner app that plans, briefs, and tracks faceless men's fashion videos for TikTok Affiliate. It runs locally and listens on `127.0.0.1` only.

Built with Laravel for Rust, Inertia React, TypeScript, Tailwind, and PostgreSQL.

## Setup

Requires Rust, Node.js, PostgreSQL, and the `laravel` CLI.

1. Copy `.env.example` to `.env`, then set `DATABASE_URL`. Percent-encode special characters in the password.
2. Create an empty `affix` database.
3. Run:

```powershell
npm install
laravel key:generate
laravel migrate
laravel owner:create
laravel dev
```

Open `http://localhost:8000` and sign in.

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

## Documentation

- Owner guide: [`docs/panduan.md`](docs/panduan.md)
- Specification: [`docs/spec/`](docs/spec/)
- Decisions and progress: [`docs/workflow/`](docs/workflow/)
