use crate::{
    api_errors, api_response,
    controller::ApiTag,
    dto::add_book_dto::AddBookDto,
    entity::book::Book,
    repo::base_repo,
    types::{app_state::AppState, responses::BaseResponse},
};
use color_eyre::Result;
use poem::web::Data;
use poem_openapi::{OpenApi, payload::Json};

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
}

api_errors!(pub PutBookError {
    BadRequest = 400 => "Bad request",
});
api_errors!(pub GetBookError { });

api_response!(pub PutBookResponseType, 204, "Book added successfully");
api_response!(pub GetBookResponseType, 200, Vec<Book>, "List of books");
