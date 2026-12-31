# Using Float

Float supports macOS and Windows, with Linux available for development only. Stable behavior is defined in `openspec/specs/`; the current Settings work is tracked in `openspec/changes/redesign-settings-surface/` until its final cross-platform verification is complete.

## Features

- Always-on-top window on launch (macOS + Windows).
- Open an image via File → Open… (`Cmd/Ctrl+O`); title shows the filename.
- Manual Fit to Image Now (`Cmd/Ctrl+F`) when the viewer window needs resizing.
- Dedicated Settings window (`Cmd+,` / `Ctrl+,`) with Behavior, Appearance and Reminder tabs.
- Configurable slideshow timing with looping previous/next navigation for multi-image selections.
- Real native window opacity control plus durable aspect-lock and click-through preferences.
- Per-window image isolation, so changing one Float window does not replace another.
- Polished empty, missing-file, and failed-load states.

Relevant specs: `openspec/specs/always-on-top/`, `openspec/specs/file-selection/`, `openspec/specs/display-image/`, `openspec/specs/fit-window/`, `openspec/specs/aspect-lock/`, `openspec/specs/menu-and-shortcuts/`, `openspec/specs/window-size/`, and `openspec/changes/redesign-settings-surface/` for the pending Settings delta.

## Reminder mode

Open **Settings › Reminder**, choose a folder of images or videos, set the interval and display duration, then enable Reminder mode. While it is on, Float hides its viewer windows so only the reminder appears; **File › Open…** or the Dock icon bring a viewer back, and turning Reminder mode off reopens them. Float shows files in natural name order and remembers the next file. Use **Reminder › Next Reminder Now** to show the next file immediately, or **Pause Reminders** to pause or resume the schedule. Click a reminder or press Escape to dismiss it when **Wait until done** is off.

Enable **Wait until done** to keep each reminder visible until you choose Done, Skip, or Hide. Hide (or Escape) brings the same file back next time; the Reminder menu shows today's done and skipped counts.

## Usage statistics

At launch and once a day, Float sends the project name, a random install ID, event type, app version, operating system, and the names of enabled features (reminder, slideshow, click-through, aspect lock, and blur). It never sends file names or paths.

It also sends one `click` event, with the same fields plus a fixed code and French label, for each of these actions:

| Code                | Label                  | Sent when                                                                     |
| ------------------- | ---------------------- | ----------------------------------------------------------------------------- |
| `file-opened`       | ouvertures de fichiers | You open an image or video (one event per Open, whatever the number of files) |
| `reminder-started`  | rappels activés        | Reminder mode starts running, including after a pause                         |
| `reminder-done`     | rappels terminés       | You choose Done on a reminder                                                 |
| `slideshow-started` | diaporamas lancés      | You turn the slideshow on                                                     |

Turn off **Share anonymous usage statistics** in Settings to stop sending.

## Platforms

- macOS: supported (development and bundled app).
- Windows: supported (development and NSIS installer).
- Linux: dev-only; no packaged binary yet (build/run locally).
