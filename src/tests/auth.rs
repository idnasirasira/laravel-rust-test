use laravel::model::create;
use laravel::testing::prelude::*;

use crate::http::controllers::auth::login;
use crate::http::controllers::{dashboard, home};
use crate::models::User;

const PASSWORD: &str = "Secret-pass-12345";

async fn make_user(email: &str) -> User {
    create!(User {
        name: "Test User",
        email,
        password: PASSWORD,
    })
    .await
    .expect("the user should be created")
}

#[laravel::test(app = crate::tests::create)]
async fn guests_see_the_login_page(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_view_is("auth.login");
}

#[laravel::test(app = crate::tests::create)]
async fn guests_see_the_register_page(app: Application) {
    app.get("/register")
        .await
        .assert_ok()
        .assert_view_is("auth.register");
}

#[laravel::test(app = crate::tests::create)]
async fn guests_are_redirected_from_the_dashboard_to_login(app: Application) {
    app.get("/dashboard")
        .await
        .assert_redirect_to_route(login::show, ());
}

#[laravel::test(app = crate::tests::create)]
async fn authenticated_users_see_the_dashboard(app: Application) {
    let user = make_user("taylor@example.test").await;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_view_is("dashboard");
}

#[laravel::test(app = crate::tests::create)]
async fn authenticated_users_are_redirected_away_from_login(app: Application) {
    let user = make_user("taylor@example.test").await;

    app.get("/login")
        .acting_as(&user)
        .await
        .assert_redirect_to_route(dashboard::show, ());
}

#[laravel::test(app = crate::tests::create)]
async fn registering_creates_a_user_and_logs_them_in(app: Application) {
    app.post("/register")
        .form([
            ("name", "Aris"),
            ("email", "aris@example.test"),
            ("password", PASSWORD),
            ("password_confirmation", PASSWORD),
        ])
        .await
        .assert_redirect_to_route(dashboard::show, ())
        .assert_authenticated();

    app.assert_database_has(
        "users",
        json!({ "name": "Aris", "email": "aris@example.test" }),
    )
    .await;
}

#[laravel::test(app = crate::tests::create)]
async fn registering_does_not_store_the_password_as_plain_text(app: Application) {
    app.post("/register")
        .form([
            ("name", "Aris"),
            ("email", "aris@example.test"),
            ("password", PASSWORD),
            ("password_confirmation", PASSWORD),
        ])
        .await
        .assert_redirect();

    app.assert_database_missing("users", json!({ "password": PASSWORD }))
        .await;
}

#[laravel::test(app = crate::tests::create)]
async fn registering_requires_a_unique_email(app: Application) {
    make_user("taylor@example.test").await;

    app.post("/register")
        .from("/register")
        .form([
            ("name", "Another"),
            ("email", "taylor@example.test"),
            ("password", PASSWORD),
            ("password_confirmation", PASSWORD),
        ])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    app.assert_database_count("users", 1).await;
}

#[laravel::test(app = crate::tests::create)]
async fn registering_requires_a_matching_password_confirmation(app: Application) {
    app.post("/register")
        .from("/register")
        .form([
            ("name", "Aris"),
            ("email", "aris@example.test"),
            ("password", PASSWORD),
            ("password_confirmation", "something-else"),
        ])
        .await
        .assert_redirect_back_with_errors(&["password"]);

    app.assert_database_empty("users").await;
}

#[laravel::test(app = crate::tests::create)]
async fn registering_requires_a_name_and_an_email(app: Application) {
    app.post("/register")
        .from("/register")
        .form([("password", PASSWORD), ("password_confirmation", PASSWORD)])
        .await
        .assert_redirect_back_with_errors(&["name", "email"]);
}

#[laravel::test(app = crate::tests::create)]
async fn logging_in_with_correct_credentials_works(app: Application) {
    make_user("taylor@example.test").await;

    app.post("/login")
        .form([("email", "taylor@example.test"), ("password", PASSWORD)])
        .await
        .assert_redirect_to_route(dashboard::show, ())
        .assert_authenticated();
}

#[laravel::test(app = crate::tests::create)]
async fn logging_in_with_a_wrong_password_fails(app: Application) {
    make_user("taylor@example.test").await;

    app.post("/login")
        .from("/login")
        .form([
            ("email", "taylor@example.test"),
            ("password", "wrong-password"),
        ])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();
}

#[laravel::test(app = crate::tests::create)]
async fn logging_in_with_an_unknown_email_fails(app: Application) {
    app.post("/login")
        .from("/login")
        .form([("email", "nobody@example.test"), ("password", PASSWORD)])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();
}

#[laravel::test(app = crate::tests::create)]
async fn logging_in_requires_an_email_and_a_password(app: Application) {
    app.post("/login")
        .from("/login")
        .form([("remember", "1")])
        .await
        .assert_redirect_back_with_errors(&["email", "password"])
        .assert_guest();
}

#[laravel::test(app = crate::tests::create)]
async fn logging_out_redirects_home(app: Application) {
    let user = make_user("taylor@example.test").await;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to_route(home::show, ());
}

#[laravel::test(app = crate::tests::create)]
async fn guests_cannot_log_out(app: Application) {
    app.post("/logout")
        .await
        .assert_redirect_to_route(login::show, ());
}
