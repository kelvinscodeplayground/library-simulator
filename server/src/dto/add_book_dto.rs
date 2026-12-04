use poem_openapi::Object;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Object)]
pub struct AddBookDto {
    pub title: String,
    pub author: String,
    pub isbn: String,
    pub published_year: i32,
}
