use crate::{dto::add_student_dto::AddStudentDto, repo::sqlite_repo, types::db_pool::DbPool};
use color_eyre::eyre::Result;

pub async fn add_student(db_pool: &DbPool, data: &AddStudentDto) -> Result<()> {
    match db_pool {
        DbPool::Sqlite(pool) => sqlite_repo::students::add_student(&pool, &data).await?,
    }

    Ok(())
}
