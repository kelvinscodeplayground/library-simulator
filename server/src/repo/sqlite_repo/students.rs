use color_eyre::eyre::Result;
use sqlx::{SqlitePool, query, query_as};
use uuid::Uuid;

use crate::{
    dto::add_student_dto::AddStudentDto,
    entity::student::Student,
    error::repo::RepoError::{self},
};

pub async fn get_students(db_pool: &SqlitePool) -> Result<Vec<Student>> {
    let students =
        query_as::<_, Student>("SELECT uuid, student_id, name, email, created_at FROM students")
            .fetch_all(db_pool)
            .await?;

    Ok(students)
}

pub async fn get_student_by_id(db_pool: &SqlitePool, student_id: &str) -> Result<Student> {
    let student = query_as::<_, Student>(
        "SELECT uuid, student_id, name, email, created_at FROM students WHERE student_id = ?",
    )
    .bind(student_id)
    .fetch_one(db_pool)
    .await
    .map_err(|e| match e {
        sqlx::Error::RowNotFound => RepoError::NotFound(format!(
            "Student with student_id '{}' not found",
            student_id
        )),
        _ => RepoError::DatabaseError(e.to_string()),
    })?;

    Ok(student)
}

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

pub async fn delete_user(db_pool: &SqlitePool, student_id: &str) -> Result<()> {
    let query = query("DELETE FROM students WHERE student_id = ?").bind(student_id);
    let result = query.execute(db_pool).await?;

    if result.rows_affected() == 0 {
        return Err(RepoError::NotFound(format!(
            "Student with student_id '{}' not found",
            student_id
        ))
        .into());
    }

    Ok(())
}
