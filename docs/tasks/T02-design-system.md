# T02: Design system and app shell

**Requires**: T01
**Read**: `PRODUCT.md`; `docs/spec/01-features.md` Screens; `.claude/rules/frontend.md`
**Framework skills**: `inertia-frontend`, `testing-laravel-rust-apps`
**UI task**: yes. Design depth: flagship

## Scope
- During planning, run `impeccable` with `shape` for the app shell and Home. Add one `design-taste-frontend` exploration of kind `dashboard`. Present 3 clearly different directions in the plan, each with type, color, density, and one signature detail, and recommend one. The owner chooses.
- Turn the chosen direction into Tailwind tokens for light and dark mode. Self-host at most two font families with their licenses.
- Build the shell: side navigation on desktop, bottom navigation on phones, page header, and account menu.
- Build only the primitives the shell, sign-in, and Home need now. Later tasks add others on demand.
- Redesign sign-in and build Home's first-run state. Add a simple AFFIX wordmark and favicon from the chosen type.
- Run `impeccable` with `document` to write `DESIGN.md` from the finished code.

## Done when
- The owner picked a direction before coding.
- `DESIGN.md` matches the code and covers tokens, type, spacing, components, states, motion, and don'ts.
- Token pairs meet the contrast rules in both modes.
- Navigation links only to screens that exist.

## Manual check
1. Open sign-in and Home on the laptop, then narrow the window to phone width.
2. Switch between light and dark mode.
3. Use only Tab, Enter, and Escape to move around.

## Out of scope
Domain screens, component showcase page, unused primitives.
