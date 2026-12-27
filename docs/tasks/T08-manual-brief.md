# T08: Manual brief

**Requires**: T07
**Read**: `docs/spec/04-brief.md`; `docs/spec/01-features.md` F6; `tests/fixtures/brief_manual.json`
**Framework skills**: `ai-sdk`, `validation-and-input`, `inertia-frontend`, `testing-laravel-rust-apps`
**UI task**: yes. Design depth: flagship

## Scope
- Add the typed payload and all validation rules in `domain/brief/`, and connect them to the `briefed` requirement.
- Add `BriefAgent` with the instructions in the spec. The framework already retries invalid output once with its errors.
- Handle `AiPurpose::Brief` in `domain/ai_requests.rs` (`paste`, `copy_text`, `use_answer`) and in `jobs/run_ai_request.rs` (`ask`). Until then `use_answer` stores nothing for a brief, and the other three refuse it.
- Extend the content page from T07: `http/handlers/contents.rs` and `pages/Contents/Show.tsx`. It already shows the plan and score, and says the brief is not available yet; replace that text.
- Build the 7-section view for reading at arm's length on a phone. The scene table becomes a step-by-step list on small screens.
- Add hook switching, editing, regeneration, version history, copy buttons, and a print view.

## Done when
- The fixture passes, and each rule has a failing variant.
- Only one brief is active, even when two requests finish together.
- With material source `none`, the brief shows its warning and cannot enter production.
- Claims without a filled product fact are refused.

## Manual check
1. Open a content in Terpilih and create its brief.
2. Read it as if filming today and note anything unclear.
3. Switch the hook, edit one narration, and open the print view.

## Out of scope
Telegram and video upload.
