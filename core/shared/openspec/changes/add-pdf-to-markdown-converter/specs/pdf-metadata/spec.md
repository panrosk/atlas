## ADDED Requirements

### Requirement: Extract PDF metadata

The system SHALL extract standard PDF metadata fields from the document.

#### Scenario: Extract all standard metadata
- **WHEN** a PDF contains metadata
- **THEN** the system extracts title, author, subject, creator, and creation date if present

#### Scenario: Handle missing metadata
- **WHEN** a PDF lacks metadata fields
- **THEN** those fields are omitted from the output (not included as null/empty)

### Requirement: Format metadata as YAML frontmatter

The system SHALL format extracted metadata as YAML frontmatter at the beginning of the Markdown output.

#### Scenario: Full frontmatter output
- **WHEN** metadata is extracted and `include_metadata` is true
- **THEN** output begins with YAML frontmatter block

```yaml
---
title: "Document Title"
author: "Author Name"
creation_date: "2024-01-15"
page_count: 42
---
```

#### Scenario: Metadata disabled
- **WHEN** `PdfOptions::include_metadata` is false
- **THEN** no frontmatter is included in output

### Requirement: Include page count in metadata

The system SHALL include the total page count in the metadata.

#### Scenario: Page count extraction
- **WHEN** metadata is extracted
- **THEN** the page count is included in frontmatter

### Requirement: Handle date formatting

The system SHALL format PDF dates in ISO 8601 format (YYYY-MM-DD).

#### Scenario: Valid date formatting
- **WHEN** a PDF creation date is in PDF date format (e.g., "D:20240115120000Z")
- **THEN** it is converted to ISO 8601 format ("2024-01-15")

#### Scenario: Invalid or missing date
- **WHEN** the date field is malformed or missing
- **THEN** the date field is omitted from frontmatter
