use crate::{
    controller::ApiTag, error::service::NotImplementedError, types::responses::NoContentResponse,
};
use poem_openapi::OpenApi;

pub struct BookBorrowingController;

#[OpenApi(tag = "ApiTag::BookBorrowingController", prefix_path = "/borrowings")]
impl BookBorrowingController {
    #[oai(path = "/", method = "post")]
    async fn borrow_book(&self) -> Result<NoContentResponse, NotImplementedError> {
        Err(NotImplementedError::default())
    }
}
