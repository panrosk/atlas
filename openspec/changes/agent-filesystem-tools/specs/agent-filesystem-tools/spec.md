## ADDED Requirements

### Requirement: Agent can list directory contents
The system SHALL provide an `ls` agent tool that lists the contents of a given directory path, returning file names, sizes, whether each entry is a file or directory, and last-modified timestamps. Results SHALL be capped at 200 entries; when truncated a `truncated: true` field SHALL be included in the response.

#### Scenario: List a directory with files
- **WHEN** the agent calls `ls` with a valid directory path
- **THEN** the tool returns a JSON array of entries with `name`, `size_bytes`, `is_dir`, `modified` fields

#### Scenario: List a non-existent path
- **WHEN** the agent calls `ls` with a path that does not exist
- **THEN** the tool returns `{ "error": "path does not exist" }`

#### Scenario: List a file path instead of directory
- **WHEN** the agent calls `ls` with a path that points to a file
- **THEN** the tool returns `{ "error": "path is not a directory" }`

#### Scenario: Large directory truncation
- **WHEN** the agent calls `ls` on a directory with more than 200 entries
- **THEN** the tool returns the first 200 entries and includes `"truncated": true` in the response

---

### Requirement: Agent can read text file contents
The system SHALL provide a `read` agent tool that reads the text contents of a file, with optional `offset` (start line, 0-indexed) and `limit` (max lines) parameters. The default limit SHALL be 500 lines. The response SHALL include `total_lines` and `returned_lines` metadata. Binary files SHALL be rejected with an error.

#### Scenario: Read a text file
- **WHEN** the agent calls `read` with a valid text file path
- **THEN** the tool returns `{ "content": "...", "total_lines": N, "returned_lines": M }`

#### Scenario: Read with offset and limit
- **WHEN** the agent calls `read` with `offset: 100` and `limit: 50`
- **THEN** the tool returns lines 100–149 of the file

#### Scenario: Read a non-existent file
- **WHEN** the agent calls `read` with a path that does not exist
- **THEN** the tool returns `{ "error": "file does not exist" }`

#### Scenario: Read a directory path
- **WHEN** the agent calls `read` with a directory path
- **THEN** the tool returns `{ "error": "path is a directory, not a file" }`

---

### Requirement: Agent can find files by glob pattern
The system SHALL provide a `find` agent tool that recursively searches a directory for files matching a glob pattern (e.g. `*.epub`, `*.pdf`). Results SHALL include path and size for each match. Results SHALL be capped at 200 entries with a `truncated` flag when exceeded.

#### Scenario: Find epub files
- **WHEN** the agent calls `find` with path `~/Downloads` and pattern `*.epub`
- **THEN** the tool returns a JSON array of `{ "path": "...", "size_bytes": N }` for each match

#### Scenario: No matches
- **WHEN** the agent calls `find` with a pattern that matches nothing
- **THEN** the tool returns an empty array `[]`

#### Scenario: Invalid base path
- **WHEN** the agent calls `find` with a base path that does not exist
- **THEN** the tool returns `{ "error": "path does not exist" }`

---

### Requirement: Agent can inspect file/directory metadata
The system SHALL provide a `stat` agent tool that returns metadata for a given path: whether it exists, whether it is a file or directory, size in bytes, and last-modified timestamp.

#### Scenario: Stat an existing file
- **WHEN** the agent calls `stat` with a valid file path
- **THEN** the tool returns `{ "exists": true, "is_file": true, "is_dir": false, "size_bytes": N, "modified": "<ISO8601>" }`

#### Scenario: Stat a non-existent path
- **WHEN** the agent calls `stat` with a path that does not exist
- **THEN** the tool returns `{ "exists": false }`

---

### Requirement: Agent can copy files into the atlas books directory
The system SHALL provide a `copy` agent tool that copies a source file into the atlas books directory. The destination SHALL always be the configured atlas books directory — the agent may only specify the source path and optionally a destination filename. The tool SHALL reject any attempt to write outside the books directory. On success it returns the final destination path.

#### Scenario: Copy an epub into books directory
- **WHEN** the agent calls `copy` with a valid source path pointing to a supported book file
- **THEN** the file is copied into the atlas books directory and the tool returns `{ "ok": true, "destination": "<path>" }`

#### Scenario: Destination filename collision
- **WHEN** the agent calls `copy` and a file with the same name already exists in the books directory
- **THEN** the tool returns `{ "error": "file already exists at destination: <path>" }`

#### Scenario: Source file does not exist
- **WHEN** the agent calls `copy` with a source path that does not exist
- **THEN** the tool returns `{ "error": "source file does not exist" }`

#### Scenario: Path traversal attempt
- **WHEN** the destination resolves to a path outside the books directory (e.g. via `../`)
- **THEN** the tool returns `{ "error": "destination must be inside the atlas books directory" }`
