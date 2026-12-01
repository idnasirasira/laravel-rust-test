use laravel::model::model;
use laravel::time::Timestamp;

#[model(table = "journal_entries")]
pub struct JournalEntry {
    pub id: i64,
    pub user_id: i64,
    pub notebook_id: Option<i64>,
    pub title: String,
    pub body: String,
    pub entry_date: String,
    pub location: Option<String>,
    pub mood: Option<String>,
    pub tags: Option<String>,
    #[default]
    pub is_pinned: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
