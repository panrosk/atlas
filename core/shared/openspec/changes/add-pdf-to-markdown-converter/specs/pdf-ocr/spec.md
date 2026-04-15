## ADDED Requirements

### Requirement: Render PDF pages to images for OCR

The system SHALL render PDF pages to images using pdfium for OCR processing.

#### Scenario: Render single page
- **WHEN** OCR is needed for a PDF
- **THEN** each page is rendered to an image at sufficient resolution for OCR

#### Scenario: Multi-page rendering
- **WHEN** a multi-page PDF requires OCR
- **THEN** all pages are rendered sequentially for processing

### Requirement: Perform OCR on rendered images

The system SHALL perform OCR on rendered PDF page images using Tesseract.

#### Scenario: English OCR
- **WHEN** OCR language is set to English (default)
- **THEN** Tesseract performs English text recognition

#### Scenario: Multi-language OCR
- **WHEN** `PdfOptions::ocr_language` is set to multiple languages (e.g., "spa+eng")
- **THEN** Tesseract performs OCR with all specified languages

### Requirement: Parse hOCR output for structure

The system SHALL parse hOCR output from Tesseract to extract text with structure information.

#### Scenario: Extract text from hOCR
- **WHEN** Tesseract returns hOCR output
- **THEN** text content is extracted from the hOCR structure

#### Scenario: Infer headings from font size in hOCR
- **WHEN** hOCR contains `x_size` attribute indicating larger font size
- **THEN** the text is converted to an appropriate heading level

#### Scenario: Group words into paragraphs
- **WHEN** hOCR contains words on the same Y coordinate range
- **THEN** words are grouped into paragraphs

### Requirement: Handle low-confidence OCR results

The system SHALL handle OCR results with low confidence scores appropriately.

#### Scenario: High confidence text
- **WHEN** OCR confidence is above 50%
- **THEN** text is included in output normally

#### Scenario: Low confidence warning
- **WHEN** OCR confidence is below 50%
- **THEN** text is included but may be marked for review (optional)

### Requirement: Validate Tesseract installation

The system SHALL validate that Tesseract is installed when OCR is attempted.

#### Scenario: Tesseract installed
- **WHEN** OCR is requested and Tesseract is installed
- **THEN** OCR proceeds normally

#### Scenario: Tesseract not installed
- **WHEN** OCR is requested but Tesseract is not installed
- **THEN** the system returns an error with installation instructions
