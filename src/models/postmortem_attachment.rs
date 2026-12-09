use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct PostmortemAttachment {
    pub id: i64,
    pub postmortem_id: i64,
    pub uploaded_by: Option<i64>,
    pub name: String,
    pub path: String,
    pub content_type: Option<String>,
    pub size: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
