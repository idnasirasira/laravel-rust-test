use laravel::auth::Auth;
use laravel::prelude::*;

use crate::http::controllers::home;
use crate::models::User;
use crate::services::auth as auth_service;

pub async fn logout(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth_service::logout(&auth).await?;

    Ok(Redirect::route(home::show, ()))
}
