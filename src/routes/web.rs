use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::controllers::{auth, dashboard, entries, home, locale, notebooks};

pub fn routes(route: &mut Router) {
    route.get("/", home::show);
    route.get("/lang/{locale}", locale::switch);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::login::show);
        route.post("/login", auth::login::store);
        route.get("/register", auth::register::show);
        route.post("/register", auth::register::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);

        route.get("/entries/create", entries::create);
        route.post("/entries", entries::store);
        route.get("/entries/{entry}", entries::show);
        route.get("/entries/{entry}/edit", entries::edit);
        route.put("/entries/{entry}", entries::update);
        route.post("/entries/{entry}/pin", entries::toggle_pin);
        route.delete("/entries/{entry}", entries::destroy);

        route.get("/notebooks", notebooks::index);
        route.post("/notebooks", notebooks::store);
        route.put("/notebooks/{notebook}", notebooks::update);
        route.delete("/notebooks/{notebook}", notebooks::destroy);

        route.post("/logout", auth::logout);
    });
}
