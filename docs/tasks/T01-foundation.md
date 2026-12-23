# T01: Foundation and owner sign-in

**Requires**: none
**Read**: `docs/spec/01-features.md` non-functional requirements; `docs/workflow/decisions.md`
**Framework skills**: `upgrading-laravel-rust`, `writing-laravel-rust-apps`, `auth-and-authorization`, `testing-laravel-rust-apps`
**UI task**: no

## Scope
- Pin `laravel-rust` to `=0.5.0` with only the `database-postgres` and `ai` features. Apply the relevant upgrade steps.
- Rename the package to `affix`. Set the app name to `AFFIX`, locale `id`, `APP_URL=http://localhost:8000`, and a safe `.env.example`. Bind to loopback.
- Add `laravel owner:create`, which asks for name, email, and password without echoing it, and refuses a second owner.
- Add email sign-in and sign-out with throttling. No registration. The page is plain but accessible until T02.
- Remove starter examples: the welcome page, the version API, the inspire command and its schedule, and the example event and listener.
- Ignore `backup/`, `.playwright-mcp/`, and `.taste-skill/` in git. Replace the README with a short project one.

## Done when
- Guests are redirected from every private route, proven by a test.
- A second owner cannot be created, proven by a test.
- Sign-in throttling, session regeneration, and identical failure messages are tested.
- No starter example code or unused feature flag remains.

## Manual check
1. Run `laravel migrate`, then `laravel owner:create`.
2. Run `laravel dev` and open `http://localhost:8000`.
3. Sign in, sign out, then try a wrong password.

## Out of scope
Visual design, domain tables, TikTok sign-in.
