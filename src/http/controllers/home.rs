use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::view::View;

use crate::models::User;
use crate::services::journal::{self, EntryFilters};

pub async fn show(auth: Auth<User>) -> laravel::Result<View> {
    let user = auth.user().await?;
    let stats = if let Some(ref signed_in) = user {
        let data = journal::workspace_data(signed_in.id, &EntryFilters::default()).await?;
        Some(data.stats)
    } else {
        None
    };

    Ok(view("home", data! { user, stats }))
}
