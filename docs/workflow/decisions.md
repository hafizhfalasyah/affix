# Decisions

An **Accepted** decision overrides `docs/spec/`. Agents may add rows as **Proposed**. Only the owner accepts or rejects them.

| ID | Decision | Reason | Status |
|---|---|---|---|
| D01 | PostgreSQL, not SQLite | Owner's choice and the framework default | Accepted |
| D02 | Run locally without hosting | One user, no starting cost | Accepted |
| D03 | Manual and AI modes. The first release enables manual only | Avoid spending before results are proven | Accepted |
| D04 | Pin `laravel-rust` to `=0.5.0` | Beta software, minor versions may break APIs | Accepted |
| D05 | Custom TikTok OAuth instead of `social::Driver` | The driver sends `client_id`. TikTok needs `client_key` and a hex PKCE challenge | Accepted |
| D06 | Schedule in TikTok Studio, not through an API | The standard posting API cannot attach a product link | Accepted |
| D07 | Plan each task and get approval before building | Cheaper to correct a plan than code | Accepted |
| D08 | `DESIGN.md` is the only visual source of truth | Prevents two design skills from pulling in different directions | Accepted |
| D09 | No password reset. T14 adds an `owner:password` command | One local owner with console access | Accepted |
| D10 | No "remember me" on sign-in | Not needed, and a long-lived cookie adds risk | Accepted |
| D11 | Home and sign-in may exceed the 120–240 ms motion limit in `.claude/rules/frontend.md` | Both are cinematic by the owner's choice. Work screens keep the limit | Accepted |
| D12 | One "Menu" toggle on every screen size instead of the side and bottom navigation named in T02 | The owner wants minimal chrome | Accepted |
| D13 | After plan approval the agent finishes a task by itself, including commit and push. The owner tests by hand afterwards and reports problems with `/fix` | The owner wants every task completed without reminders | Accepted |
| D14 | Push to `staging`, wait for CI, then push the same commit to `main`. Commits use `(type) summary` without a co-author. This replaces Conventional Commits | The owner's delivery rules in `.claude/rules/delivery.md` | Accepted |
| D15 | The GitHub repository stays public | Owner's choice. Real data and secrets never enter it | Accepted |
| D16 | Choosing or changing to AI mode is refused until `ai_video_enabled` is on. The status engine takes the estimated AI cost from its caller | F5 locks AI mode, which the transition table does not mention | Accepted |
| D17 | Refuse a `published_at` in the future when a video link is saved, starting with the T09 form | A wrong time blocks the evaluation and `published` has no way back. The specification does not require it | Accepted |
| D18 | A recorded purchase cost stays when a product's source changes from `purchased`. Choosing `purchased` again corrects the same cost | The money was spent. A wrong amount can still be corrected | Accepted |
| D19 | `ai_requests.purpose` also allows `test` | The connection test in Settings is recorded and counted without posing as an idea request | Accepted |
| D20 | When the `Balanced` model does not answer within 2 minutes, try `Cheapest` once, as after an overload error | On 2026-12-26 the free `Balanced` model was overloaded: some calls got a 503, others no answer within 30 seconds, while `Cheapest` answered in about a second. The spec names only quota and overload errors | Accepted |
| D21 | A missing rating subtracts nothing from the idea score, while a missing sold count scores 4. Rejected ideas are scored again with the product, and ideas of an archived product are hidden until it returns | F4 penalizes only a rating below 4.5. A rejected idea can be reopened, and an archived product's idea cannot be picked | Accepted |
| D22 | A valid brief moves the content from Terpilih to Brief siap by itself | The brief is the only requirement of that step, so a separate confirmation adds nothing. The specification does not settle it | Accepted |
| D23 | Switching the hook also rewrites scene 1: its action, on-screen text, and narration come from the chosen hook. A hook too long for scene 1 is refused with the reason | Otherwise the brief names one hook and films another. The specification does not settle it | Accepted |
| D24 | A video is replaced only in Produksi. During Review a replacement needs a revision, which empties the checklist | Ticks given to the old video would otherwise approve the new one, so the form also sends the video it shows and ticks from an old tab are refused. The specification does not settle it | Accepted |
| D25 | Refuse a `published_at` earlier than the content's `created_at`, beside its field | A mistyped year such as `0026` would be permanent and would pass the 7-day wait at once. The specification does not require it | Accepted |
| D26 | When it is unclear whether a Telegram message arrived, the delivery stops and the owner continues with "Kirim sisanya", which may repeat at most that one message. Only a 429 is retried automatically | Telegram has no idempotency key, so an automatic retry after a timeout or a 5xx could send a message twice. One gap stays: if the computer stops between a delivery and saving the count, that message can arrive twice | Accepted |
| D27 | A delivery to Telegram stops when its brief is no longer the active version. The new version is sent from its first message, when the owner asks for it | After a pause, the rest of the old version would mix with the new one in the chat | Accepted |
