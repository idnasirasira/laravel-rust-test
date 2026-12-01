use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::prelude::*;
use laravel::view::View;

use crate::http::controllers::dashboard;
use crate::models::User;
use crate::services::auth::{self as auth_service, Credentials};

#[laravel::input]
#[validate(anyone)]
pub(crate) struct LoginForm {
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

impl From<LoginForm> for Credentials {
    fn from(form: LoginForm) -> Self {
        Self {
            email: form.email,
            password: form.password,
            remember: form.remember,
        }
    }
}

#[laravel::auth::page(login)]
pub async fn show(auth: Auth<User>) -> laravel::Result<View> {
    let user = auth.user().await?;

    Ok(view("auth.login", data! { user }))
}

pub async fn store(auth: Auth<User>, Valid(form): Valid<LoginForm>) -> laravel::Result<Redirect> {
    auth_service::login(&auth, form.into()).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}
