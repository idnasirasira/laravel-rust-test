use laravel::prelude::*;

use crate::i18n::SUPPORTED_LOCALES;

/// Stores the chosen locale in the session, then returns to the page the user came from.
pub async fn switch(Params(locale): Params<String>, session: Session) -> laravel::Result<Redirect> {
    let locale = SUPPORTED_LOCALES
        .iter()
        .find(|supported| **supported == locale)
        .copied()
        .or_abort(404)?;

    session.put("locale", locale);

    Ok(Redirect::back())
}
