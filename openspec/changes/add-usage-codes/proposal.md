## Why

Launch and daily pings say Float is open, not what people do with it.

## What Changes

- Send one anonymous ping with a fixed code and French label for each of four actions: file opened, reminder mode started, reminder done, slideshow started.
- Say so in Settings, the docs and the site, and show the first-launch notice once more.

## Impact

- Affected specs: usage-stats.
- Affected code: `src-tauri/src/usage.rs`, `src-tauri/src/main.rs`, disclosure texts.
- Server contract: `code` and `label` of `POST /v1/usage` (feedback-loop, `docs/platform.md`, "Usage counting").
