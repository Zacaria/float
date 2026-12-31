# usage-stats Specification

## Purpose

Float sends anonymous launch and usage counts so the maker can see whether the app is used, with a Settings opt-out and no file names or paths.

## Requirements

### Requirement: Anonymous usage pings

Float SHALL send minimal usage statistics at launch and at most once per 24 hours while running, unless disabled in Settings. Pings SHALL be fire-and-forget with no retries.

#### Scenario: Launch ping

- **WHEN** Float starts with usage statistics enabled
- **THEN** it sends a launch event with the random install ID, version, OS and enabled feature names

#### Scenario: Daily ping

- **WHEN** Float is running and at least 24 hours have elapsed since the last ping
- **THEN** it sends a daily event

#### Scenario: Opt-out sends nothing

- **WHEN** usage statistics are disabled in Settings
- **THEN** Float sends no usage pings, including after resetting the cache

#### Scenario: Payload never contains paths

- **WHEN** Float builds a usage ping
- **THEN** it includes no file names, titles, folder names or paths

### Requirement: First-launch notice

Float SHALL disclose usage statistics in the viewer and provide a Settings opt-out.

#### Scenario: First-launch notice

- **WHEN** a viewer opens before the notice has been acknowledged and statistics are enabled
- **THEN** Float shows the notice and records its acknowledgement
