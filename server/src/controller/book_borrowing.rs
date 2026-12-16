use crate::{
    controller::ApiTag,
    dto::add_borrow_record::AddBorrowRecordDto,
    error::service::NotImplementedError,
    types::{app_state::AppState, responses::NoContentResponse},
};
use poem::web::Data;
use poem_openapi::{OpenApi, payload::Json};

pub struct BookBorrowingController;

#[OpenApi(tag = "ApiTag::BookBorrowingController", prefix_path = "/borrowings")]
impl BookBorrowingController {
    #[oai(path = "/", method = "post")]
    async fn borrow_book(
        &self,
        data: Data<&AppState>,
        body: Json<AddBorrowRecordDto>,
    ) -> Result<NoContentResponse, NotImplementedError> {
        log::debug!("Payload: {:?}", body.0);
        Err(NotImplementedError::default())
    }
}
