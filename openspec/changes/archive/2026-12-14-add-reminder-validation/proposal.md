## Why

The owner uses Reminder mode for exercise GIFs. A reminder that hides by itself moves the sequence on whether or not the exercise was done. He asked for a mode where the sequence waits until he validates the step, with the option to hide or skip it, and a count of validated items at the end of the day.

## What Changes

- New Reminder option "Wait until done" (off by default).
- When it is on, a reminder stays visible with three buttons: Done, Skip, Hide. It does not hide after the display duration and a click on the media does not dismiss it.
- Done counts the step as done and moves to the next file. Skip moves to the next file and counts it as skipped. Hide (or Esc) only hides it: the same file comes back at the next reminder.
- A day counter (done / skipped) is persisted, shown in the Reminder menu as "Today: N done · M skipped" and reset when the local date changes.

## Impact

- Specs: `reminder-mode` (pending in `add-reminder-mode`) gains the validation requirements; usage pings add the feature name `reminder_done` when the option is on.
- Code: `src-tauri/src/reminder.rs` (day counter logic), `src-tauri/src/main.rs` (setting, `reminder_action` command, menu item, day rollover), `dist/index.html` (action buttons), `dist/settings.html` (toggle).
