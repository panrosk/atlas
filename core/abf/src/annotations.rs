use serde::{Deserialize, Serialize};

// ============================================================================
// Annotation structs
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Highlight {
    pub id: String,
    /// Path within ABF ZIP, e.g. "content/ch-003.md"
    pub file: String,
    /// Start byte offset within the markdown file
    pub start: usize,
    /// End byte offset within the markdown file
    pub end: usize,
    /// Quoted text snippet
    pub text: String,
    /// RFC3339 creation timestamp
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    pub id: String,
    pub file: String,
    pub start: usize,
    pub end: usize,
    pub text: String,
    pub body: String,
    pub created_at: String,
}

// ============================================================================
// Combined store used by AbfHandle
// ============================================================================

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AnnotationStore {
    pub highlights: Vec<Highlight>,
    pub notes: Vec<Note>,
}
