@AGENTS.md

# AFFIX

Private, single-owner app that plans, briefs, and tracks faceless men's fashion videos for TikTok Affiliate. Runs locally on Windows. Stack: Laravel Rust, Inertia React, TypeScript, Tailwind, PostgreSQL.

## Language
- Code, comments, docs, plans, and commits: English.
- All UI copy, validation messages, and AI-generated briefs: Indonesian.
- Replies and reports to the owner: Indonesian.

## Source of truth
`docs/workflow/decisions.md` (Accepted) > `docs/spec/` > approved plan > task file > existing code.
- `docs/spec/` is frozen. Never edit it. If it is wrong or incomplete, add a Proposed decision, stop, and ask.
- Never guess Laravel Rust APIs. It is not Laravel PHP. Read the skill named in the task at `.agents/skills/<name>/SKILL.md`, then the installed docs.

## Workflow
One task at a time, in order: `/draft` → owner approval → `/build` → `/style` (UI tasks) → `/check` → `/save`.
- Do not write application code without an approved plan, except through `/fix`.
- Plan approval is the only stop. After it, `/build` runs the remaining steps by itself. `/fix` ends with `/save` too.
- If the owner asks for a task in plain words, read and follow the same skill files in `.claude/skills/`.
- Every change ends the same way, without being asked: update all affected documentation including `README.md`, commit as `(type) summary` without a co-author, push to `staging`, verify, push to `main`, verify. The procedure is `.claude/rules/delivery.md`.

## Non-negotiables
- Security and data protection outrank speed, convenience, and looks.
- Content status changes only through the single transition function in `docs/spec/03-content-status.md`.
- No automatic TikTok upload, scraping, or browser automation against TikTok.
- Tests never call real AI, TikTok, or Telegram services.
- Secrets live only in `.env`. Never read, print, or commit it. Add new variable names to `.env.example`.
- Build the simplest thing that satisfies the task. Leave no dead code, file, folder, dependency, or config behind.
- Stay inside the active task. Report unrelated findings in one line.

Detailed rules live in `.claude/rules/`. `delivery.md` always loads. Architecture, code quality, security, and frontend load by path.

## Token discipline
- Read only the files the task or plan names, plus the code you will change. Search first, then read the relevant range.
- While iterating use `cargo check` and `cargo test --quiet <filter>`. Run the full gate once, at the end.
- Never paste file contents or long command output into replies.

## Shell
PowerShell on Windows: chain with `;`, search with `Select-String`. Do not use `&&` or `grep`.
