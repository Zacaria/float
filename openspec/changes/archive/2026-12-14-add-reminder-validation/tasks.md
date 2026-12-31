## 1. Implementation

- [x] 1.1 `reminder.rs`: day counter (`roll_day`, `today_label`) with unit tests, including the midnight reset.
- [x] 1.2 Persist `reminder_require_done`, `reminder_day`, `reminder_done_today`, `reminder_skipped_today`.
- [x] 1.3 In "Wait until done" mode: presenting does not advance the index and starts no hide timer; `reminder_action` handles done / skip / hide.
- [x] 1.4 Reminder menu shows "Today: N done · M skipped", refreshed on every action and on date change.
- [x] 1.5 Reminder window shows Done / Skip / Hide buttons; Esc hides; Settings Reminder tab gets the toggle.

## 2. Validation

- [x] 2.1 `cargo test`, `cargo clippy --all-targets -- -D warnings`, `npm run test:ui`, `openspec validate add-reminder-validation --strict`.
- [x] 2.2 Real app run under Xvfb on Linux: an unanswered reminder comes back, 3 actions give the right menu count.
- [x] 2.3 Mac build with the 13 real GIFs delivered to the owner's try card.
