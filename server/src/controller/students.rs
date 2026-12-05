use color_eyre::eyre::Result;
use poem::web::Data;
use poem_openapi::{OpenApi, payload::Json};

use crate::{
    api_errors, api_response,
    controller::ApiTag,
    dto::add_student_dto::AddStudentDto,
    error::{
        repo,
        service::{NotImplementedError, create_err},
    },
    repo::base_repo,
    types::app_state::AppState,
};

pub struct StudentsController;

#[OpenApi(tag = "ApiTag::StudentsController", prefix_path = "/students")]
impl StudentsController {
    #[oai(path = "/", method = "get")]
    /// Get a list of all students.
    pub async fn get_students(&self) -> Result<(), NotImplementedError> {
        Err(NotImplementedError::default())
    }

    #[oai(path = "/", method = "post")]
    /// Add a new student to the library.
    pub async fn create_student(
        &self,
        data: Data<&AppState>,
        body: Json<AddStudentDto>,
    ) -> Result<AddStudentResponse, AddStudentError> {
        base_repo::students::add_student(&data.db_pool, &body.0)
            .await
            .map_err(|e| match e.downcast_ref::<repo::RepoError>() {
                Some(repo::RepoError::Conflict(msg)) => {
                    create_err(AddStudentError::Conflict, Some(msg.clone()))
                }
                _ => {
                    log::error!("Internal server error: {e:?}");
                    AddStudentError::default()
                }
            })?;

        Ok(Default::default())
    }
}

api_errors!(pub GetSutdentsError{
    NotImplemented = 501 => "The requested operation is not implemented",
});
api_errors!(pub AddStudentError {
    Conflict = 409 => "A student with the same ID already exists",
});

api_response!(pub GetStudentsResponse, 200);
api_response!(pub AddStudentResponse, 204, "Student Created");
