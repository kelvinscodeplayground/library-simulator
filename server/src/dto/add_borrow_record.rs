use poem_openapi::Object;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Object)]
pub struct AddBorrowRecordDto {
    pub student_uuid: String,
    pub book_uuid: String,
    pub borrow_date: i64,
    pub duration: i64,
}
