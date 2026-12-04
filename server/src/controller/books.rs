use crate::{
    api_errors, api_response,
    controller::ApiTag,
    dto::add_book_dto::AddBookDto,
    entity::book::Book,
    error::{repo::RepoError, service::ServiceError::Conflict},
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
    /// Get a list of all books.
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

    /// Add a new book to the library.
    #[oai(path = "/books", method = "post")]
    pub async fn put_book(
        &self,
        data: Data<&AppState>,
        body: Json<AddBookDto>,
    ) -> Result<PutBookResponseType, PutBookError> {
        base_repo::books::put_book(&data.db_pool, &body.0)
            .await
            .map_err(|e| {
                if let Some(RepoError::Conflict(s)) = e.downcast_ref::<RepoError>() {
                    PutBookError::Conflict(Json(ErrorResponse::from(s.clone())))
                } else {
                    log::error!("Internal server error: {e:?}");
                    PutBookError::InternalServerError(Json(ErrorResponse::internal_default()))
                }
            })?;

        Ok(PutBookResponseType::Success)
    }

    /// Get details of a book by its ISBN.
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

    /// Delete a book by its ISBN.
    #[oai(path = "/books/:isbn", method = "delete")]
    pub async fn delete_book_by_isbn(
        &self,
        data: Data<&AppState>,
        isbn: Path<String>,
    ) -> Result<DeleteBookResponseByISBNtype, DeleteBookByISBNError> {
        let result = base_repo::books::delete_book_by_isbn(&data.db_pool, &isbn).await;

        if let Err(e) = result {
            if let Some(RepoError::NotFound(_)) = e.downcast_ref::<RepoError>() {
                return Err(DeleteBookByISBNError::NotFound(Json(
                    "Book not found".to_string().into(),
                )));
            }

            return Err(DeleteBookByISBNError::InternalServerError(Json(
                ErrorResponse::internal_default(),
            )));
        }

        Ok(DeleteBookResponseByISBNtype::Success)
    }
}

api_errors!(pub PutBookError {
    Conflict = 409 => "Book with this ISBN already exists",
    BadRequest = 400 => "Bad request",
});
api_errors!(pub GetBookError { });
api_errors!(pub GetBookByISBNError {
    NotFound = 404 => "Book not found",
});
api_errors!(pub DeleteBookByISBNError {
    NotFound = 404 => "Book not found",
});

api_response!(pub PutBookResponseType, 204, "Book added successfully");
api_response!(pub GetBookResponseType, 200, Vec<Book>, "List of books");
api_response!(pub GetBookResponseByISBNType, 200, Book, "Book details by ISBN");
api_response!(pub DeleteBookResponseByISBNtype, 204, "Book deleted successfully");
