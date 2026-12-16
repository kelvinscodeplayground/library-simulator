use poem_openapi::Object;
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

#[derive(Debug, Clone, Default, Serialize, Deserialize, Object, FromRow)]
pub struct BorrowRecord {
    pub uuid: String,
    pub student_uuid: String,
    pub book_uuid: String,
    pub borrow_date: i64,
    pub return_date: Option<i64>,
    pub duration: i64,
}

impl BorrowRecord {
    /// Creates a new BorrowRecord with the specified duration in days.
    pub fn new(duration: Option<i64>) -> Self {
        let mut created: Self = Default::default();
        created.uuid = uuid::Uuid::now_v7().to_string();
        created.borrow_date = chrono::Utc::now().timestamp();
        created.duration = duration.unwrap_or(14) * 24 * 60 * 60; // 14
        created.return_date = None;

        created
    }
}
