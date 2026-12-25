---
name: style
description: Verify and refine the screens of one UI task in a real browser using impeccable and Playwright MCP
argument-hint: "[task ID, e.g. T05]"
---

Refine the interface of task **$ARGUMENTS**. Keep behavior, scope, and factual copy unchanged.

1. Read `docs/tasks/$ARGUMENTS-*.md`, `PRODUCT.md`, `DESIGN.md`, and `.claude/rules/frontend.md`. List the screens this task changed.
2. Start the app in the background if it is not running. Open `http://localhost:8000` with Playwright MCP. If sign-in is needed, ask the owner to sign in inside the opened browser window. Never ask for the password.
3. For each screen, use browser snapshots first and screenshots only to judge appearance. Check:
   - 360×800, 768×1024, and 1366×768, in light and dark mode;
   - the main action by mouse and by keyboard only, with focus visible and returned correctly;
   - empty, error, loading, and long-content states;
   - console errors and failed requests.
4. Run the `impeccable` skill with `audit` on the changed screens, then with `polish` on the weakest one.
5. Only if the task says `Design depth: flagship`: run `impeccable` with `critique`, then ask `design-taste-frontend` to critique the result. Use it as a critic. It must not restyle the app or replace `DESIGN.md`.
6. Fix real findings in one batch, preferring shared components and tokens over page-level patches. Check the affected screens again. Do at most two rounds.
7. Run `npm run types:check`, `npm run check`, and `npm run build`, plus related tests if markup or behavior changed. Close the browser, stop any server you started, and delete temporary screenshots.

If a skill or Playwright MCP is unavailable, say so, continue with what is available, and list what was not verified.

Reply in Indonesian, at most 12 lines: screens checked, what improved, what remains, and anything the owner should judge by eye. If `/build` started this skill, continue with its next step. Otherwise end with **Langkah Anda sekarang**, following "Closing every report" in `CLAUDE.md`; the next command is `/check $ARGUMENTS`.
