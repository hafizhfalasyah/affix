# T09: Production, review, and schedule

**Requires**: T08
**Read**: `docs/spec/01-features.md` F7 and F8; `docs/spec/03-content-status.md` transition table and Required checks
**Framework skills**: `validation-and-input`, `inertia-frontend`, `database-and-models`, `testing-laravel-rust-apps`
**UI task**: yes. Design depth: standard

## Scope
- Build the Contents board, and add its `href` to the menu. Extend the content page from T07 (`pages/Contents/Show.tsx`) with the remaining actions from `available_actions`. Show a refused action near the status, outside its form: when another tab already changed the status, the form and its error disappear.
- Upload a final video up to 500 MB with progress. Stream playback with seeking. The larger limit applies only to this route.
- Add checklist, approve, revise, change mode, cancel schedule, and archive.
- Add slot suggestion, a WIB date picker, and the weekly Calendar.
- After scheduling, show the TikTok Studio steps with caption copy. After publishing, ask for the video link.

## Done when
- One feature test carries a content from Terpilih to Tayang.
- Replacing a video keeps the old file.
- Non-TikTok, short, and duplicate links are refused with a clear message.
- A publish time in the future is refused beside its field (D17).
- A failed upload leaves no file or row, also when the browser disconnects or the request times out. Today `media_storage::store` runs before the transaction, and a stopped request skips the cleanup in `product_photos::store`. Fix both uploads.
- Video requests are authorized and range limits are validated.

## Manual check
1. Start production for one content, upload any video, and play it.
2. Try to schedule with an incomplete checklist and confirm it is refused.
3. Complete the checklist, schedule it, then paste one of your TikTok links.

## Out of scope
Uploading to TikTok.
