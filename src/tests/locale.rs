use laravel::testing::prelude::*;

#[laravel::test(app = crate::tests::create)]
async fn the_default_locale_is_indonesian(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_see(r#"<html lang="id""#)
        .assert_see("Ingat saya");
}

#[laravel::test(app = crate::tests::create)]
async fn switching_to_english_stores_the_locale(app: Application) {
    app.get("/lang/en")
        .from("/login")
        .await
        .assert_redirect_back()
        .assert_session_has("locale", "en");
}

#[laravel::test(app = crate::tests::create)]
async fn views_render_in_the_session_locale(app: Application) {
    app.get("/login")
        .with_session(json!({ "locale": "en" }))
        .await
        .assert_ok()
        .assert_see(r#"<html lang="en""#)
        .assert_see("Remember me")
        .assert_dont_see("Ingat saya");
}

#[laravel::test(app = crate::tests::create)]
async fn an_unsupported_locale_in_the_session_falls_back_to_the_default(app: Application) {
    app.get("/login")
        .with_session(json!({ "locale": "fr" }))
        .await
        .assert_ok()
        .assert_see(r#"<html lang="id""#);
}

#[laravel::test(app = crate::tests::create)]
async fn an_unsupported_locale_is_not_found(app: Application) {
    app.get("/lang/fr").await.assert_not_found();
}
