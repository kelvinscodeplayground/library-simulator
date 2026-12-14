use color_eyre::eyre::Result;
use poem::web::Data;
use poem_openapi::{OpenApi, param::Path, payload::Json};

use crate::{
    api_errors, api_response,
    controller::ApiTag,
    dto::add_student_dto::AddStudentDto,
    entity::student::Student,
    error::{
        repo,
        service::{DefaultServiceError, create_err},
    },
    repo::base_repo,
    types::app_state::AppState,
};

pub struct StudentsController;

#[OpenApi(tag = "ApiTag::StudentsController", prefix_path = "/students")]
impl StudentsController {
    #[oai(path = "/", method = "get")]
    /// Get a list of all students.
    pub async fn get_students(
        &self,
        data: Data<&AppState>,
    ) -> Result<GetStudentsResponse, DefaultServiceError> {
        let result = base_repo::students::get_students(&data.db_pool).await?;
        Ok(result.into())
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

    #[oai(path = "/:student_id", method = "get")]
    pub async fn get_student_by_id(
        &self,
        data: Data<&AppState>,
        student_id: Path<String>,
    ) -> Result<GetStudentByIdResponse, GetStudentByIdError> {
        let student = base_repo::students::get_student_by_id(&data.db_pool, &student_id)
            .await
            .map_err(|e| match e.downcast_ref::<repo::RepoError>() {
                Some(repo::RepoError::NotFound(msg)) => {
                    create_err(GetStudentByIdError::NotFound, Some(msg.clone()))
                }
                _ => {
                    log::error!("Internal server error: {e:?}");
                    GetStudentByIdError::default()
                }
            })?;
        Ok(student.into())
    }

    #[oai(path = "/:student_id", method = "delete")]
    pub async fn delete_student(
        &self,
        data: Data<&AppState>,
        student_id: Path<String>,
    ) -> Result<(), DeleteStudentByIdError> {
        base_repo::students::delete_student(&data.db_pool, &student_id)
            .await
            .map_err(|e| match e.downcast_ref::<repo::RepoError>() {
                Some(repo::RepoError::NotFound(msg)) => {
                    create_err(DeleteStudentByIdError::NotFound, Some(msg.clone()))
                }
                _ => {
                    log::error!("Internal server error: {e:?}");
                    DeleteStudentByIdError::default()
                }
            })?;

        Ok(())
    }
}

api_errors!(pub AddStudentError {
    Conflict = 409 => "A student with the same ID already exists",
});
api_errors!(pub GetStudentByIdError {
    NotFound = 404 => "Student not found",
});
api_errors!(pub DeleteStudentByIdError {
    NotFound = 404 => "Student not found",
});

api_response!(pub GetStudentsResponse, 200, Vec<Student>, "List of students");
api_response!(pub AddStudentResponse, 204, "Student Created");
api_response!(pub GetStudentByIdResponse, 200, Student, "Student details");
