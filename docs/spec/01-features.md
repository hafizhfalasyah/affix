# Spec 01: Features

## Goal
Help one person without a content background publish faceless men's fashion affiliate videos consistently, and learn which ones earn commission. Starting target: 3 videos a week.

## Principles
- Every video follows the same flow and tracking, whatever its production mode.
- Nothing is published without the owner's approval.
- Starting cost is Rp0. Paid features stay off until enabled with a spending limit.
- The owner's face never appears.

## Screens

| Screen (UI label) | Content and main actions |
|---|---|
| Home (Beranda) | One suggested next step, videos published this week against target, videos per status, summary by mode |
| Products (Produk) | List, add, edit, archive. Facts, photos, material source, commission per order |
| References (Riset) | Notes on popular videos: link, hook, format, why it works. Optional product link |
| Ideas (Ide) | Generate 5 ideas from a product and references, sorted by score. Pick with a mode, or reject |
| Contents (Konten) | Board by status, filtered by mode and product |
| Content detail | Active brief, files, checklist, schedule, status history, metrics, costs, evaluation |
| Calendar (Kalender) | Scheduled and published videos by week |
| Performance (Performa) | Latest metrics per video, comparison by mode, format, and hook |
| Settings (Pengaturan) | Weekly target, exchange rate, AI limit, TikTok and Telegram connections, AI usage today |

## Functional requirements

**F1 Products.** Facts (colors, materials, sizes, features) are copied from the product page and are the only basis for claims. Material sources: `none`, `sample`, `purchased`, `seller_footage`. `seller_footage` requires a permission note. A purchase price is recorded as a cost.

**F2 References.** Entered by the owner from TikTok or TikTok Creative Center. No scraping.

**F3 Ideas.** Each has a title, angle, objective, format, hook type, and rationale. Ideas similar to the product's last 20 contents are flagged.

**F4 Idea score (0–100).** Computed in code, except visual strength.

| Component | 25 | 18 | 10 | 4 |
|---|---|---|---|---|
| Commission per order | ≥ Rp20.000 | ≥ Rp10.000 | ≥ Rp5.000 | below |
| Units sold | ≥ 10,000 | ≥ 1,000 | ≥ 100 | below |

- A rating below 4.5 subtracts 8 from the units-sold component, minimum 0. Missing data scores 4.
- Material readiness: `purchased` or `sample` 25, `seller_footage` 18, `none` 0.
- Visual strength: 0–25 from AI, with a required reason.
- Thresholds are initial assumptions. Keep them as constants in one place.

**F5 Mode.** Chosen per content when an idea is picked, and changeable until review. AI mode appears locked with an explanation until `ai_video_enabled` is on and a limit is set.

**F6 Brief.** See `04-brief.md`. Can be regenerated, edited, and sent to Telegram. Old versions are kept.

**F7 Production.** Upload the final video (MP4 or MOV, up to 500 MB), play it, tick the checklist, then approve or request a revision with a note.

**F8 Scheduling.** The system suggests a slot and records the plan. The owner schedules the video and attaches the product in TikTok Studio, then pastes the video link after it is live.
- Initial slots: Tuesday, Thursday, Saturday at 19:00 WIB. These are a guess, and the UI says so.
- After 10 published videos, suggest the hour with the highest median views from the owner's data.

**F9 Metrics.** Views, likes, comments, and shares come from the TikTok API. Retention, product clicks, orders, and commission are entered by hand.

**F10 Evaluation.** Diagnosis rules are in `03-content-status.md`. Lessons feed later ideas and briefs.

**F11 Costs.** Recorded per content or product. Profit = commission − costs, shown by mode.

## Non-functional requirements
- Listens on loopback only. Every page requires sign-in, except sign-in and the OAuth callback.
- TikTok tokens are encrypted at rest. Secrets never reach the frontend or logs.
- AI, TikTok, or Telegram failures show an actionable message and never corrupt data.
- Time is stored in UTC and shown in WIB. Money is integer rupiah.
- Works from 360 px to desktop, in light and dark mode, at WCAG 2.2 AA.
- Lists are paginated or bounded.

## Out of scope for the first release
AI video generation, automatic upload, the TikTok Shop API, multiple users, and hosting. The AI mode contract is in `05-integrations.md`.
