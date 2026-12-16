use crate::{
    api_errors,
    controller::ApiTag,
    dto::add_borrow_record::AddBorrowRecordDto,
    error::{
        repo::RepoError,
        service::{NotImplementedError, create_err},
    },
    repo::base_repo,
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
    ) -> Result<NoContentResponse, AddBorrowRecordError> {
        base_repo::borrow_records::add_borrow_record(&data.db_pool, &body.0)
            .await
            .map_err(
                |e| match e.downcast_ref::<crate::error::repo::RepoError>() {
                    Some(crate::error::repo::RepoError::Conflict(msg)) => {
                        create_err(AddBorrowRecordError::Conflict, Some(msg.clone()))
                    }
                    Some(RepoError::ParameterError(msg)) => {
                        create_err(AddBorrowRecordError::NotFound, Some(msg.clone()))
                    }
                    _ => {
                        log::error!("Internal server error: {e:?}");
                        Default::default()
                    }
                },
            )?;
        Ok(Default::default())
    }
}

api_errors!(pub AddBorrowRecordError {
    Conflict = 409 => "Student or Book conflict",
    NotFound = 404 => "Student or Book not found",
    BadRequest = 400 => "Invalid request parameters",
});
