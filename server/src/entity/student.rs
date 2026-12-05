use poem_openapi::Object;
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

#[derive(Debug, Clone, FromRow, Serialize, Deserialize, Object)]
pub struct Student {
    pub uuid: String,
    pub student_id: String,
    pub name: String,
    pub email: String,
    pub created_at: i64,
}
