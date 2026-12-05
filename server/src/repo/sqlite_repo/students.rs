use color_eyre::eyre::Result;
use sqlx::{SqlitePool, query};
use uuid::Uuid;

use crate::{
    dto::add_student_dto::AddStudentDto,
    error::repo::RepoError::{self},
};

pub async fn add_student(db_pool: &SqlitePool, data: &AddStudentDto) -> Result<()> {
    let uuid = Uuid::now_v7().to_string();
    let query = query(
        "INSERT INTO students (uuid, student_id, name, email, created_at) \
        VALUES (?, ?, ?, ?, strftime('%s', 'now'))",
    )
    .bind(&uuid)
    .bind(&data.student_id)
    .bind(&data.name)
    .bind(&data.email);
    query.execute(db_pool).await.map_err(|e| match e {
        sqlx::Error::Database(db_err) if db_err.is_unique_violation() => {
            RepoError::Conflict("Student with similar signature already exists".into())
        }
        _ => RepoError::DatabaseError(e.to_string()),
    })?;

    Ok(())
}
