# reminder-mode (Change Delta)

## ADDED Requirements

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
