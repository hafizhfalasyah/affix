# Spec 05: Integrations

Each external system is wrapped in one module under `src/services/`, except AI, which uses the framework. Timeout is 30 seconds, or 120 for AI. Errors map to Indonesian messages. Tokens, keys, and raw responses are never logged.

## Text AI (Gemini)
Use built-in `laravel::ai` with the `ai` Cargo feature.

```ini
AI_PROVIDER=gemini
GEMINI_API_KEY=
```

- Two agents, `IdeaAgent` and `BriefAgent`, both with structured output.
- Try the `Balanced` model first. On a quota or overload error, try `Cheapest` once.
- Run through a queued job. One running request per target.
- Record each request in `ai_requests` before sending it.
- Do not retry a daily quota error. Offer **copy-paste mode**: copy the full prompt into any AI chat, paste the JSON back. Pasted output passes the same validation and is stored as `pasted`.
- Free quotas change. Do not hard-code them. Show today's request count and link to the quota page in AI Studio.
- Send only product data, references, and lessons. Google may use free-tier data to improve its products.

**IdeaAgent input**: product and facts, material source, up to 5 references, titles and angles of the product's last 20 contents with IDs, up to 5 recent lessons.
**Output per idea**: `title`, `angle`, `objective`, `format`, `hook_type`, `rationale`, `visual_score` 0–25, `visual_reason`, `similar_to_id` or null.

## TikTok Login Kit (Desktop) and Display API

```ini
TIKTOK_CLIENT_KEY=
TIKTOK_CLIENT_SECRET=
TIKTOK_REDIRECT_URI=http://localhost:8000/auth/tiktok/callback/
```

Always open the app at `http://localhost:8000`, not `127.0.0.1`, so the session cookie matches the callback host.

**Authorize**: `GET https://www.tiktok.com/v2/auth/authorize/`
- Parameters: `client_key`, `response_type=code`, `scope=user.info.basic,video.list`, `redirect_uri`, `state`, `code_challenge`, `code_challenge_method=S256`.
- `code_verifier`: 43–128 random characters, new for each request.
- `code_challenge`: SHA-256 in **hex**, not base64url.
- Keep `state` and `code_verifier` in the session, single use, valid for 10 minutes.

**Token**: `POST https://open.tiktokapis.com/v2/oauth/token/`, form-urlencoded.
- Exchange: `client_key`, `client_secret`, `code`, `grant_type=authorization_code`, `redirect_uri`, `code_verifier`.
- Refresh: `client_key`, `client_secret`, `grant_type=refresh_token`, `refresh_token`. Always store the returned `refresh_token`.
- Access tokens last 24 hours, refresh tokens 365 days. Refresh when less than 1 hour remains, under a lock.
- Disconnect: `POST https://open.tiktokapis.com/v2/oauth/revoke/`.

**Ownership**: the first TikTok account is linked while the owner is signed in by email. After that, TikTok sign-in accepts only that `open_id`. Email sign-in stays as a fallback.

**Data**: confirm request shapes in the official docs before coding.
- Profile: `GET https://open.tiktokapis.com/v2/user/info/`
- Videos: `POST https://open.tiktokapis.com/v2/video/list/`
- Specific videos: `POST https://open.tiktokapis.com/v2/video/query/`, up to 20 IDs per request
- Fields: `id`, `title`, `create_time`, `share_url`, `view_count`, `like_count`, `comment_count`, `share_count`

**Sync**: opening Home dispatches one unique job when the last sync is over 6 hours old. There is also a manual button. Do not use the scheduler, because the laptop is not always on.

**Video URL**: accept `https://www.tiktok.com/@name/video/<id>`. Refuse short links and explain how to copy the full link from a browser.

## Telegram

```ini
TELEGRAM_BOT_TOKEN=
```

- Send only, no webhook. Use `sendMessage`, split by brief section below 4,096 characters.
- Use `getUpdates` once in Settings to find the `chat_id`.
- The token is part of the request URL, so never log that URL.

## AI video mode (after the first release, do not build)
This contract only prevents rework later. Do not add code, tables, or placeholders for it beyond the schema and the locked mode card.
- Flow: actor image → clip per scene → voice → FFmpeg → `final_video` → review, as a Laravel Rust workflow.
- Before each clip: this month's cost + estimate ≤ `ai_monthly_budget_idr`, otherwise stop.
- Record the cost of every clip, including failed clips that are still billed.
- Set `uses_ai_media`. `ai_evidence` holds the tool, prompt, reference photos, and time for appeals.
- Start only after 10 evaluated manual videos and an accurate 3-product test.
