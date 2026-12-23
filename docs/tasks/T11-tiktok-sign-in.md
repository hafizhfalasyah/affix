# T11: TikTok sign-in

**Requires**: T05
**Read**: `docs/spec/05-integrations.md` TikTok, except Sync; `docs/spec/02-database.md` table `tiktok_accounts`; decision D05
**Framework skills**: `auth-and-authorization`, `writing-laravel-rust-apps`, `inertia-frontend`, `testing-laravel-rust-apps`
**UI task**: yes. Design depth: standard

## Scope
- Implement authorize, callback, token refresh, and disconnect with `laravel::http::client`.
- Add connect and disconnect in Settings, and TikTok sign-in on the sign-in page.
- Handle denied consent, wrong or expired `state`, missing `video.list`, and a different account.

## Done when
- A known verifier produces the expected hex challenge.
- `state` works only once.
- A different `open_id` is refused and changes nothing.
- Two simultaneous refreshes send one request.
- The new refresh token is always stored.
- Tokens are encrypted in the database and absent from logs and props.

## Manual check
1. Put the TikTok keys in `.env` and restart the app.
2. Open Pengaturan and connect TikTok.
3. Sign out, then sign in with TikTok.

## Out of scope
Fetching metrics.
