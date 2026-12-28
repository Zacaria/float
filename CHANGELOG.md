# Changelog

All notable changes to this project will be documented here. Release automation is powered by `release-plz`.

## Unreleased

- Anonymous usage stats now count four actions: files opened, reminders turned on, reminders done and slideshows started. The first-launch notice shows once more to say so; the Settings opt-out still stops everything.

## 0.4.1 - 2026-12-16

- Fix a crash on Retina Macs when "Lock aspect ratio on resize" is on and another app or a script resizes the window: the ratio correction no longer grows the window until macOS aborts.

## 0.4.0 - 2026-12-14

- New "Wait until done" reminder option: the reminder stays until you choose Done, Skip or Hide, and shows today's count ("Today: N done · M skipped").
- Turning Reminder mode on hides the main window so only the reminder stays on screen; turning it off brings the window back.

## 0.3.0 - 2026-12-13

- Reminder mode shows the next GIF or video from a chosen folder every X minutes above other windows, then hides it.
- Video playback supports mp4, mov, m4v, and webm.
- Anonymous usage stats with a Settings opt-out; no file names or paths are sent.

## 0.2.3 - 2026-09-14

- Ship the approved layered-panes artwork across macOS/Windows apps, disk image, installer, and uninstaller.
- Accept the Windows compiler's valid PNG color-plane metadata normalization while still requiring exact icon image bytes.
- Retain real compiled-resource regression evidence; supersede the unpublished v0.2.1 and v0.2.2 attempts without moving their tags.

## 0.2.2 - 2026-09-14

- Deliver the approved layered-panes icon in the macOS app and DMG volume, and the Windows app, installer, and uninstaller.
- Fix release checks on Windows CRLF checkouts and add an isolated cross-platform regression.
- Supersede the unpublished v0.2.1 release attempt without moving its tag; native package checks remain mandatory before publication.

## 0.2.1 - 2026-09-14

- Ship the approved layered-panes icon in macOS DMG and Windows installers, including the legacy macOS bundle.
- Verify final packaged icons and versions before publishing release assets.

## 0.2.0 - 2026-08-05

- Move settings into a dedicated window and keep active images isolated between viewer windows.
- Add native opacity, slideshow timing, looping navigation, and clearer empty and failed-load states.
- Add deterministic macOS window-target verification and broader mocked UI coverage.
- Publish macOS and Windows downloads from a product page centered on keeping references visible.
