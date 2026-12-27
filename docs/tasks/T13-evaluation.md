# T13: Evaluation and Home

**Requires**: T12
**Read**: `docs/spec/03-content-status.md` Automatic diagnosis; `docs/spec/01-features.md` Home, F8, and F10
**Framework skills**: `database-and-models`, `inertia-frontend`, `ai-sdk`, `testing-laravel-rust-apps`
**UI task**: yes. Design depth: flagship

## Scope
- Implement diagnosis as pure functions, then the evaluation form with a suggested verdict and one lesson.
- Store the lessons. `IdeaAgent` and `BriefAgent` already read the latest ones through `lessons` in `ai/agents/mod.rs`.
- Finish Home with one next step, in this order: paste a live link, due evaluation, review, production, brief, pick an idea, add a product.
- Replace the status names typed into `pages/Home/Index.tsx` with `ContentStatus::label()` sent as props.
- Suggest slots from the owner's data after 10 published videos. `domain/slots.rs` holds the first guess, and `components/contents/review-panel.tsx` tells the owner it is one.
- Compare modes, formats, and hooks with the number of videos behind each result.
- Add one video published 8 days ago with metrics to `samples` in `database/seeders/mod.rs`.

## Done when
- Every diagnosis branch and missing value is tested.
- The evaluated video is excluded from its own comparison median.
- Groups with fewer than 5 videos are labeled as thin data.

## Manual check
1. Open Beranda and follow the suggested step.
2. Evaluate the sample video from 8 days ago.
3. Generate new ideas and check that the lesson was considered.

## Out of scope
Advanced charts and AI video.
