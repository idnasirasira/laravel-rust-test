use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::prelude::*;
use laravel::view::View;

use crate::http::controllers::dashboard;
use crate::models::User;
use crate::services::auth::{self as auth_service, NewUser};

#[laravel::input]
#[validate(anyone)]
pub(crate) struct RegisterForm {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

impl From<RegisterForm> for NewUser {
    fn from(form: RegisterForm) -> Self {
        Self {
            name: form.name,
            email: form.email,
            password: form.password,
        }
    }
}

pub async fn show(auth: Auth<User>) -> laravel::Result<View> {
    let user = auth.user().await?;

    Ok(view("auth.register", data! { user }))
}

pub async fn store(
    auth: Auth<User>,
    Valid(form): Valid<RegisterForm>,
) -> laravel::Result<Redirect> {
    auth_service::register(&auth, form.into()).await?;

    Ok(Redirect::route(dashboard::show, ()))
}
