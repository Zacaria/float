## Why

Understand whether Float is used without collecting user files or paths.

## What Changes

- Send a minimal anonymous launch and daily usage ping, with a Settings opt-out and first-launch disclosure.
- Preserve the opt-out and random installation identifier when resetting the cache.

## Impact

- Affected specs: usage-stats.
- Affected code: Tauri settings and lifecycle, viewer and settings UI, landing page, release metadata.
