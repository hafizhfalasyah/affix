# T10: Send briefs to Telegram

**Requires**: T08
**Read**: `docs/spec/05-integrations.md` Telegram
**Framework skills**: `writing-laravel-rust-apps`, `queues-and-workflows`, `inertia-frontend`, `testing-laravel-rust-apps`
**UI task**: yes. Design depth: standard

## Scope
- Add connection settings: instructions, find chat, choose chat, send test.
- Add a send button to the brief. Split messages by section and send them in order through a job. `sections` in `domain/brief/text.rs` already gives the title and text of each section, and the material warning.

## Done when
- Long briefs split at section boundaries and special characters are safe.
- A retry does not resend parts already delivered.
- The token never appears in logs or errors, proven by a test.
- Without a token, the button is disabled with instructions.

## Manual check
1. Open Pengaturan, find your chat, and select it.
2. Send the test message.
3. Send one brief and read it on your phone.

## Out of scope
Bot commands and reminders.
