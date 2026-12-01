use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::view::View;

use crate::http::controllers::dashboard;
use crate::models::User;
use crate::services::journal::{self, EntryDraft, MOODS};
use crate::services::markdown;

#[laravel::query]
pub(crate) struct CreateEntryQuery {
    pub notebook: Option<i64>,
}

#[laravel::input]
#[validate(anyone)]
pub(crate) struct EntryForm {
    #[validate(required, max_length(180))]
    title: String,
    #[validate(required, max_length(50000))]
    body: String,
    #[serde(default)]
    #[validate(max_length(20))]
    entry_date: Option<String>,
    #[serde(default)]
    notebook_id: Option<String>,
    #[serde(default)]
    #[validate(max_length(120))]
    location: Option<String>,
    #[serde(default)]
    #[validate(max_length(32))]
    mood: Option<String>,
    #[serde(default)]
    #[validate(max_length(240))]
    tags: Option<String>,
    #[serde(default)]
    is_pinned: bool,
}

impl From<EntryForm> for EntryDraft {
    fn from(form: EntryForm) -> Self {
        let notebook_id = form
            .notebook_id
            .as_deref()
            .and_then(|s| s.trim().parse::<i64>().ok())
            .filter(|&id| id > 0);

        Self {
            notebook_id,
            title: form.title,
            body: form.body,
            entry_date: journal::normalize_entry_date(form.entry_date.as_deref()),
            location: form.location,
            mood: form.mood,
            tags: form.tags,
            is_pinned: form.is_pinned,
        }
    }
}

pub async fn create(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<CreateEntryQuery>,
) -> laravel::Result<View> {
    let notebooks = journal::list_notebooks_with_counts(user.id).await?;
    let selected_notebook_id = query
        .notebook
        .filter(|id| notebooks.iter().any(|nb| nb.id == *id));
    let today = journal::today_iso();

    Ok(view(
        "entries.create",
        data! {
            user,
            notebooks,
            selected_notebook_id,
            today,
            moods => MOODS,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<EntryForm>,
) -> laravel::Result<Redirect> {
    let entry = journal::create_entry(user.id, form.into()).await?;

    Ok(Redirect::route(show, entry.id).with("flash_key", "flash.entry_created"))
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params(entry_id): Params<i64>,
) -> laravel::Result<View> {
    let entry = journal::find_user_entry(user.id, entry_id).await?;
    let notebook = match entry.notebook_id {
        Some(nb_id) => journal::find_user_notebook(user.id, nb_id).await.ok(),
        None => None,
    };
    let (older_entry, newer_entry) = journal::adjacent_entries(user.id, entry.id).await?;
    let tags = journal::parse_tags(entry.tags.as_deref());
    let words = journal::word_count(&entry.body);
    let reading_minutes = journal::reading_minutes(words);
    let rendered = markdown::render(&entry.body);

    Ok(view(
        "entries.show",
        data! {
            user,
            entry,
            notebook,
            tags,
            words,
            reading_minutes,
            older_entry,
            newer_entry,
        },
    )
    .with_html("body_html", rendered))
}

pub async fn edit(
    Authenticated(user): Authenticated<User>,
    Params(entry_id): Params<i64>,
) -> laravel::Result<View> {
    let entry = journal::find_user_entry(user.id, entry_id).await?;
    let notebooks = journal::list_notebooks_with_counts(user.id).await?;

    Ok(view(
        "entries.edit",
        data! {
            user,
            entry,
            notebooks,
            moods => MOODS,
        },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(entry_id): Params<i64>,
    Valid(form): Valid<EntryForm>,
) -> laravel::Result<Redirect> {
    let entry = journal::update_entry(user.id, entry_id, form.into()).await?;

    Ok(Redirect::route(show, entry.id).with("flash_key", "flash.entry_updated"))
}

pub async fn toggle_pin(
    Authenticated(user): Authenticated<User>,
    Params(entry_id): Params<i64>,
) -> laravel::Result<Redirect> {
    let pinned = journal::toggle_pin(user.id, entry_id).await?;
    let key = if pinned {
        "flash.entry_pinned"
    } else {
        "flash.entry_unpinned"
    };

    Ok(Redirect::back().with("flash_key", key))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(entry_id): Params<i64>,
) -> laravel::Result<Redirect> {
    journal::delete_entry(user.id, entry_id).await?;

    Ok(Redirect::route(dashboard::show, ()).with("flash_key", "flash.entry_deleted"))
}
