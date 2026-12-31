# fit-window (Change Delta)

## MODIFIED Requirements

### Requirement: Manual fit window action

The application MUST provide a manual Fit action (button/menu/shortcut) that adjusts the current window based on the displayed image’s aspect ratio without relying on persisted settings.

#### Scenario: Manual fit adjusts by current window size

- Given an image is displayed
- And the user triggers the Fit action
- Then the window keeps its larger dimension unchanged (width or height, whichever is greater)
- And the other dimension is reduced to match the image’s aspect ratio without upscaling
- And neither dimension increases beyond its size before the fit action runs

#### Scenario: Auto-fit toggle removed

- Given the user selects a new image
- Then the window does not auto-fit based on a stored toggle
- And the user can invoke the manual Fit action to resize as needed

#### Scenario: Settings and menu do not expose auto-fit

- Given the user opens the Settings surface or the View menu
- When they inspect fit-related controls
- Then only the manual Fit action is available
- And no persisted auto-fit toggle is shown
