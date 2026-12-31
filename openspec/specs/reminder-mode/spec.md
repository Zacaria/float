# reminder-mode Specification

## Purpose

Reminder mode shows the next GIF or video from a chosen folder above other windows on a timer, lets the user mark each step done, skipped or hidden, and keeps the main window out of the way while it runs.

## Requirements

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

### Requirement: Wait until done

The application MUST offer a Reminder option "Wait until done", off by default. When it is on, a reminder MUST stay visible until the user chooses Done, Skip or Hide, MUST NOT hide after the display duration, and MUST NOT be dismissed by a click on the media. Only Done and Skip move the sequence to the next file. Hide, Esc or no answer keep the same file for the next reminder.

#### Scenario: Done moves on

- **GIVEN** "Wait until done" is on and `jifa_3.gif` is shown
- **WHEN** the user chooses Done
- **THEN** the reminder hides and the next reminder shows `jifa_4.gif`

#### Scenario: Skip moves on without counting as done

- **GIVEN** "Wait until done" is on and `jifa_3.gif` is shown
- **WHEN** the user chooses Skip
- **THEN** the next reminder shows `jifa_4.gif`
- **AND** the day's skipped count grows by one and the done count does not change

#### Scenario: Unanswered reminder comes back

- **GIVEN** "Wait until done" is on and `jifa_3.gif` is shown
- **WHEN** the user chooses Hide, presses Esc, or does not answer
- **THEN** the next reminder shows `jifa_3.gif` again

### Requirement: Daily done count

The application MUST persist how many reminders were marked Done and Skip on the current local day, show them in the Reminder menu as "Today: N done · M skipped", and reset both counts to zero when the local date changes, including while the app keeps running past midnight.

#### Scenario: Count after three actions

- **GIVEN** the counts are zero
- **WHEN** the user chooses Done, Skip, then Done
- **THEN** the Reminder menu shows "Today: 2 done · 1 skipped"

#### Scenario: Reset at midnight

- **GIVEN** the menu shows "Today: 2 done · 1 skipped"
- **WHEN** the local date changes
- **THEN** the menu shows "Today: 0 done · 0 skipped"

### Requirement: Reminder mode hides the viewers

While Reminder mode is on and its folder has files, the application MUST keep its viewer windows hidden so that the reminder is the only media window on screen. Turning Reminder mode on from Settings, from the menu or at launch MUST hide every viewer window. Turning it off MUST show the viewers again, creating one if none exists. Opening a file or clicking the Dock icon MUST show a viewer without stopping reminders.

#### Scenario: Turning reminders on from Settings

- **GIVEN** a viewer window shows an image and a reminder folder is set
- **WHEN** the user turns Reminder mode on in Settings and a reminder fires
- **THEN** the reminder window is the only Float media window visible

#### Scenario: Opening a file during reminders

- **GIVEN** Reminder mode is on and the viewers are hidden
- **WHEN** the user picks File › Open… and chooses an image
- **THEN** a viewer window shows that image
- **AND** reminders keep firing

#### Scenario: Turning reminders off

- **GIVEN** Reminder mode is on and the viewers are hidden
- **WHEN** the user turns Reminder mode off or picks Pause Reminders
- **THEN** the viewer windows are visible again
