# reminder-mode (Change Delta)

## ADDED Requirements

### Requirement: Periodic reminder from a folder

The application MUST, when Reminder mode is on and a folder is set, show one media file from that folder every configured interval, in natural filename order, wrapping to the first file after the last.

#### Scenario: Files play in natural order

- **GIVEN** the folder contains `jifa_1.gif`, `jifa_2.gif` … `jifa_13.gif`
- **WHEN** reminders fire one after another
- **THEN** they show `jifa_1`, `jifa_2`, … `jifa_13`, then `jifa_1` again

#### Scenario: Interval drives the cadence

- **GIVEN** the interval is 1 minute
- **WHEN** 3 minutes pass with Reminder mode on
- **THEN** exactly 3 reminders have been shown

### Requirement: Reminder window does not steal focus

The reminder window MUST appear above other windows without taking keyboard focus, and MUST hide after the display duration or when the user clicks it or presses Esc in it. Between reminders it MUST stay hidden while the app keeps running.

#### Scenario: Reminder appears while typing elsewhere

- **GIVEN** the user is typing in another application
- **WHEN** a reminder fires
- **THEN** the reminder window is visible on top
- **AND** keystrokes keep going to the other application

#### Scenario: Reminder hides itself

- **GIVEN** a reminder is visible and the display duration is 60 seconds
- **WHEN** 60 seconds pass, or the user clicks the reminder
- **THEN** the reminder window is hidden and the app keeps running

### Requirement: Reminder position survives restart

The application MUST persist the index of the next reminder file and resume from it after a restart. Changing the folder MUST restart from the first file.

#### Scenario: Resume after restart

- **GIVEN** the last reminder shown was `jifa_4.gif`
- **WHEN** the app restarts and the next reminder fires
- **THEN** it shows `jifa_5.gif`

### Requirement: Reminder controls

Settings MUST offer a Reminder tab with folder, interval in minutes (default 30), display duration in seconds (default 60) and an on/off switch. The app menu MUST offer "Next Reminder Now", which shows the next file immediately and restarts the interval, and "Pause Reminders", which turns the mode off and on.

#### Scenario: Show the next exercise now

- **GIVEN** Reminder mode is on
- **WHEN** the user picks "Next Reminder Now"
- **THEN** the next file is shown immediately
- **AND** the following reminder fires one full interval later
