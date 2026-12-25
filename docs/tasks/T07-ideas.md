# T07: References and ideas

**Requires**: T06
**Read**: `docs/spec/01-features.md` F2 to F5; `docs/spec/03-content-status.md` transitions from `idea` and `rejected`
**Framework skills**: `validation-and-input`, `inertia-frontend`, `ai-sdk`, `testing-laravel-rust-apps`
**UI task**: yes. Design depth: standard

## Scope
- Build References: list, add, edit, delete.
- Build Ideas: choose a product, generate 5 ideas, and inspect each score.
- Send requests with `ai_requests::start(AiPurpose::Ideas, ..)` and the prompt from `idea_agent::prompt_for`. Show them with `AiRequestView` and `components/ai/ai-request-status.tsx`. Read the stored `response` of a `succeeded` or `pasted` request as `IdeaOutput`.
- On Pengaturan the test button reads "Menguji…" while any request is pending. Limit that to connection tests, because idea requests will also be pending.
- Compute scores in `domain/idea_score.rs`. Recompute unpicked ideas when product data changes.
- Picking asks for a mode. The AI option is locked with its reason. Rejecting asks for a reason.
- Flag similar ideas and link to the earlier content.

## Done when
- Every score boundary is tested, including missing data and the rating penalty.
- A `similar_to_id` that was not in the input is ignored.
- Picking and rejecting go through `transition`.

## Manual check
1. Open Riset and add 2 notes from popular TikTok videos.
2. Open Ide, choose a product, and generate 5 ideas.
3. Inspect a score, pick one idea in manual mode, and reject another.

## Out of scope
Brief generation.
