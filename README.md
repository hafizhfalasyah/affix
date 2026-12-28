# AFFIX

Private, single-owner app that plans, briefs, and tracks faceless men's fashion videos for TikTok Affiliate. It runs locally and listens on `127.0.0.1` only.

Built with Laravel for Rust, Inertia React, TypeScript, Tailwind, and PostgreSQL.

## Status

In development, one task at a time. See [`docs/workflow/progress.md`](docs/workflow/progress.md).

- Works now: one owner account, email sign-in, the application shell, Home, and products: facts, commission per order, material source, purchase cost, up to 8 private photos each, archive, and delete. Research keeps notes on popular videos. Ideas asks Gemini for 5 ideas per product, scores them in code, and flags the ones that resemble earlier contents; the owner then picks an idea in manual mode or rejects it with a reason. A picked content gets a filming brief of 7 sections from Gemini, checked against fixed rules in code. The owner can switch its hook, edit it, ask for a new one, open older versions, copy its text, print it, and send it to Telegram, one message per section. From there the content page leads to publication: start production, upload the final video and play it, tick the 7 review checks, plan a time, follow the steps for TikTok Studio, and paste the video link. Contents lists every picked content by status, and Calendar shows the planned and published videos of one week. AFFIX itself never uploads to TikTok. Settings shows today's AI requests, tests the Gemini connection, and connects a Telegram bot to the owner's chat.
- In place without screens yet: the database schema and models for metrics, costs, and evaluations, and the evaluation step of the content status engine, which decides every status change and logs it.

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

Text AI is optional. To use it, set these in `.env` and restart `laravel dev`:

| Variable | Value |
|---|---|
| `AI_PROVIDER` | `gemini` |
| `GEMINI_API_KEY` | A key from [Google AI Studio](https://aistudio.google.com) |

AFFIX tries Gemini's balanced model first, then the cheapest one when the quota is used up, the service is busy, or no answer comes within 2 minutes. Without a key the app still works. A request that Gemini cannot answer can be finished by hand on the Ideas screen or the content page: copy the prompt into another AI chat and paste its answer back. A brief from Gemini that still breaks a rule after a second attempt is kept as a draft to repair in the edit form; a pasted one is refused with the list of its problems. `laravel dev` also runs the queue worker that sends the requests.

Telegram is optional too. Set `TELEGRAM_BOT_TOKEN` in `.env` to the token from [@BotFather](https://t.me/BotFather), restart `laravel dev`, then find and choose your chat in Settings. The bot only sends messages. A delivery that stops halfway shows why, and continues at the message where it stopped. When the brief gets a new version meanwhile, the rest of the old one is not sent. AFFIX retries by itself only when Telegram asks for a pause, because after any other failure the message may have arrived already. The progress of a delivery is kept in the cache for 7 days.

A final video is one MP4 or MOV file of at most 500 MB, sent within 10 minutes. An upload that stops halfway is not kept. Replacing a video keeps the earlier file on disk.

After pulling changes, run `laravel migrate` to update the database.

To try the app with sample data, run `laravel db:seed`. It adds 2 products, 3 references, and 4 ideas. It refuses to run outside `APP_ENV=local` or when a product already exists.

## Structure

| Path | Content |
|---|---|
| `src/` | Rust application: routes, handlers, middleware, business rules, AI agents, queued jobs, services, models, configuration, console commands |
| `database/migrations/`, `database/seeders/` | Schema and sample data |
| `resources/` | React pages, components, styles, fonts, and images |
| `lang/` | Indonesian validation and sign-in messages |
| `storage/app/private/` | Uploaded photos and videos, private to the app and never committed |
| `tests/` | Feature, schema, model, status rule, idea score, brief rule, publishing slot, AI request, and Telegram tests |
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
