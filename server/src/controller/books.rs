use crate::{api_errors, api_response, controller::ApiTag, dto::add_book_dto::AddBookDto};
use color_eyre::Result;
use poem_openapi::{
    OpenApi,
    payload::{Json, PlainText},
};

pub struct BooksController;

#[OpenApi(tag = "ApiTag::BooksController")]
impl BooksController {
    #[oai(path = "/books", method = "get")]
    pub async fn get_books(&self) -> poem::Result<PlainText<String>> {
        Ok(PlainText("List of books".to_string()))
    }

    #[oai(path = "/books", method = "post")]
    pub async fn put_book(
        &self,
        body: Json<AddBookDto>,
    ) -> Result<PutBookResponseType, PutBookError> {
        println!("Received book: {:?}", body.0);
        Ok(PutBookResponseType::Success)
    }
}

api_errors!(pub PutBookError {
    BadRequest = 400 => "Bad request",
});

api_response!(pub PutBookResponseType, 204, "Book added successfully");
