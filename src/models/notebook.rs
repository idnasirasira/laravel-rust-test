use laravel::model::model;
use laravel::time::Timestamp;

#[model(table = "notebooks")]
pub struct Notebook {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    pub description: Option<String>,
    pub accent: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
