# file-selection (Change Delta)

## MODIFIED Requirements

### Requirement: Native file selection accepts only images

The application MUST accept only image files and the supported video files (`mp4`, `mov`, `m4v`, `webm`) during native selection (single or multi-select), rejecting other types.

#### Scenario: Filter to images on selection

- **GIVEN** the app presents the native file dialog
- **WHEN** the user selects files that include unsupported types (for example, PDFs)
- **THEN** only image and supported video files are accepted into the selection
- **AND** if none are chosen, the app reports no valid selection instead of loading unsupported files

#### Scenario: Multi-file navigation respects image-only filter

- **GIVEN** the user selects multiple files in one dialog
- **AND** some are neither images nor supported videos
- **WHEN** the selection is applied
- **THEN** only the image and supported video files are loaded into the selection order for navigation
- **AND** title/auto-fit/aspect behaviors apply only to those valid files
