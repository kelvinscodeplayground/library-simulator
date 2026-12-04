use poem_openapi::Object;
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

#[derive(Debug, Clone, Deserialize, Serialize, Object, FromRow)]
pub struct Book {
    pub uuid: String,
    pub isbn: String,
    pub title: String,
    pub author: String,
    pub published_year: i32,
}
