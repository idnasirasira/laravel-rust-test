//! Shared value sets and DTOs for the journal domain.

use serde::Serialize;

/// Archival ink accents available for notebooks.
pub const ACCENTS: &[&str] = &["forest", "terracotta", "ochre", "indigo", "plum", "stone"];

/// Quiet mood states available for entries.
pub const MOODS: &[&str] = &[
    "calm", "focused", "inspired", "curious", "grateful", "tired",
];

/// Filters applied to the journal timeline.
#[derive(Debug, Default, Clone)]
pub struct EntryFilters {
    pub q: String,
    pub notebook_id: Option<i64>,
    pub mood: Option<String>,
    pub tag: Option<String>,
    pub pinned_only: bool,
}

impl EntryFilters {
    pub fn is_active(&self) -> bool {
        !self.q.is_empty()
            || self.notebook_id.is_some()
            || self.mood.is_some()
            || self.tag.is_some()
            || self.pinned_only
    }
}

/// Data to create a journal entry.
pub struct EntryDraft {
    pub notebook_id: Option<i64>,
    pub title: String,
    pub body: String,
    pub entry_date: String,
    pub location: Option<String>,
    pub mood: Option<String>,
    pub tags: Option<String>,
    pub is_pinned: bool,
}

/// Data to create or rename a notebook.
pub struct NotebookDraft {
    pub name: String,
    pub description: Option<String>,
    pub accent: String,
}

/// Notebook with its entry count for sidebars and the notebooks archive.
#[derive(Debug, Clone, Serialize)]
pub struct NotebookSummary {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub accent: String,
    pub entry_count: usize,
}

/// Enriched journal entry card for the timeline view.
#[derive(Debug, Clone, Serialize)]
pub struct EntryCard {
    pub id: i64,
    pub title: String,
    pub excerpt: String,
    pub entry_date: String,
    pub date_day: String,
    pub date_month: String,
    pub date_year: String,
    pub location: Option<String>,
    pub mood: Option<String>,
    pub tags: Vec<String>,
    pub is_pinned: bool,
    pub word_count: usize,
    pub reading_minutes: usize,
    pub notebook_id: Option<i64>,
    pub notebook_name: Option<String>,
    pub notebook_accent: Option<String>,
}

/// Minimal link to a previous or next entry in chronological reading order.
#[derive(Debug, Clone, Serialize)]
pub struct EntryLink {
    pub id: i64,
    pub title: String,
    pub entry_date: String,
}

/// Everything the dashboard timeline needs, computed in a single pass.
pub struct WorkspaceData {
    pub entries: Vec<EntryCard>,
    pub notebooks: Vec<NotebookSummary>,
    pub stats: JournalStats,
    pub popular_tags: Vec<String>,
}

/// High-level ledger figures for a user's journal.
#[derive(Debug, Clone, Default, Serialize)]
pub struct JournalStats {
    pub total_entries: usize,
    pub total_words: usize,
    pub unique_days: usize,
    pub pinned_count: usize,
    pub notebook_count: usize,
}
