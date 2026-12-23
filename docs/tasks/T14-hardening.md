# T14: Security and quality hardening

**Requires**: T10, T13
**Read**: all of `.claude/rules/`; `docs/spec/01-features.md` non-functional requirements
**Framework skills**: `writing-laravel-rust-apps`, `testing-laravel-rust-apps`, `inertia-frontend`
**UI task**: yes. Design depth: flagship

## Scope
- Map every route, upload, job, and external call to its protection. Fix gaps.
- Add a Content Security Policy that fits the production build, and `no-store` on private responses.
- Review logs, errors, props, and files for private data.
- Run `cargo audit` and `npm audit --omit=dev`. Fix or explain each relevant finding.
- Remove unused code, routes, props, assets, and dependencies across the repository. Correct files that break the map in `architecture.md`.
- Run `impeccable` with `audit` and `harden` across all screens, then test the full journey by keyboard and at 360 px.

## Done when
- A test lists every private route and proves guests are refused.
- No secret or token pattern appears in tracked files, logs, or page props.
- The app works in release mode with the policy enabled and no console errors.
- The report names every removed item and any accepted risk.

## Manual check
1. Follow one content from idea to evaluation on the laptop.
2. Repeat the main screens at phone width.
3. Read the list of accepted risks.

## Out of scope
New features.
