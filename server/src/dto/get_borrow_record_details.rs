use poem_openapi::Object;
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

#[derive(Debug, Serialize, Deserialize, Object, FromRow)]
pub struct GetBorrowRecordDetails {
    pub uuid: String,
    pub student_uuid: String,
    pub student_name: String,
    pub book_uuid: String,
    pub book_title: String,
    pub book_isbn: String,
    pub borrow_date: i64,
    pub return_date: Option<i64>,
    pub duration: i64,
}
