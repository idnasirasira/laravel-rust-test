mod app;
mod http;
mod i18n;
mod models;
mod routes;
mod services;
#[cfg(test)]
mod tests;

use std::process::ExitCode;

fn main() -> ExitCode {
    app::run()
}
