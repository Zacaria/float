## 1. Implementation

- [x] 1.1 `reminder::viewer_change` decides hide/show on a running→stopped or stopped→running transition (unit test).
- [x] 1.2 `set_settings`, `choose_reminder_folder` and launch apply it; File › Open and Dock reopen show the viewer.
- [x] 1.3 Settings: "Show for" disabled under "Wait until done" (UI test).

## 2. Validation

- [x] 2.1 `cargo test`, `cargo clippy --all-targets -- -D warnings`, `npm run test:ui`, `openspec validate update-reminder-hides-viewers --strict`.
- [x] 2.2 Real app under Xvfb: a viewer with an image is open, Reminder mode is turned on in Settings, Next Reminder Now shows only the reminder window.
- [x] 2.3 Mac build and launcher delivered to the owner's try card.
