## ADDED Requirements

### Requirement: Reader navigates by page not chapter
The system SHALL advance and retreat one page at a time. A single next/prev action SHALL move the global position by exactly 1. Crossing a chapter boundary SHALL be transparent to the user.

#### Scenario: Next page within chapter
- **WHEN** user presses next and current position is not the last page of a chapter
- **THEN** global position increments by 1 and content slice advances by page_size chars

#### Scenario: Next page crosses chapter boundary
- **WHEN** user presses next and current position is the last page of chapter N
- **THEN** global position increments by 1 and chapter N+1 page 0 is shown

#### Scenario: Next page at end of book
- **WHEN** user presses next and current position is the last position in the book
- **THEN** global position does not change

#### Scenario: Prev page at start of book
- **WHEN** user presses prev and current position is 0
- **THEN** global position does not change

### Requirement: Page content is a char-range slice of the chapter
The system SHALL render `chapter_content[char_start..char_end]` where `char_start = local_page × page_size` and `char_end = min(char_start + page_size, chapter_len)`. Content SHALL be shown top-aligned; if fewer than page_size chars remain, the rest of the viewport SHALL be blank.

#### Scenario: Full page
- **WHEN** char_start=0, page_size=100, chapter_len=300
- **THEN** renders chars 0..100

#### Scenario: Partial end page
- **WHEN** char_start=90, page_size=10, chapter_len=96
- **THEN** renders chars 90..96 (6 chars), remainder of viewport is blank

### Requirement: Progress is expressed as position percentage
The system SHALL compute progress as `current_position / total_positions` in `[0.0, 1.0]`. `total_positions` is the sum of all chapter page counts (exact for visited chapters, estimated for unvisited).

#### Scenario: Progress at book start
- **WHEN** current_position is 0 and total_positions is 70
- **THEN** progress is 0.0

#### Scenario: Progress mid-book
- **WHEN** current_position is 42 and total_positions is 70
- **THEN** progress is approximately 0.6 (60%)

#### Scenario: Progress at book end
- **WHEN** current_position equals total_positions - 1
- **THEN** progress is less than 1.0 (last page, not past the end)

### Requirement: Position remaps to nearest page on viewport resize
The system SHALL, after a viewport resize, remap the current reading position to the page within the same chapter that contains the previously displayed char_offset. The remap SHALL use `new_local_page = floor(char_offset / new_page_size)`.

#### Scenario: Remap after resize
- **WHEN** user is at char_offset=85 in chapter 2, and terminal is resized changing page_size from 10 to 20
- **THEN** new local page = floor(85 / 20) = 4, showing chars 80..100

#### Scenario: Remap clamps to last page
- **WHEN** after resize the computed local page exceeds the chapter's new page count
- **THEN** position is clamped to the last page of the chapter

### Requirement: Reading position persists as (chapter_index, char_offset)
The system SHALL save the current position to the ABF session as `chapter_index` and `char_offset = local_page × page_size`. On restore, the system SHALL remap the saved char_offset to the nearest page using the current viewport.

#### Scenario: Save and restore same viewport
- **WHEN** session is saved at chapter 2, char_offset 80 with page_size 10
- **AND** session is restored with the same page_size
- **THEN** reader opens at chapter 2 local page 8 (char range 80..90)

#### Scenario: Save and restore different viewport
- **WHEN** session is saved at chapter 2, char_offset 80 with page_size 10
- **AND** session is restored with page_size 20
- **THEN** reader opens at chapter 2 local page 4 (char range 80..100)
