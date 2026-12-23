# Spec 03: Content status

```mermaid
stateDiagram-v2
  [*] --> idea
  idea --> selected: pick + mode
  idea --> rejected
  rejected --> idea: reopen
  selected --> briefed: valid brief
  briefed --> producing: material ready
  briefed --> selected: change mode
  producing --> selected: change mode
  producing --> review: final video exists
  review --> producing: revise
  review --> scheduled: checklist complete
  scheduled --> review: cancel schedule
  scheduled --> published: TikTok link
  published --> evaluated: after 7 days
```

UI labels in order: Ide, Ditolak (`rejected`), Terpilih, Brief siap, Produksi, Review, Terjadwal, Tayang, Dievaluasi, Diarsipkan (`archived`).

## Transition table
Anything not listed is refused.

| From | To | Requirement | Effect |
|---|---|---|---|
| idea | selected | Mode chosen, product not archived | Save mode |
| idea | rejected | Reason given | None |
| rejected | idea | None | None |
| selected | briefed | Active valid brief for this mode | None |
| briefed | producing | Manual: material is not `none`. AI: enabled and estimated cost fits this month's remaining limit | None |
| briefed, producing | selected | New mode differs | Change mode, deactivate brief |
| producing | review | Current final video exists | None |
| review | producing | Revision note given | Clear all checks |
| review | scheduled | `planned_at` in the future, all required checks ticked | Save schedule |
| scheduled | review | Reason given | Clear `planned_at` |
| scheduled | published | Valid, unused TikTok video URL | Set `tiktok_url`, `tiktok_video_id`, `published_at` |
| published | evaluated | Live for at least 7 days, metrics exist, lesson given | Save evaluation |
| selected, briefed, producing, review | archived | Reason given | None |

A content in `selected` may change mode without changing status. The change is still logged.

## Execution rules
- One function, `transition(content_id, action)`, handles everything in one transaction: lock the row, check requirements, update, write `content_status_logs`.
- A failed requirement returns an Indonesian message naming what is missing. Data stays unchanged.
- The UI shows only allowed actions. The server checks again.
- The owner confirms `published_at`, prefilled from `planned_at`. When TikTok is connected, the API time replaces it.

## Required checks before scheduling

| Key | UI text |
|---|---|
| `product_match` | Warna, bahan, dan potongan di video sama dengan halaman produk |
| `claims_match` | Semua klaim dan harga sesuai halaman produk |
| `no_face` | Tidak ada wajah asli, termasuk di pantulan |
| `hook_visible` | Hook terlihat dan terbaca dalam 3 detik pertama |
| `original` | Rekaman milik sendiri atau sudah berizin, tanpa watermark |
| `music_allowed` | Musik diizinkan untuk konten komersial |
| `ai_label` | Label AI akan diaktifkan (required only when `uses_ai_media`) |
| `cart_ready` | Produk yang benar siap dipasang di keranjang |

## Automatic diagnosis
Uses the latest metric and input rows, evaluated in order. Medians come from other videos live for at least 7 days with that value present.

1. **insufficient_data**: live under 7 days, views under 200, or fewer than 10 comparison videos.
2. **hook**: 3-second retention below median.
3. **call_to_action**: product clicks ÷ views below median.
4. **product**: at least 30 clicks and orders ÷ clicks below median.
5. **healthy**: otherwise.

A missing value skips its step and is listed as missing data. Suggested verdict: `healthy` → `repeat`, `product` → `stop`, `hook` and `call_to_action` → `improve`, `insufficient_data` → none. The owner can override it. The numbers 200, 10, and 30 are initial assumptions.
