use std::process::ExitCode;

use laravel::foundation::ApplicationBuilder;
use laravel::model;
use laravel::prelude::*;

use crate::http::middleware::SetLocale;
use crate::i18n;
use crate::models::User;
use crate::routes::web;

/// The application's configuration, shared by the server and by the tests.
pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_auth(|auth, _| {
            // The framework discovers auth pages in a crate named `app`. This package is
            // `laravel-rust-test`, so the pages in this crate are registered by name.
            auth.session::<model::Users<User>>()
                .discover(env!("CARGO_CRATE_NAME"));
        })
        .with_views(|views, config| {
            i18n::configure(views, config);
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(SetLocale);
            });
        })
        .with_routing(|routing, _| {
            routing.web(web::routes);
        })
}

pub fn run() -> ExitCode {
    configure().run()
}
