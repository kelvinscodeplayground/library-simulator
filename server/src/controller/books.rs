use crate::controller::ApiTag;
use poem_openapi::{OpenApi, payload::PlainText};

pub struct BooksController;

#[OpenApi(tag = "ApiTag::BooksController")]
impl BooksController {
    #[oai(path = "/books", method = "get")]
    pub async fn get_books(&self) -> poem::Result<PlainText<String>> {
        Ok(PlainText("List of books".to_string()))
    }
}
