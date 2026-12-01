//! Translations for views. Each locale is a flat JSON file in `resources/lang`, such as
//! `resources/lang/en.json`, and views read a key with `trans('nav.login')`.

use std::collections::HashMap;
use std::fs;
use std::sync::Arc;

use laravel::config::Config;
use laravel::view::ViewConfig;
use laravel::view::minijinja::{State, Value};

pub const DEFAULT_LOCALE: &str = "id";
pub const SUPPORTED_LOCALES: &[&str] = &["id", "en"];

type Catalog = HashMap<String, String>;

/// Reads each supported locale's file once, when the application starts. A missing or broken
/// file leaves that locale empty, so its views fall back to the default locale.
fn load(config: &Config) -> HashMap<String, Catalog> {
    SUPPORTED_LOCALES
        .iter()
        .map(|locale| {
            let catalog =
                fs::read_to_string(config.app.resource_path(format!("lang/{locale}.json")))
                    .ok()
                    .and_then(|text| serde_json::from_str::<Catalog>(&text).ok())
                    .unwrap_or_default();

            ((*locale).to_owned(), catalog)
        })
        .collect()
}

/// Adds the `trans(key)` template function and shares the supported `locales` with every view.
/// `trans` reads the `locale` that the [`SetLocale`](crate::http::middleware::SetLocale)
/// middleware shares with the view, then the default locale, and returns the key when neither
/// has it.
pub fn configure(views: &mut ViewConfig, config: &Config) {
    let catalogs = Arc::new(load(config));

    views.share("locales", SUPPORTED_LOCALES);

    views.minijinja(move |environment| {
        let catalogs = Arc::clone(&catalogs);

        environment.add_function("trans", move |state: &State, key: &str| -> Value {
            let locale = state
                .lookup("locale")
                .and_then(|locale| locale.as_str().map(str::to_owned))
                .unwrap_or_else(|| DEFAULT_LOCALE.to_owned());

            let text = [locale.as_str(), DEFAULT_LOCALE]
                .into_iter()
                .find_map(|locale| catalogs.get(locale)?.get(key));

            Value::from(text.cloned().unwrap_or_else(|| key.to_owned()))
        });
    });
}
