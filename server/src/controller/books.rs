use crate::{
    api_errors, api_response,
    controller::ApiTag,
    dto::add_book_dto::AddBookDto,
    entity::book::Book,
    error::repo::RepoError,
    repo::base_repo,
    types::{
        app_state::AppState,
        responses::{BaseResponse, ErrorResponse},
    },
};
use color_eyre::Result;
use poem::web::Data;
use poem_openapi::{OpenApi, param::Path, payload::Json};

pub struct BooksController;

#[OpenApi(tag = "ApiTag::BooksController")]
impl BooksController {
    #[oai(path = "/books", method = "get")]
    pub async fn get_books(
        &self,
        data: Data<&AppState>,
    ) -> Result<GetBookResponseType, GetBookError> {
        let results = base_repo::books::get_books(&data.db_pool).await?;
        Ok(GetBookResponseType::Success(Json(BaseResponse::from(
            results,
        ))))
    }

    #[oai(path = "/books", method = "post")]
    pub async fn put_book(
        &self,
        data: Data<&AppState>,
        body: Json<AddBookDto>,
    ) -> Result<PutBookResponseType, PutBookError> {
        base_repo::books::put_book(&data.db_pool, &body.0).await?;
        Ok(PutBookResponseType::Success)
    }

    #[oai(path = "/books/:isbn", method = "get")]
    pub async fn get_book_details(
        &self,
        data: Data<&AppState>,
        isbn: Path<String>,
    ) -> Result<GetBookResponseByISBNType, GetBookByISBNError> {
        let result = base_repo::books::get_book_by_isbn(&data.db_pool, &isbn).await;
        match result {
            Ok(book) => Ok(GetBookResponseByISBNType::Success(Json(book.into()))),
            Err(e) => match e.downcast_ref::<RepoError>() {
                Some(RepoError::NotFound(_)) => Err(GetBookByISBNError::NotFound(Json(
                    ErrorResponse::from("Book not found".to_string()),
                ))),
                err => {
                    log::error!("Internal server error: {err:?}");
                    Err(GetBookByISBNError::InternalServerError(Json(
                        ErrorResponse::internal_default(),
                    )))
                }
            },
        }
    }
}

api_errors!(pub PutBookError {
    BadRequest = 400 => "Bad request",
});
api_errors!(pub GetBookError { });
api_errors!(pub GetBookByISBNError {
    NotFound = 404 => "Book not found",
});

api_response!(pub PutBookResponseType, 204, "Book added successfully");
api_response!(pub GetBookResponseType, 200, Vec<Book>, "List of books");
api_response!(pub GetBookResponseByISBNType, 200, Book, "Book details by ISBN");
