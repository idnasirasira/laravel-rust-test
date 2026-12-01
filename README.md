# laravel-rust-test

A personal journal app built with [Laravel for Rust](https://laravel.com/rust). Users can sign up, organize entries into notebooks, write entries in Markdown, and switch between Indonesian and English.

## About This Project

This is a test project for trying out [Laravel for Rust](https://laravel.com/rust), the full-stack web framework by Taylor Otwell. The framework was published to [crates.io](https://crates.io/crates/laravel-rust) recently (version 0.1.0 on November 29, 2026, and 0.1.1 on November 30, 2026), so this app is an early look at it rather than a production-ready reference. Since it is still at 0.1.x, APIs may change between releases.

## Features

- Session-based registration, login, and logout
- Dashboard with search, notebook filter, mood filter, tag filter, and pinned-only view
- Notebooks per user, each with an accent color
- Entries with a title, Markdown body, date, location, mood, tags, and pin
- Live Markdown preview in the editor (Alpine.js + `marked`), and server-side Markdown rendering (`markdown-rs`) with raw HTML disabled
- Language switch via `/lang/{locale}` (`id` is the default, `en` is also supported)

## Stack

| Layer | Package |
| --- | --- |
| HTTP, auth, ORM, views, migrations | `laravel-rust` 0.1 (with `database-sqlite` feature) |
| Runtime | Tokio |
| Database | SQLite (Postgres and MySQL can be enabled through `.env`) |
| Templates | MiniJinja via the Laravel view layer |
| Frontend assets | Vite, Tailwind CSS 4, Alpine.js |

## Requirements

- Rust 1.99 or newer (the MSRV of `laravel-rust` 0.1.1)
- Node.js and npm, for frontend assets

## Getting Started

```bash
cp .env.example .env
cargo run -- key:generate
npm install
npm run dev
```

In a second terminal, start the server:

```bash
cargo run
```

The app runs at [http://127.0.0.1:8000](http://127.0.0.1:8000). `npm run dev` serves the CSS and JavaScript through Vite. For a production asset build, run `npm run build`.

By default the database is SQLite at `storage/app/database.sqlite` (set by `DATABASE_URL`). To use Postgres or MySQL, uncomment the matching block in `.env.example`. Note that `Cargo.toml` currently enables only the SQLite feature, so those backends also need their feature added.

## Testing

```bash
cargo test
```

Each test builds its app from `app::configure()` with an in-memory SQLite database, so `storage/app/database.sqlite` is never touched.

## Routes

| Method | Path | Access |
| --- | --- | --- |
| GET | `/` | Public |
| GET | `/lang/{locale}` | Public |
| GET | `/login`, `/register` | Guests only |
| POST | `/login`, `/register` | Guests only |
| GET | `/dashboard` | Authenticated |
| GET | `/entries/create` | Authenticated |
| POST | `/entries` | Authenticated |
| GET | `/entries/{entry}` | Authenticated |
| GET | `/entries/{entry}/edit` | Authenticated |
| PUT | `/entries/{entry}` | Authenticated |
| POST | `/entries/{entry}/pin` | Authenticated |
| DELETE | `/entries/{entry}` | Authenticated |
| GET | `/notebooks` | Authenticated |
| POST | `/notebooks` | Authenticated |
| PUT | `/notebooks/{notebook}` | Authenticated |
| DELETE | `/notebooks/{notebook}` | Authenticated |
| POST | `/logout` | Authenticated |

## Project Structure

```text
src/
  app.rs                 application setup (migrations, auth, views, middleware, routes)
  http/                  controllers and the SetLocale middleware
  models/                User, Notebook, JournalEntry
  services/journal/      notebooks, entries, filters, statistics
  services/markdown.rs   Markdown rendering and plain-text excerpts
  routes/web.rs          route definitions
  i18n.rs                trans() template function
database/migrations/     users, notebooks, and journal_entries schema
resources/
  views/                 MiniJinja templates
  lang/                  id.json, en.json
  css/, js/              Tailwind entry point and journal editor
```
