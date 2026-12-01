use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::view::View;

use crate::models::User;
use crate::services::journal::{self, ACCENTS, NotebookDraft};

#[laravel::input]
#[validate(anyone)]
pub(crate) struct NotebookForm {
    #[validate(required, max_length(80))]
    name: String,
    #[serde(default)]
    #[validate(max_length(220))]
    description: Option<String>,
    #[serde(default)]
    #[validate(max_length(32))]
    accent: Option<String>,
}

impl From<NotebookForm> for NotebookDraft {
    fn from(form: NotebookForm) -> Self {
        Self {
            name: form.name,
            description: form.description,
            accent: journal::normalize_accent(form.accent.as_deref()),
        }
    }
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<View> {
    let notebooks = journal::list_notebooks_with_counts(user.id).await?;

    Ok(view(
        "notebooks.index",
        data! {
            user,
            notebooks,
            accents => ACCENTS,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<NotebookForm>,
) -> laravel::Result<Redirect> {
    journal::create_notebook(user.id, form.into()).await?;

    Ok(Redirect::route(index, ()).with("flash_key", "flash.notebook_created"))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(notebook_id): Params<i64>,
    Valid(form): Valid<NotebookForm>,
) -> laravel::Result<Redirect> {
    journal::update_notebook(user.id, notebook_id, form.into()).await?;

    Ok(Redirect::route(index, ()).with("flash_key", "flash.notebook_updated"))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(notebook_id): Params<i64>,
) -> laravel::Result<Redirect> {
    journal::delete_notebook(user.id, notebook_id).await?;

    Ok(Redirect::route(index, ()).with("flash_key", "flash.notebook_deleted"))
}
