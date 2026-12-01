use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::controllers::{auth, dashboard, home, locale};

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
        route.post("/logout", auth::logout);
    });
}
