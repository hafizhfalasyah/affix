---
paths:
  - "resources/**"
---

# Frontend and design

Priority when guidance conflicts: accessibility and task clarity > `DESIGN.md` > impeccable > design-taste-frontend. `DESIGN.md` is the only visual source of truth once T02 is saved.

## Product feel
Modern, clean, premium, elegant, professional. It is a daily work tool, so quality shows through typography, spacing, hierarchy, and precise states rather than decoration. Each screen answers one question and has one obvious next action.

## Refuse generic AI output
- No purple or neon gradients, glow, glassmorphism, gradient text, floating blobs, or decorative grids.
- No card inside card, identical card trios, vanity metric tiles, or icon in a tinted square above every heading.
- No emoji as icons, uppercase eyebrow labels, pill badges on everything, or oversized radii.
- No invented numbers, fake activity, filler copy, or vague slogans.
- No default component-library look. Use the tokens and components defined in `DESIGN.md`.

## Interaction and information
- Every screen covers loading, empty, partial, error, success, disabled, and long-content states.
- Empty states explain the first step and offer it. Errors say what happened and what to do next.
- Confirm only destructive or hard-to-undo actions. Preserve typed input after an error. Block double submits.
- Give immediate feedback. Motion clarifies change, lasts 120–240 ms, and respects reduced motion.
- Show units, periods, and freshness beside numbers. Distinguish zero, missing, and stale.
- Never explain status by color alone.

## Accessibility: WCAG 2.2 AA
- Semantic elements first. Everything works by keyboard with a visible focus and a logical order.
- Text contrast 4.5:1, large text and controls 3:1, in light and dark mode.
- Label every field, connect errors to fields, and announce async results. Return focus after dialogs.
- Touch targets are at least 44 px. Content works at 360 px and at 200% zoom without horizontal page scroll.

## Code
- Tokens live in `resources/css/app.css` under `@theme`. No raw hex, arbitrary spacing, or one-off font sizes in components.
- Reuse `components/ui` before creating a component. Use one icon set and one date and currency formatter.
- Copy is natural Indonesian, short, and specific. Buttons name the action, such as "Simpan produk".
