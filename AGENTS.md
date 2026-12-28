# Laravel for Rust Application

This is a full-stack Laravel for Rust application with an Inertia + React + TypeScript + Tailwind frontend.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`).
- `src/domain/` — Business rules, without HTTP or external calls. `content_status/` is the only writer of `contents.status`, `ideas.rs` the only creator of `contents`, `brief/` the only creator of `briefs`, and `ai_requests.rs` the only writer of `ai_requests`. `slots.rs` suggests the next free publishing time.
- `src/ai/mod.rs` — The application's HTTP client, which gives Gemini calls 2 minutes instead of the default 30 seconds.
- `src/ai/agents/` — AI agents: instructions and typed output, one file per agent. `mod.rs` holds the prompt data they share.
- `src/jobs/` — Queued jobs. `run_ai_request.rs` is the only caller of the text AI, and `send_brief.rs` sends a brief to Telegram.
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests`).
- `src/models/` — Database models, their enums, and factories. `labels.rs` holds every Indonesian enum label.
- `src/services/` — External systems and files. `media_storage.rs` stores uploads on the private disk together with their database rows, and deletes them. `telegram/` is the only caller of Telegram; its `delivery.rs` keeps the progress of a delivery in the cache.
- `src/config/` — Application configuration structs. `services.rs` holds the keys of external services.
- `src/console/` — Console commands.
- `database/migrations/` — Database migrations.
- `database/seeders/` — Sample data for local use.
- `lang/` — Indonesian translations of framework messages.
- `resources/js/pages/` — Inertia React page components.
- `.githooks/` — Git hooks, enabled with `git config core.hooksPath .githooks`.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Finishing Work

Every change ends with updated documentation, one commit, and a verified push to `staging` and then `main`. Read `.claude/rules/delivery.md` before you start and follow it when you finish. The hooks in `.githooks/` enforce the commit format, the ban on co-authors, and the push order.

End the reply to the owner with the section **Langkah Anda sekarang**, as described in "Closing every report" in `CLAUDE.md`.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `ai-sdk` — AI agents, tools, structured output, streaming chat, conversations, embeddings, media generation, classification, and AI fakes.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.
