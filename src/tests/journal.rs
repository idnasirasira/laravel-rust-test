use laravel::model::create;
use laravel::testing::prelude::*;

use crate::http::controllers::auth::login;
use crate::http::controllers::{dashboard, entries, notebooks};
use crate::models::{JournalEntry, Notebook, User};
use crate::services::journal;

const PASSWORD: &str = "Secret-pass-12345";

async fn make_user(email: &str) -> User {
    create!(User {
        name: "Journal Writer",
        email,
        password: PASSWORD,
    })
    .await
    .expect("the user should be created")
}

#[laravel::test(app = crate::tests::create)]
async fn registering_seeds_starter_notebooks(app: Application) {
    app.post("/register")
        .form([
            ("name", "Nadia"),
            ("email", "nadia@example.test"),
            ("password", PASSWORD),
            ("password_confirmation", PASSWORD),
        ])
        .await
        .assert_redirect_to_route(dashboard::show, ());

    app.assert_database_count("notebooks", 3).await;
    app.assert_database_has(
        "notebooks",
        json!({ "name": "Belajar", "accent": "forest" }),
    )
    .await;
    app.assert_database_has(
        "notebooks",
        json!({ "name": "Traveling", "accent": "terracotta" }),
    )
    .await;
    app.assert_database_has(
        "notebooks",
        json!({ "name": "Refleksi", "accent": "ochre" }),
    )
    .await;
}

#[laravel::test(app = crate::tests::create)]
async fn guests_cannot_access_journal_studio_or_notebooks(app: Application) {
    app.get("/entries/create")
        .await
        .assert_redirect_to_route(login::show, ());

    app.get("/notebooks")
        .await
        .assert_redirect_to_route(login::show, ());
}

