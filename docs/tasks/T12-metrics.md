# T12: Metrics, commission, and costs

**Requires**: T09, T11
**Read**: `docs/spec/05-integrations.md` Data, Sync, and Video URL; `docs/spec/01-features.md` F9 and F11; `docs/spec/02-database.md` Data rules
**Framework skills**: `queues-and-workflows`, `database-and-models`, `inertia-frontend`, `testing-laravel-rust-apps`
**UI task**: yes. Design depth: standard

## Scope
- Sync metrics through `video/query` in groups of 20 IDs with one unique job.
- Set `published_at` from TikTok. Mark videos the API does not return as not found, without deleting data.
- Add quick entry of retention, clicks, orders, and commission for several videos.
- Add cost entry and the Performance screen with profit per content and per mode.
- The product form owns the oldest `product_purchase` cost of a product (`domain::purchase_cost`). Keep it from overwriting a purchase entered by hand.

## Done when
- Cumulative rows are never summed, proven by a test.
- Product cost allocation follows the Data rules, including the remainder.
- Without TikTok, metrics can still be entered by hand.
- Every number shows its freshness.

## Manual check
1. Open Performa and sync.
2. Compare one video's views with the TikTok app.
3. Enter clicks and commission for one video and check its profit.

## Out of scope
Diagnosis and suggestions.
