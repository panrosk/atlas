## ADDED Requirements

### Requirement: Extract text from digital PDFs

The system SHALL extract text content from well-formed digital PDFs that contain embedded text.

#### Scenario: Text extraction from digital PDF
- **WHEN** a digital PDF with embedded text is provided
- **THEN** the system extracts all text content from the PDF

#### Scenario: Page-by-page extraction
- **WHEN** a multi-page PDF is processed
- **THEN** text is extracted from each page in order

### Requirement: Detect headings from font metadata

The system SHALL analyze font sizes to detect document headings and convert them to appropriate Markdown heading levels.

#### Scenario: H1 heading detection
- **WHEN** text has font size 1.5x or larger than the base font size
- **THEN** the text is converted to an H1 heading (`# `)

#### Scenario: H2 heading detection
- **WHEN** text has font size 1.3x the base font size
- **THEN** the text is converted to an H2 heading (`## `)

#### Scenario: H3 heading detection
- **WHEN** text has font size 1.1x the base font size
- **THEN** the text is converted to an H3 heading (`### `)

#### Scenario: Regular paragraph text
- **WHEN** text has font size equal to or smaller than the base font size
- **THEN** the text is formatted as a regular paragraph

### Requirement: Auto-detect OCR necessity

The system SHALL determine if OCR is needed based on text density analysis.

#### Scenario: Sufficient text density
- **WHEN** extracted text density is greater than 100 characters per page
- **THEN** the system uses text extraction without OCR

#### Scenario: Insufficient text density triggers OCR
- **WHEN** extracted text density is less than or equal to 100 characters per page
- **AND** OCR feature is enabled
- **THEN** the system falls back to OCR extraction

#### Scenario: Insufficient text density without OCR
- **WHEN** extracted text density is less than or equal to 100 characters per page
- **AND** OCR feature is not enabled
- **THEN** the system proceeds with text extraction and logs a warning

### Requirement: Configurable text density threshold

The system SHALL allow configuration of the text density threshold used for OCR detection.

#### Scenario: Custom threshold
- **WHEN** `PdfOptions::text_density_threshold` is set to a custom value
- **THEN** that value is used instead of the default 100 characters per page
