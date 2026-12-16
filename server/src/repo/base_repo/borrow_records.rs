use crate::{
    dto::add_borrow_record::AddBorrowRecordDto, repo::sqlite_repo, types::db_pool::DbPool,
};
use color_eyre::Result;

pub async fn add_borrow_record(db_pool: &DbPool, body: &AddBorrowRecordDto) -> Result<()> {
    match db_pool {
        DbPool::Sqlite(db_pool) => sqlite_repo::borrow_records::add_borrow_record(db_pool, body),
    }
    .await?;

    Ok(())
}
