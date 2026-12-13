## 1. Media
- [ ] 1.1 Accept `mp4/mov/m4v/webm` in `is_image_path`, serve their MIME types, play them with `<video autoplay loop muted playsinline>`.

## 2. Reminder mode
- [ ] 2.1 `reminder.rs`: natural ordering, folder listing, clamps, scheduler loop; unit tests for order and timer (paused tokio clock).
- [ ] 2.2 Persist `reminder_enabled`, `reminder_folder`, `reminder_interval_min`, `reminder_display_s`, `reminder_next_index`.
- [ ] 2.3 Hidden `reminder` window shown without focus, auto-hide, click/Esc dismissal; main viewer hidden at startup when the mode is on.
- [ ] 2.4 Reminder menu: Next Reminder Now, Pause Reminders.
- [ ] 2.5 Settings Reminder tab: folder picker, interval, display duration, on/off.

## 3. Validation
- [ ] 3.1 `cargo test`, `cargo clippy --all-targets -- -D warnings`, `npm run test:ui`.
- [ ] 3.2 Mac build with the 13 real GIFs, interval 1 min, one full observed cycle.
