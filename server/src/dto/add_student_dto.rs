use poem_openapi::Object;
use serde::{Deserialize, Serialize};

#[derive(Debug, Object, Serialize, Deserialize)]
pub struct AddStudentDto {
    pub student_id: String,
    pub name: String,
    pub email: String,
}
