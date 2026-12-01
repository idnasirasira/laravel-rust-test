//! Entry use cases: timeline workspace, reading navigation, and ownership-checked CRUD.

use std::collections::{BTreeSet, HashMap};

use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{JournalEntry, Notebook};
use crate::services::markdown;

use super::normalize::{
    clean_optional, normalize_entry_date, normalize_mood, normalize_tags, parse_tags,
    reading_minutes, split_date, word_count,
};
use super::types::{
    EntryCard, EntryDraft, EntryFilters, EntryLink, JournalStats, NotebookSummary, WorkspaceData,
};

/// Finds a journal entry owned by `user_id`, aborting with 404 otherwise.
pub async fn find_user_entry(user_id: i64, entry_id: i64) -> laravel::Result<JournalEntry> {
    JournalEntry::query()
        .filter(JournalEntry::id.eq(entry_id))
        .filter(JournalEntry::user_id.eq(user_id))
        .first()
        .await?
        .or_abort(404)
}

/// Verifies an optional `notebook_id` belongs to `user_id`; returns `None` if absent or invalid.
async fn verify_notebook_id(
    user_id: i64,
    notebook_id: Option<i64>,
) -> laravel::Result<Option<i64>> {
    let Some(id) = notebook_id.filter(|&id| id > 0) else {
        return Ok(None);
    };
    let found = Notebook::query()
        .filter(Notebook::id.eq(id))
        .filter(Notebook::user_id.eq(user_id))
        .first()
        .await?;
    Ok(found.map(|nb| nb.id))
}

/// Returns the adjacent older (`prev`) and newer (`next`) entries for reading navigation.
pub async fn adjacent_entries(
    user_id: i64,
    current_id: i64,
) -> laravel::Result<(Option<EntryLink>, Option<EntryLink>)> {
    let ordered = JournalEntry::query()
        .filter(JournalEntry::user_id.eq(user_id))
        .order_by(JournalEntry::entry_date.desc())
        .order_by(JournalEntry::id.desc())
        .get()
        .await?;

    let Some(pos) = ordered.iter().position(|e| e.id == current_id) else {
        return Ok((None, None));
    };

    let newer = pos
        .checked_sub(1)
        .and_then(|idx| ordered.get(idx))
        .map(|e| EntryLink {
            id: e.id,
            title: e.title.clone(),
            entry_date: e.entry_date.clone(),
        });
    let older = ordered.get(pos + 1).map(|e| EntryLink {
        id: e.id,
        title: e.title.clone(),
        entry_date: e.entry_date.clone(),
    });

    Ok((older, newer))
}

/// Creates a new journal entry for `user_id`.
pub async fn create_entry(user_id: i64, draft: EntryDraft) -> laravel::Result<JournalEntry> {
    let notebook_id = verify_notebook_id(user_id, draft.notebook_id).await?;
    let entry_date = normalize_entry_date(Some(&draft.entry_date));
    let location = clean_optional(draft.location.as_deref());
    let mood = normalize_mood(draft.mood.as_deref());
    let tags = normalize_tags(draft.tags.as_deref());

    let entry = create!(JournalEntry {
        user_id,
        notebook_id,
        title: draft.title.trim(),
        body: draft.body.trim(),
        entry_date,
        location,
        mood,
        tags,
        is_pinned: draft.is_pinned,
    })
    .await?;

    Ok(entry)
}

/// Updates an existing journal entry owned by `user_id`.
pub async fn update_entry(
    user_id: i64,
    entry_id: i64,
    draft: EntryDraft,
) -> laravel::Result<JournalEntry> {
    let mut entry = find_user_entry(user_id, entry_id).await?;
    let notebook_id = verify_notebook_id(user_id, draft.notebook_id).await?;
    let entry_date = normalize_entry_date(Some(&draft.entry_date));
    let location = clean_optional(draft.location.as_deref());
    let mood = normalize_mood(draft.mood.as_deref());
    let tags = normalize_tags(draft.tags.as_deref());

    update!(entry {
        notebook_id,
        title: draft.title.trim(),
        body: draft.body.trim(),
        entry_date,
        location,
        mood,
        tags,
        is_pinned: draft.is_pinned,
    })
    .await?;

    Ok(entry)
}

/// Toggles the pinned status of an entry owned by `user_id`.
pub async fn toggle_pin(user_id: i64, entry_id: i64) -> laravel::Result<bool> {
    let mut entry = find_user_entry(user_id, entry_id).await?;
    let next = !entry.is_pinned;
    update!(entry { is_pinned: next }).await?;
    Ok(next)
}

/// Deletes an entry owned by `user_id`.
pub async fn delete_entry(user_id: i64, entry_id: i64) -> laravel::Result<()> {
    let entry = find_user_entry(user_id, entry_id).await?;
    entry.delete().await?;
    Ok(())
}

