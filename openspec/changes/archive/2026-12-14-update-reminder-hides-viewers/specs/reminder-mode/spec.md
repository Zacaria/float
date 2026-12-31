# reminder-mode (Change Delta)

## ADDED Requirements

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
