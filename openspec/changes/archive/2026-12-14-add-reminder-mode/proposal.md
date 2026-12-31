## Why

Desk workers forget to stand up. The owner keeps a folder of exercise GIFs (`jifa_1.gif` … `jifa_13.gif`) and wants Float to show the next one every X minutes, in order, like a pomodoro for movement breaks.

## What Changes

- Float accepts videos (`mp4`, `mov`, `m4v`, `webm`) next to images and plays them muted and looped. GIF handling is unchanged.
- New Reminder mode: a chosen folder is played in natural filename order (`jifa_2` before `jifa_10`), one item every X minutes, wrapping back to the first.
- Between reminders the reminder window is hidden and the app stays alive. At reminder time the window appears on top without taking keyboard focus, then hides after a display duration, or on click / Esc.
- The index of the next item survives restarts.
- Settings gets a Reminder tab: folder, interval (default 30 min), display duration (default 60 s), on/off.
- A Reminder menu offers "Next Reminder Now" and "Pause Reminders".

## Impact

- Specs: new `reminder-mode` capability; `display-image` and `file-selection` accept videos.
- Code: `src-tauri/src/main.rs` (settings, scheduler, reminder window, menu), new `src-tauri/src/reminder.rs` (ordering and timer logic), `dist/index.html` (video element, reminder presentation), `dist/settings.html` (Reminder tab).
- No network access, no new plugin, no media committed to the repository.
