//! Notebook use cases: seeding, listing with counts, and ownership-checked CRUD.

use std::collections::HashMap;

use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{JournalEntry, Notebook};

use super::normalize::{clean_optional, normalize_accent};
use super::types::{NotebookDraft, NotebookSummary};

/// Seeds three starter notebooks when a new user registers.
pub async fn seed_starter_notebooks(user_id: i64) -> laravel::Result<()> {
    let starters = [
        (
            "Belajar",
            "Catatan proses belajar, eksperimen, dan konsep baru.",
            "forest",
        ),
        (
            "Traveling",
            "Jejak perjalanan, tempat singgah, dan detail kota.",
            "terracotta",
        ),
        (
            "Refleksi",
            "Pikiran harian, evaluasi mingguan, dan ide lepas.",
            "ochre",
        ),
    ];

    for (name, description, accent) in starters {
        create!(Notebook {
            user_id,
            name,
            description: Some(description),
            accent,
        })
        .await?;
    }

    Ok(())
}

/// Lists all notebooks belonging to `user_id` along with how many entries each holds.
pub async fn list_notebooks_with_counts(user_id: i64) -> laravel::Result<Vec<NotebookSummary>> {
    let notebooks = Notebook::query()
        .filter(Notebook::user_id.eq(user_id))
        .order_by(Notebook::name.asc())
        .get()
        .await?;

    let entries = JournalEntry::query()
        .filter(JournalEntry::user_id.eq(user_id))
        .get()
        .await?;

    let mut counts: HashMap<i64, usize> = HashMap::new();
    for entry in &entries {
        if let Some(nb_id) = entry.notebook_id {
            *counts.entry(nb_id).or_insert(0) += 1;
        }
    }

    Ok(notebooks
        .into_iter()
        .map(|nb| NotebookSummary {
            entry_count: counts.get(&nb.id).copied().unwrap_or(0),
            id: nb.id,
            name: nb.name,
            description: nb.description,
            accent: nb.accent,
        })
        .collect())
}

/// Finds a notebook owned by `user_id`, aborting with 404 otherwise.
pub async fn find_user_notebook(user_id: i64, notebook_id: i64) -> laravel::Result<Notebook> {
    Notebook::query()
        .filter(Notebook::id.eq(notebook_id))
        .filter(Notebook::user_id.eq(user_id))
        .first()
        .await?
        .or_abort(404)
}

/// Creates a new notebook for `user_id`.
pub async fn create_notebook(user_id: i64, draft: NotebookDraft) -> laravel::Result<Notebook> {
    let accent = normalize_accent(Some(&draft.accent));
    let description = clean_optional(draft.description.as_deref());

    let notebook = create!(Notebook {
        user_id,
        name: draft.name.trim(),
        description,
        accent,
    })
    .await?;

    Ok(notebook)
}

/// Updates a notebook owned by `user_id`.
pub async fn update_notebook(
    user_id: i64,
    notebook_id: i64,
    draft: NotebookDraft,
) -> laravel::Result<Notebook> {
    let mut notebook = find_user_notebook(user_id, notebook_id).await?;
    let accent = normalize_accent(Some(&draft.accent));
    let description = clean_optional(draft.description.as_deref());

    update!(notebook {
        name: draft.name.trim(),
        description,
        accent,
    })
    .await?;

    Ok(notebook)
}

/// Deletes a notebook owned by `user_id` (entries remain intact with `notebook_id = NULL`).
pub async fn delete_notebook(user_id: i64, notebook_id: i64) -> laravel::Result<()> {
    let notebook = find_user_notebook(user_id, notebook_id).await?;
    notebook.delete().await?;
    Ok(())
}
