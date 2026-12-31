## ADDED Requirements

### Requirement: Action pings

Float SHALL send one `click` ping per counted action, carrying a stable `code` and its fixed French `label`: `file-opened`, `reminder-started`, `reminder-done` or `slideshow-started`. Action pings SHALL follow the same opt-out, minimal payload and fire-and-forget rules as launch pings.

#### Scenario: Reminder done

- **WHEN** the user chooses Done on a reminder with usage statistics enabled
- **THEN** Float sends one ping with code `reminder-done` and label `rappels terminés`

#### Scenario: Automatic changes are not counted

- **WHEN** the slideshow or a reminder shows the next file by itself, or Float restarts with reminders already on
- **THEN** Float sends no action ping

#### Scenario: Opt-out covers actions

- **WHEN** usage statistics are disabled in Settings
- **THEN** no action sends a ping

## MODIFIED Requirements

### Requirement: Anonymous usage pings

Float SHALL send minimal usage statistics at launch, at most once per 24 hours while running, and on counted actions, unless disabled in Settings. Pings SHALL be fire-and-forget with no retries.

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
