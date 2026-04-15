## ADDED Requirements

### Requirement: Grid cards show reading progress bar
Each grid card SHALL display a thin horizontal progress bar at the bottom of the cover area when the book has a `ReadingProgress` value. The bar SHALL be proportional to `progress_percent` (0.0–100.0). Books with no progress SHALL show no bar.

#### Scenario: Progress bar reflects percentage
- **WHEN** a book has `progress.progress_percent = 62.0`
- **THEN** the progress bar on its grid card is filled to approximately 62% of the card width

#### Scenario: No progress bar for unstarted books
- **WHEN** a book has `progress: None`
- **THEN** no progress bar is rendered on the card

### Requirement: List rows show inline progress bar
Each list row SHALL display an inline progress bar next to the status badge when the book has a `ReadingProgress` value. The bar SHALL show the percentage numerically alongside the visual bar (e.g., "62%").

#### Scenario: List row shows progress bar and percentage
- **WHEN** a book has reading progress and List view is active
- **THEN** the row displays a progress bar and the numeric percentage

#### Scenario: List row shows nothing for unstarted books
- **WHEN** a book has no reading progress and List view is active
- **THEN** no progress bar or percentage is rendered in the row
