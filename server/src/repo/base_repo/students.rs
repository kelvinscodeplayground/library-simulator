use crate::{
    dto::add_student_dto::AddStudentDto, entity::student::Student, repo::sqlite_repo,
    types::db_pool::DbPool,
};
use color_eyre::eyre::Result;

pub async fn get_students(db_pool: &DbPool) -> Result<Vec<Student>> {
    let students = match db_pool {
        DbPool::Sqlite(pool) => sqlite_repo::students::get_students(&pool).await?,
    };

    Ok(students)
}

pub async fn add_student(db_pool: &DbPool, data: &AddStudentDto) -> Result<()> {
    match db_pool {
        DbPool::Sqlite(pool) => sqlite_repo::students::add_student(&pool, &data).await?,
    }

    Ok(())
}
