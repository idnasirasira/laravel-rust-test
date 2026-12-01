use laravel::http::{Middleware, Next, Request, Response};

use crate::i18n::{DEFAULT_LOCALE, SUPPORTED_LOCALES};

/// Shares the session's locale with every view of the request. A missing or unsupported
/// locale falls back to the default one.
pub struct SetLocale;

impl Middleware for SetLocale {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let locale = request
            .session()
            .ok()
            .and_then(|session| session.get::<String>("locale"))
            .filter(|locale| SUPPORTED_LOCALES.contains(&locale.as_str()))
            .unwrap_or_else(|| DEFAULT_LOCALE.to_owned());

        laravel::view::share("locale", &locale);

        Ok(next.run(request).await)
    }
}
