---
paths:
  - "src/**"
  - "resources/js/**"
  - "database/**"
  - "tests/**"
---

# Architecture and file structure

Every file has one obvious home. If two locations seem right, follow this map. Changing the map needs an accepted decision.

```text
src/
  ai/mod.rs             the HTTP client's limits: 2 minutes for Gemini, 30 seconds for the rest
  ai/agents/            one file per agent; mod.rs for the prompt data they share
  config/               typed config sections; services.rs for the keys of external services
  console/              one file per command
  domain/               business rules, no HTTP or external calls
    content_status/     transitions, checks, errors
    brief/              the only creator of `briefs`: payload, validation, copied text
    ai_requests.rs      the only writer of `ai_requests`: start, retry, paste, copy text, today's count
    ideas.rs            the only creator of `contents`: stores an AI answer, scores unpicked ideas again
    idea_score.rs       the score tiers and the score of one idea
    diagnosis.rs
    profit.rs
    slots.rs            the next free publishing time
    purchase_cost.rs    the only writer of the product form's purchase cost
  http/handlers/        one file per resource
  http/middleware/
  jobs/                 one file per job
  models/               model, enums, relations, factory in one file; labels.rs for all enum labels
  routes/
  services/             one module per external system: tiktok/, telegram/; media_storage.rs stores an upload and its rows together
    telegram/           the only caller of Telegram; delivery.rs keeps the progress of a brief in the cache and queues the job
resources/js/
  pages/<Resource>/     Index.tsx, Show.tsx, Create.tsx, Edit.tsx
  components/ui/        generic primitives, no domain knowledge
  components/<domain>/  shared by two or more pages of that domain
  layouts/
  lib/                  small pure helpers, one topic per file
  types/                types shared across pages
tests/                  one file per resource or domain rule
database/migrations/  database/seeders/
```

## Dependency direction
`routes → handlers → domain and services → models`. Domain never imports handlers or services. For AI requests, `domain/ai_requests.rs` queues the job, reads the agents' output types, and builds a brief's prompt again on a retry; the job calls the agent and stores the result through the domain. `components/ui` never imports domain components. Pages do not import other pages.

## Naming
| Item | Style | Example |
|---|---|---|
| Rust files, functions, tables, columns | snake_case | `idea_score.rs` |
| Rust types, React components | PascalCase | `ContentStatus` |
| Inertia page files and folders | PascalCase | `pages/Products/Index.tsx` |
| Other frontend files | kebab-case | `status-badge.tsx` |
| Docs | kebab-case | `owner-guide.md` |
| Routes | kebab-case, plural nouns | `/trend-references` |

Use one domain term everywhere, as spelled in `docs/spec/02-database.md`.

## Placement
- Create a folder or module only when its first real file exists.
- Start in the page or handler file. Extract when a second caller exists or the file holds two responsibilities.
- Split files near 300 lines when there is a natural seam. Do not split only to hit a number.
- Handlers read input, authorize, call one operation, and respond. Rules belong in `domain/`.
- No `utils`, `helpers`, `common`, `misc`, or `shared` buckets. No `_old`, `-new`, `v2`, or `copy` files.
