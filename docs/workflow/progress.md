# Progress

Status: Todo or Done (YYYY-MM-DD).

| ID | Task | Status |
|---|---|---|
| T01 | Foundation and owner sign-in | Done (2026-12-23) |
| T02 | Design system and app shell | Done (2026-12-24) |
| T03 | Database schema and models | Done (2026-12-24) |
| T04 | Content status engine | Done (2026-12-24) |
| T05 | Products and material | Done (2026-12-26) |
| T06 | Text AI service | Done (2026-12-26) |
| T07 | References and ideas | Done (2026-12-27) |
| T08 | Manual brief | Done (2026-12-27) |
| T09 | Production, review, and schedule | Done (2026-12-27) |
| T10 | Send briefs to Telegram | Done (2026-12-28) |
| T11 | TikTok sign-in | Todo |
| T12 | Metrics, commission, and costs | Todo |
| T13 | Evaluation and Home | Todo |
| T14 | Security and quality hardening | Todo |
| T15 | Backup and one-click start | Todo |

## Session notes

- New routes go inside the `Authenticate` group in `src/routes/web.rs`. `tests/access.rs` fails on any other public route.
- The only disk is private `local`, with no web address. Serve files through an authenticated route.
- Tests need a valid `.env` and a PostgreSQL user that can create databases.
- Follow `DESIGN.md` for screens. A task that ships a screen adds its `href` in `screens` in `components/menu-toggle.tsx`.
- Restart the running app after `npm run build`; it caches the asset manifest and otherwise shows a blank page.
- `laravel db:seed` works only with `APP_ENV=local`, and tests cannot run as `local`. Test `seeders::samples()` instead.
- Tests cover the schema on an empty database. The owner still runs `laravel migrate` on the local one after each task that changes the database.
- Change a status only with `domain::content_status::transition`. In a handler, `beside_field` in `http/handlers/mod.rs` shows its refusal beside a field, except an action the status does not allow: that goes to the key `status`, so the page must show `errors.status`. Limit input length in the handler.
- In tests, no connection ever commits, not even `outside_transaction()`. To test locks between connections, use `committing_app` in `src/testing.rs` and delete the rows afterwards.
- `Product::find_locked` locks a product. Use it before a change that depends on its contents, photos, or costs. Lock the product before any row of `ai_requests` or `contents`; the other order can deadlock.
- `domain::ideas` is the only creator of contents. It runs inside the transaction that accepts an AI answer, so ideas exist exactly once.
- Running many test files at the same time can exhaust PostgreSQL's connections. Run at most three.
- `services::media_storage::store` copies uploads and saves their rows in one task that outlives the request, and undoes both when the request has stopped. Save every upload through it.
- Text AI goes through `domain::ai_requests`; nothing else calls a provider. Handlers show its refusals with `beside_field` too.
- Fake Gemini in tests with `client::fake().with("*/interactions", ..)`, as in `tests/ai_requests.rs`. `src/testing.rs` replaces the owner's key and address, so a test can never reach Google.
- An agent's `.timeout(..)` cannot exceed the HTTP client's 30 seconds. `ai::http_client` raises that for Gemini only. `a_slow_answer_is_waited_for` proves it and takes 31 seconds.
- `inertia::flash("notice", ..)` shows a message in the app shell. `invalid!` text is not translated, so write it in Indonesian.
- `domain::brief` is the only creator of briefs. `store`, `edit`, and `choose_hook` add a version and confirm a picked content's brief.
- `services::telegram` is the only caller of Telegram. A secret in a URL needs `.redact_url()` on the request; `tests/telegram_logs.rs` proves it for the bot token. That test installs the process's log subscriber, so it stays alone in its file.
- In tests, `follow_redirects()` keeps the session that errors and flash need, and a client fake that panics leaves no trace in `sent()`, so count such calls yourself.
- `useWaiting` in `lib/waiting.ts` polls the page while background work runs.
- Deeply nested futures overflow the 2 MB stack in debug builds. Wrap the inner call in `Box::pin`, as in `use_answer`.
- Form dates arrive as WIB text. `wib_time` in `http/handlers/mod.rs` turns them into UTC, and `toWibInput` in `lib/date.ts` fills the field.
- To see a screen in a browser without the owner's data, run the built app against a separate database on another port.
