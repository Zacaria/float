# always-on-top Specification

## Purpose

TBD - created by archiving change create-macos-keep-on-top-app. Update Purpose after archive.

## Requirements

### Requirement: Window stays always on top

The application window MUST remain above other application windows while it is open on macOS and Windows.

#### Scenario: Always-on-top on macOS

- Given the app creates its main window on macOS
- When the window appears
- Then the window is configured as always-on-top by default

#### Scenario: Always-on-top on Windows

- Given the app creates its main window on Windows
- When the window appears
- Then the window is configured as always-on-top by default

#### Scenario: Always-on-top persists

- Given the window is configured as always-on-top
- When the user switches focus to other applications
- Then the app window remains visible above other windows until closed
