# display-image (Change Delta)

## ADDED Requirements

### Requirement: Play video files

The application MUST play selected video files (`mp4`, `mov`, `m4v`, `webm`) in the viewer, muted and looping, scaled to fit like images. Animated GIFs keep animating as images.

#### Scenario: Open a video

- **GIVEN** the user selects an `.mp4` file
- **WHEN** the selection completes
- **THEN** the viewer plays it muted in a loop, fitted to the window