#[laravel::test(app = crate::tests::create)]
async fn user_can_create_view_and_render_safe_markdown_entry(app: Application) {
    let user = make_user("writer@example.test").await;
    journal::seed_starter_notebooks(user.id).await.unwrap();
    let belajar = Notebook::query()
        .filter(Notebook::user_id.eq(user.id))
        .filter(Notebook::name.eq("Belajar"))
        .first()
        .await
        .unwrap()
        .unwrap();

    let response = app
        .post("/entries")
        .acting_as(&user)
        .form([
            ("title", "Hari pertama belajar ownership"),
            (
                "body",
                "## Ringkasan\n\nBorrow checker membantu **keamanan memori**.\n\n<script>alert('xss')</script>",
            ),
            ("entry_date", "2026-12-01"),
            ("notebook_id", &belajar.id.to_string()),
            ("location", "Bandung"),
            ("mood", "focused"),
            ("tags", "#Rust, ownership, rust"),
            ("is_pinned", "on"),
        ])
        .await;

    let entry = JournalEntry::query()
        .filter(JournalEntry::user_id.eq(user.id))
        .first()
        .await
        .unwrap()
        .expect("entry should be stored");

    response.assert_redirect_to_route(entries::show, entry.id);

    app.get(format!("/entries/{}", entry.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_view_is("entries.show")
        .assert_see("Hari pertama belajar ownership")
        .assert_see("<h2>Ringkasan</h2>")
        .assert_see("<strong>keamanan memori</strong>")
        .assert_see("&lt;script&gt;alert(")
        .assert_dont_see("<script>alert('xss')</script>")
        .assert_see("Bandung")
        .assert_see("#rust")
        .assert_see("#ownership");
}

#[laravel::test(app = crate::tests::create)]
async fn markdown_tables_and_task_lists_render_and_unsafe_links_are_neutralized(app: Application) {
    let user = make_user("tables@example.test").await;
    let body = "\
| Bahasa | Kegunaan |
| --- | --- |
| Rust | Sistem yang aman |
| SQL | Data |

- [x] Baca dokumentasi
- [ ] Buat prototype

Klik [di sini](javascript:alert(1)) atau [aman](https://example.test).

<img src=x onerror=alert(1)>";

    create!(JournalEntry {
        user_id: user.id,
        notebook_id: None::<i64>,
        title: "Catatan tabel",
        body,
        entry_date: "2026-12-01",
        location: None::<String>,
        mood: None::<String>,
        tags: None::<String>,
        is_pinned: false,
    })
    .await
    .unwrap();

    let entry = JournalEntry::query()
        .filter(JournalEntry::user_id.eq(user.id))
        .first()
        .await
        .unwrap()
        .unwrap();

    app.get(format!("/entries/{}", entry.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("<table>")
        .assert_see("<th>Bahasa</th>")
        .assert_see("<td>Rust</td>")
        .assert_see("type=\"checkbox\"")
        .assert_see("href=\"https://example.test\"")
        .assert_see("di sini")
        .assert_dont_see("javascript:")
        .assert_dont_see_html("<img src=x")
        .assert_see("&lt;img src=x onerror=alert(1)&gt;");
}

#[laravel::test(app = crate::tests::create)]
async fn dashboard_filters_by_notebook_mood_tag_pinned_and_search(app: Application) {
    let user = make_user("filter@example.test").await;
    let nb_travel = create!(Notebook {
        user_id: user.id,
        name: "Traveling",
        description: Some("Catatan perjalanan"),
        accent: "terracotta",
    })
    .await
    .unwrap();

    create!(JournalEntry {
        user_id: user.id,
        notebook_id: Some(nb_travel.id),
        title: "Pagi tenang di Kyoto",
        body: "Jalan kaki menyusuri Philosopher's Path sambil minum matcha.",
        entry_date: "2026-11-28",
        location: Some("Kyoto"),
        mood: Some("calm"),
        tags: Some("japan, coffee"),
        is_pinned: true,
    })
    .await
    .unwrap();

    create!(JournalEntry {
        user_id: user.id,
        notebook_id: None::<i64>,
        title: "Belajar async Tokio",
        body: "Memahami task spawning dan channel.",
        entry_date: "2026-12-01",
        location: Some("Jakarta"),
        mood: Some("focused"),
        tags: Some("rust"),
        is_pinned: false,
    })
    .await
    .unwrap();

    app.get(format!("/dashboard?notebook={}", nb_travel.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Pagi tenang di Kyoto")
        .assert_dont_see("Belajar async Tokio");

    app.get("/dashboard?q=Tokio")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Belajar async Tokio")
        .assert_dont_see("Pagi tenang di Kyoto");

    app.get("/dashboard?mood=calm")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Pagi tenang di Kyoto")
        .assert_dont_see("Belajar async Tokio");

    app.get("/dashboard?tag=rust")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Belajar async Tokio")
        .assert_dont_see("Pagi tenang di Kyoto");

    app.get("/dashboard?pinned=true")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Pagi tenang di Kyoto")
        .assert_dont_see("Belajar async Tokio");
}

#[laravel::test(app = crate::tests::create)]
async fn user_can_edit_toggle_pin_and_delete_entry(app: Application) {
    let user = make_user("editor@example.test").await;
    let entry = create!(JournalEntry {
        user_id: user.id,
        notebook_id: None::<i64>,
        title: "Draft awal",
        body: "Isi pertama.",
        entry_date: "2026-12-01",
        location: None::<String>,
        mood: None::<String>,
        tags: None::<String>,
        is_pinned: false,
    })
    .await
    .unwrap();

    app.get(format!("/entries/{}/edit", entry.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_view_is("entries.edit");

    app.put(format!("/entries/{}", entry.id))
        .acting_as(&user)
        .form([
            ("title", "Judul diperbarui"),
            ("body", "Isi sudah dirapikan."),
            ("entry_date", "2026-12-01"),
            ("location", "Yogyakarta"),
        ])
        .await
        .assert_redirect_to_route(entries::show, entry.id);

    app.assert_database_has(
        "journal_entries",
        json!({ "id": entry.id, "title": "Judul diperbarui", "location": "Yogyakarta" }),
    )
    .await;

    app.post(format!("/entries/{}/pin", entry.id))
        .from(&format!("/entries/{}", entry.id))
        .acting_as(&user)
        .await
        .assert_redirect_back();

    app.assert_database_has("journal_entries", json!({ "id": entry.id, "is_pinned": 1 }))
        .await;

    app.delete(format!("/entries/{}", entry.id))
        .acting_as(&user)
        .await
        .assert_redirect_to_route(dashboard::show, ());

    app.assert_database_empty("journal_entries").await;
}

#[laravel::test(app = crate::tests::create)]
async fn users_cannot_access_or_modify_other_users_entries_or_notebooks(app: Application) {
    let alice = make_user("alice@example.test").await;
    let bob = make_user("bob@example.test").await;

    let alice_nb = create!(Notebook {
        user_id: alice.id,
        name: "Rahasia Alice",
        description: None::<String>,
        accent: "indigo",
    })
    .await
    .unwrap();

    let alice_entry = create!(JournalEntry {
        user_id: alice.id,
        notebook_id: Some(alice_nb.id),
        title: "Catatan pribadi Alice",
        body: "Hanya untuk Alice.",
        entry_date: "2026-12-01",
        location: None::<String>,
        mood: None::<String>,
        tags: None::<String>,
        is_pinned: false,
    })
    .await
    .unwrap();

    app.get(format!("/entries/{}", alice_entry.id))
        .acting_as(&bob)
        .await
        .assert_not_found();

    app.get(format!("/entries/{}/edit", alice_entry.id))
        .acting_as(&bob)
        .await
        .assert_not_found();

    app.delete(format!("/entries/{}", alice_entry.id))
        .acting_as(&bob)
        .await
        .assert_not_found();

    app.delete(format!("/notebooks/{}", alice_nb.id))
        .acting_as(&bob)
        .await
        .assert_not_found();

    app.assert_database_count("journal_entries", 1).await;
    app.assert_database_count("notebooks", 1).await;
}

#[laravel::test(app = crate::tests::create)]
async fn user_can_manage_notebooks_without_losing_entries_on_delete(app: Application) {
    let user = make_user("books@example.test").await;

    app.post("/notebooks")
        .acting_as(&user)
        .form([
            ("name", "Solo Trip Jepang"),
            ("description", "Catatan kereta dan kedai kopi."),
            ("accent", "indigo"),
        ])
        .await
        .assert_redirect_to_route(notebooks::index, ());

    let nb = Notebook::query()
        .filter(Notebook::user_id.eq(user.id))
        .first()
        .await
        .unwrap()
        .expect("notebook should exist");

    let entry = create!(JournalEntry {
        user_id: user.id,
        notebook_id: Some(nb.id),
        title: "Kereta Shinkansen pagi",
        body: "Pemandangan Gunung Fuji terlihat jelas.",
        entry_date: "2026-12-01",
        location: Some("Shizuoka"),
        mood: Some("grateful"),
        tags: None::<String>,
        is_pinned: false,
    })
    .await
    .unwrap();

    app.put(format!("/notebooks/{}", nb.id))
        .acting_as(&user)
        .form([
            ("name", "Jepang 2026"),
            ("description", "Arsip perjalanan."),
            ("accent", "plum"),
        ])
        .await
        .assert_redirect_to_route(notebooks::index, ());

    app.assert_database_has(
        "notebooks",
        json!({ "id": nb.id, "name": "Jepang 2026", "accent": "plum" }),
    )
    .await;

    app.delete(format!("/notebooks/{}", nb.id))
        .acting_as(&user)
        .await
        .assert_redirect_to_route(notebooks::index, ());

    app.assert_database_empty("notebooks").await;
    app.assert_database_count("journal_entries", 1).await;

    let reloaded = JournalEntry::query()
        .filter(JournalEntry::id.eq(entry.id))
        .first()
        .await
        .unwrap()
        .expect("entry must still exist after deleting notebook");
    assert_eq!(reloaded.notebook_id, None);
}
