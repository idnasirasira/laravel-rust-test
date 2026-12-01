use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::view::View;

use crate::models::User;

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> View {
    view("dashboard", data! { user })
}
