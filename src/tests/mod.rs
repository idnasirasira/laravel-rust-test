//! Application tests. Each test gets its own application from [`create`], with an in-memory
//! database that the migrations build, so a test never touches `storage/app/database.sqlite`.

mod auth;
mod journal;
mod locale;

use laravel::prelude::*;

use crate::app;

pub fn create() -> Application {
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("DATABASE_URL", "sqlite::memory:"),
            ("SESSION_DRIVER", "memory"),
        ])
        .refresh_database()
        .create()
}
