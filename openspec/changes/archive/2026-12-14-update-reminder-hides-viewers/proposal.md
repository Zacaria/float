## Why

With Reminder mode turned on from Settings or the menu, the main viewer stayed open, so two GIFs were on screen: the old one and the reminder. The owner expected Reminder mode to hide the main window.

## What Changes

- Starting Reminder mode (Settings, menu, launch) hides every viewer window; only the reminder window appears.
- File › Open… and the Dock icon bring a viewer back; reminders keep running.
- Stopping Reminder mode (switch off or Pause Reminders) shows the viewers again.
- Settings › Reminder: "Show for" is disabled while "Wait until done" is on, since it is not used then.

## Impact

- Affected specs: reminder-mode
- Affected code: `src-tauri/src/main.rs`, `src-tauri/src/reminder.rs`, `dist/settings.html`
