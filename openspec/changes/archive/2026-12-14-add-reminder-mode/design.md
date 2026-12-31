## Context

Float is a Tauri v2 always-on-top viewer. Settings persist in `settings.json` (serde defaults). Selections are per window label.

## Decisions

- **Dedicated `reminder` window.** Created lazily (hidden, undecorated, always on top, not in the taskbar) and reused. It is not a viewer window: menu navigation, click-through, opacity and size persistence ignore it. It renders `index.html`; the page switches to a chrome-less presentation when its label is `reminder`.
- **Scheduler in Rust.** One tokio task: sleep the interval, then present the next item, forever. Any reminder setting change, "Next Reminder Now" or Reset Cache aborts and respawns it, so the interval restarts from the latest change or manual show. A separate hide task closes the window after the display duration; a click or Esc dismisses earlier.
- **Interval counts between reminder starts.** Display duration is clamped below the interval.
- **No focus theft (macOS).** The window is ordered front with `orderFrontRegardless` on the main thread, which never makes it key or activates the app. After a click dismissal, if no other Float window is visible, the app is hidden so focus returns to the previous app; the next reminder un-hides it without activation.
- **Order.** Natural sort on file names (digit runs compared as numbers, case-insensitive). The persisted `reminder_next_index` is taken modulo the current file count; changing the folder resets it to 0.
- **Startup.** When Reminder mode is on with a valid folder, the main viewer starts hidden and, on macOS, the app hides itself so the launch does not keep keyboard focus. Clicking the Dock icon with no visible window shows the viewer again.
- **Videos.** `<video autoplay loop muted playsinline>` replaces `<img>` for video extensions; sources come from the asset protocol (CSP gains `media-src`). Hidden reminder windows clear their media source so a 24 MB GIF does not animate all day in the background.

## Defaults (agent's choice, editable in Settings)

Interval 30 min (1–240), display 60 s (5–600), mode off until a folder is chosen.
