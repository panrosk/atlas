use serde::{Deserialize, Serialize};

// ============================================================================
// Reading session structs
// ============================================================================

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReadingSession {
    pub position: Option<ReadingPosition>,
    pub stats: ReadingStats,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReadingPosition {
    /// Path within the ABF ZIP, e.g. "content/ch-005.md"
    pub file: String,
    /// Byte offset within the markdown file (viewport-independent)
    pub char_offset: usize,
    /// Overall progress in [0.0, 1.0]
    pub progress: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReadingStats {
    /// Total seconds spent reading
    pub total_seconds: u64,
    /// Number of reading sessions started
    pub sessions_count: u32,
    /// Last session timestamp (RFC3339)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_read_at: Option<String>,
}

// ============================================================================
// PageLayout engine
// ============================================================================

/// Minimum page size in chars to guard against division by near-zero.
pub const MIN_PAGE_SIZE: usize = 200;

/// Viewport-aware page layout for the entire book.
#[derive(Debug, Clone)]
pub struct PageLayout {
    pub page_size: usize,
    pub content_width: usize,
    chapter_page_counts: Vec<Option<usize>>,
    chapter_offsets: Vec<usize>,
    pub total_positions: usize,
    /// ZIP entry sizes used as a proxy for character counts before exact page boundaries
    /// are computed. These are byte counts, not char counts, and should be treated as
    /// order-of-magnitude estimates only.
    size_estimates: Vec<usize>,
}

impl PageLayout {
    pub fn new(file_sizes: &[(String, usize)], page_size: usize, content_width: usize) -> Self {
        let page_size = page_size.max(1);
        let content_width = content_width.max(1);
        let n = file_sizes.len();
        let size_estimates: Vec<usize> = file_sizes.iter().map(|(_, s)| *s).collect();

        let chapter_page_counts = vec![None; n];

        let mut chapter_offsets = Vec::with_capacity(n);
        let mut running = 0usize;
        for &sz in &size_estimates {
            chapter_offsets.push(running);
            running += estimated_page_count(sz, page_size);
        }
        let total_positions = running;

        Self {
            page_size,
            content_width,
            chapter_page_counts,
            chapter_offsets,
            total_positions,
            size_estimates,
        }
    }

    pub fn resolve(&self, global_pos: usize) -> (usize, usize) {
        let n = self.chapter_offsets.len();
        if n == 0 {
            return (0, 0);
        }
        let ch = match self.chapter_offsets.binary_search(&global_pos) {
            Ok(i) => i,
            Err(i) => i.saturating_sub(1),
        };
        let ch = ch.min(n - 1);
        let local_page = global_pos.saturating_sub(self.chapter_offsets[ch]);
        (ch, local_page)
    }

    pub fn cache_chapter(&mut self, chapter_index: usize, exact_page_count: usize) {
        if chapter_index >= self.chapter_page_counts.len() {
            return;
        }
        self.chapter_page_counts[chapter_index] = Some(exact_page_count.max(1));
    }

    pub fn rebuild_offsets(&mut self) {
        let n = self.chapter_page_counts.len();
        self.chapter_offsets = Vec::with_capacity(n);
        let mut running = 0usize;
        for i in 0..n {
            self.chapter_offsets.push(running);
            running += self.effective_page_count(i);
        }
        self.total_positions = running;
    }

    pub fn global_pos(&self, chapter_index: usize, local_page: usize) -> usize {
        let offset = self
            .chapter_offsets
            .get(chapter_index)
            .copied()
            .unwrap_or(0);
        offset + local_page
    }

    pub fn effective_page_count(&self, chapter_index: usize) -> usize {
        if let Some(Some(exact)) = self.chapter_page_counts.get(chapter_index) {
            return *exact;
        }
        let sz = self.size_estimates.get(chapter_index).copied().unwrap_or(0);
        estimated_page_count(sz, self.page_size)
    }
}

fn estimated_page_count(byte_size: usize, page_size: usize) -> usize {
    if byte_size == 0 {
        return 1;
    }
    let page_size = page_size.max(MIN_PAGE_SIZE);
    let full = byte_size / page_size;
    if byte_size % page_size == 0 {
        full
    } else {
        full + 1
    }
}

// ============================================================================
// Legacy progress computation
// ============================================================================

pub fn compute_progress(
    file_sizes: &[(String, usize)],
    current_file: &str,
    char_offset: usize,
) -> f64 {
    let total_bytes: usize = file_sizes.iter().map(|(_, s)| s).sum();
    if total_bytes == 0 {
        return 0.0;
    }
    let bytes_before: usize = file_sizes
        .iter()
        .take_while(|(name, _)| name != current_file)
        .map(|(_, s)| s)
        .sum();
    let numerator = bytes_before + char_offset;
    (numerator as f64 / total_bytes as f64).clamp(0.0, 1.0)
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ceiling_div_boundaries() {
        // Zero input always returns 1
        assert_eq!(estimated_page_count(0, 500), 1);
        // Exact multiple: 1000/500 = 2 pages
        assert_eq!(estimated_page_count(1000, 500), 2);
        // Exact multiple: 500/500 = 1 page
        assert_eq!(estimated_page_count(500, 500), 1);
        // Non-multiple: ceil(501/500) = 2
        assert_eq!(estimated_page_count(501, 500), 2);
        // page_size below MIN_PAGE_SIZE (200) is clamped: ceil(400/200) = 2
        assert_eq!(estimated_page_count(400, 10), 2);
        // Non-multiple after clamping: ceil(401/200) = 3
        assert_eq!(estimated_page_count(401, 10), 3);
    }
}
