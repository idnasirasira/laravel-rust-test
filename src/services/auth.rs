//! Authentication use cases. Controllers validate the request and choose the response; this
//! module decides what logging in, registering, and logging out do.

use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::model::create;

use crate::models::User;

/// What a visitor presents to log in.
pub struct Credentials {
    pub email: String,
    pub password: Password,
    pub remember: bool,
}

/// What a visitor provides to create an account.
pub struct NewUser {
    pub name: String,
    pub email: String,
    pub password: Password,
}

/// Logs in the user whose email and password match, failing with a validation error when they
/// don't.
pub async fn login(auth: &Auth<User>, credentials: Credentials) -> laravel::Result<()> {
    auth.attempt(&credentials.email, &credentials.password)
        .remember(credentials.remember)
        .await?;

    Ok(())
}

/// Creates the account, seeds starter notebooks, and logs it in.
pub async fn register(auth: &Auth<User>, new_user: NewUser) -> laravel::Result<User> {
    let NewUser {
        name,
        email,
        password,
    } = new_user;

    let user = create!(User {
        name,
        email,
        password
    })
    .await?;
    crate::services::journal::seed_starter_notebooks(user.id).await?;
    auth.login(&user).await?;

    Ok(user)
}

/// Logs out the current user.
pub async fn logout(auth: &Auth<User>) -> laravel::Result<()> {
    auth.logout().await?;

    Ok(())
}
