use crate::{
    api_errors, api_response,
    controller::ApiTag,
    dto::add_borrow_record::AddBorrowRecordDto,
    entity::borrow_record::BorrowRecord,
    error::{
        repo::RepoError,
        service::{NotImplementedError, create_err},
    },
    repo::base_repo,
    types::{app_state::AppState, responses::NoContentResponse},
};
use poem::web::Data;
use poem_openapi::{OpenApi, param::Path, payload::Json};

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

    #[oai(path = "/", method = "get")]
    async fn list_borrow_records(
        &self,
        data: Data<&AppState>,
    ) -> Result<ListBorrowRecordResponse, NotImplementedError> {
        let records = base_repo::borrow_records::list_borrow_records(&data.db_pool)
            .await
            .map_err(|e| {
                log::error!("Internal server error: {e:?}");
                NotImplementedError::default()
            })?;
        Ok(records.into())
    }

    #[oai(path = "/:record_id", method = "get")]
    async fn get_borrow_record_by_id(
        &self,
        _data: Data<&AppState>,
        record_id: Path<String>,
    ) -> Result<NoContentResponse, NotImplementedError> {
        log::debug!("record_id: {:?}", record_id.as_str());
        Err(NotImplementedError::default())
    }
}

api_errors!(pub AddBorrowRecordError {
    Conflict = 409 => "Student or Book conflict",
    NotFound = 404 => "Student or Book not found",
    BadRequest = 400 => "Invalid request parameters",
});

api_response!(pub ListBorrowRecordResponse, 200, Vec<BorrowRecord>, "List of borrow records");
