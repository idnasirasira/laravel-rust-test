use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::view::View;

use crate::models::User;
use crate::services::journal::{self, EntryFilters, MOODS, WorkspaceData};

#[laravel::query]
pub(crate) struct DashboardQuery {
    #[default]
    pub q: String,
    pub notebook: Option<i64>,
    pub mood: Option<String>,
    pub tag: Option<String>,
    #[default]
    pub pinned: bool,
}

#[laravel::auth::page(home)]
pub async fn show(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<DashboardQuery>,
) -> laravel::Result<View> {
    let filters = EntryFilters {
        q: query.q.trim().to_owned(),
        notebook_id: query.notebook.filter(|&id| id > 0),
        mood: journal::normalize_mood(query.mood.as_deref()),
        tag: journal::clean_optional(query.tag.as_deref()),
        pinned_only: query.pinned,
    };

    let WorkspaceData {
        entries,
        notebooks,
        stats,
        popular_tags,
    } = journal::workspace_data(user.id, &filters).await?;

    let active_notebook = filters
        .notebook_id
        .and_then(|id| notebooks.iter().find(|nb| nb.id == id).cloned());
    let has_filters = filters.is_active();
    let filter_q = filters.q;
    let filter_notebook = filters.notebook_id;
    let filter_mood = filters.mood;
    let filter_tag = filters.tag;
    let filter_pinned = filters.pinned_only;
    let today = journal::today_iso();

    Ok(view(
        "dashboard",
        data! {
            user,
            entries,
            notebooks,
            stats,
            popular_tags,
            active_notebook,
            has_filters,
            filter_q,
            filter_notebook,
            filter_mood,
            filter_tag,
            filter_pinned,
            moods => MOODS,
            today,
        },
    ))
}
