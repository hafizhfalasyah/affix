# T06: Text AI service

**Requires**: T05
**Read**: `docs/spec/05-integrations.md` Text AI; `docs/spec/02-database.md` table `ai_requests`
**Framework skills**: `ai-sdk`, `queues-and-workflows`, `inertia-frontend`, `testing-laravel-rust-apps`
**UI task**: yes. Design depth: standard

## Scope
- Build the request flow: record, run in a job, store output and token usage, and map errors.
- Add `IdeaAgent` with the structured output in the spec. `BriefAgent` comes in T08.
- Apply the `Balanced` then `Cheapest` order and block duplicate running requests.
- Add a request status component that refreshes itself, with retry.
- Add copy-paste mode using the same prompt and validation.
- Create Settings with today's request count and a connection test.

## Done when
- Tests cover success, exhausted quota, timeout, invalid output, duplicate request, and pasted output.
- Without `GEMINI_API_KEY`, the app works and copy-paste mode is offered.
- Prompts contain no secrets or owner data.

## Manual check
1. Put `GEMINI_API_KEY` in `.env` and restart `laravel dev`.
2. Open Pengaturan and run the AI connection test.
3. Confirm it succeeds and the count increases.

## Out of scope
Idea and brief screens.
