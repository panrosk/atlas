## ADDED Requirements

### Requirement: PageLayout computes page counts from chapter sizes and viewport
The system SHALL compute the number of pages for each chapter given a `page_size` (chars), where `page_size = content_width × content_height`. A chapter's page count SHALL be `max(1, ceil(byte_size / page_size))`. If `byte_size % page_size == 0` and `byte_size > 0`, the page count SHALL be `byte_size / page_size` (no extra end page needed — the last full page is the end).

#### Scenario: Chapter divides evenly
- **WHEN** a chapter has 100 bytes and page_size is 10
- **THEN** page count is 10

#### Scenario: Chapter does not divide evenly
- **WHEN** a chapter has 96 bytes and page_size is 10
- **THEN** page count is 10 (9 full pages + 1 partial end page)

#### Scenario: Chapter is empty
- **WHEN** a chapter has 0 bytes
- **THEN** page count is 1 (the forced end position)

#### Scenario: Chapter smaller than one page
- **WHEN** a chapter has 6 bytes and page_size is 10
- **THEN** page count is 1

### Requirement: PageLayout maintains a global flat position index
The system SHALL maintain cumulative chapter offsets so that any global position can be resolved to `(chapter_index, local_page_within_chapter)`. The global position for chapter `i`, local page `p` SHALL be `chapter_offsets[i] + p`.

#### Scenario: Position resolves to correct chapter and local page
- **WHEN** chapters have page counts [10, 20, 30, 10] and global position is 42
- **THEN** resolves to chapter 2 (offset 30), local page 12

#### Scenario: First position of a chapter
- **WHEN** global position equals a chapter offset
- **THEN** resolves to local page 0 of that chapter

### Requirement: PageLayout is lazily computed per chapter
The system SHALL only compute the page count for a chapter when that chapter is first accessed. Unvisited chapters SHALL use their byte size divided by page_size as an estimate for total_positions calculation.

#### Scenario: Unvisited chapter contributes estimated page count to total
- **WHEN** a chapter has not been visited and has byte_size 200 with page_size 10
- **THEN** estimated page count is 20 for progress calculation purposes

#### Scenario: Visited chapter uses exact page count
- **WHEN** a chapter has been visited and its exact char count is known
- **THEN** exact page count replaces the estimate

### Requirement: PageLayout rebuilds on viewport change
The system SHALL rebuild the page layout when `content_width` or `content_height` changes. After rebuild, all cached page counts SHALL be invalidated.

#### Scenario: Terminal resize triggers rebuild
- **WHEN** the terminal is resized from 80×24 to 120×40
- **THEN** page_size is recalculated and all chapter page counts are recomputed on next access

#### Scenario: Same viewport does not trigger rebuild
- **WHEN** draw is called with the same width and height as last draw
- **THEN** page layout is not rebuilt