/// Fetches a user's entries, computes overall stats, and applies active filters.
pub async fn workspace_data(
    user_id: i64,
    filters: &EntryFilters,
) -> laravel::Result<WorkspaceData> {
    let notebooks = Notebook::query()
        .filter(Notebook::user_id.eq(user_id))
        .order_by(Notebook::name.asc())
        .get()
        .await?;

    let all_entries = JournalEntry::query()
        .filter(JournalEntry::user_id.eq(user_id))
        .order_by(JournalEntry::is_pinned.desc())
        .order_by(JournalEntry::entry_date.desc())
        .order_by(JournalEntry::id.desc())
        .get()
        .await?;

    let notebook_map: HashMap<i64, &Notebook> = notebooks.iter().map(|nb| (nb.id, nb)).collect();

    let mut notebook_counts: HashMap<i64, usize> = HashMap::new();
    let mut unique_days = BTreeSet::new();
    let mut all_tags = BTreeSet::new();
    let mut total_words = 0usize;
    let mut pinned_count = 0usize;

    for entry in &all_entries {
        if let Some(nb_id) = entry.notebook_id {
            *notebook_counts.entry(nb_id).or_insert(0) += 1;
        }
        unique_days.insert(entry.entry_date.clone());
        total_words += word_count(&entry.body);
        if entry.is_pinned {
            pinned_count += 1;
        }
        for tag in parse_tags(entry.tags.as_deref()) {
            all_tags.insert(tag);
        }
    }

    let stats = JournalStats {
        total_entries: all_entries.len(),
        total_words,
        unique_days: unique_days.len(),
        pinned_count,
        notebook_count: notebooks.len(),
    };

    let needle = filters.q.trim().to_ascii_lowercase();
    let tag_filter = filters
        .tag
        .as_deref()
        .map(|t| t.trim().trim_start_matches('#').to_ascii_lowercase())
        .filter(|t| !t.is_empty());

    let filtered_cards: Vec<EntryCard> = all_entries
        .iter()
        .filter(|entry| {
            if let Some(nb_id) = filters.notebook_id
                && entry.notebook_id != Some(nb_id)
            {
                return false;
            }
            if let Some(mood) = filters.mood.as_deref()
                && entry.mood.as_deref() != Some(mood)
            {
                return false;
            }
            if filters.pinned_only && !entry.is_pinned {
                return false;
            }
            if let Some(ref target_tag) = tag_filter {
                let tags = parse_tags(entry.tags.as_deref());
                if !tags.iter().any(|t| t == target_tag) {
                    return false;
                }
            }
            if !needle.is_empty() {
                let in_title = entry.title.to_ascii_lowercase().contains(&needle);
                let in_body = entry.body.to_ascii_lowercase().contains(&needle);
                let in_loc = entry
                    .location
                    .as_deref()
                    .is_some_and(|l| l.to_ascii_lowercase().contains(&needle));
                let in_tags = entry
                    .tags
                    .as_deref()
                    .is_some_and(|t| t.to_ascii_lowercase().contains(&needle));
                if !(in_title || in_body || in_loc || in_tags) {
                    return false;
                }
            }
            true
        })
        .map(|entry| to_entry_card(entry, &notebook_map))
        .collect();

    let notebook_summaries = notebooks
        .iter()
        .map(|nb| NotebookSummary {
            id: nb.id,
            name: nb.name.clone(),
            description: nb.description.clone(),
            accent: nb.accent.clone(),
            entry_count: notebook_counts.get(&nb.id).copied().unwrap_or(0),
        })
        .collect();

    let popular_tags = all_tags.into_iter().take(12).collect();

    Ok(WorkspaceData {
        entries: filtered_cards,
        notebooks: notebook_summaries,
        stats,
        popular_tags,
    })
}

fn to_entry_card(entry: &JournalEntry, notebooks: &HashMap<i64, &Notebook>) -> EntryCard {
    let words = word_count(&entry.body);
    let (date_day, date_month, date_year) = split_date(&entry.entry_date);
    let notebook = entry.notebook_id.and_then(|id| notebooks.get(&id).copied());

    EntryCard {
        id: entry.id,
        title: entry.title.clone(),
        excerpt: markdown::plain_excerpt(&entry.body, 190),
        entry_date: entry.entry_date.clone(),
        date_day,
        date_month,
        date_year,
        location: entry.location.clone(),
        mood: entry.mood.clone(),
        tags: parse_tags(entry.tags.as_deref()),
        is_pinned: entry.is_pinned,
        word_count: words,
        reading_minutes: reading_minutes(words),
        notebook_id: notebook.map(|n| n.id),
        notebook_name: notebook.map(|n| n.name.clone()),
        notebook_accent: notebook.map(|n| n.accent.clone()),
    }
}
