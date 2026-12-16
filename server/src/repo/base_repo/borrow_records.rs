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

pub async fn list_borrow_records(
    db_pool: &DbPool,
) -> Result<Vec<crate::entity::borrow_record::BorrowRecord>> {
    let records = match db_pool {
        DbPool::Sqlite(db_pool) => {
            sqlite_repo::borrow_records::list_borrow_records(db_pool).await?
        }
    };

    Ok(records)
}

pub async fn get_borrow_record_details_by_id(
    db_pool: &DbPool,
    record_uuid: &str,
) -> Result<crate::dto::get_borrow_record_details::GetBorrowRecordDetails> {
    let record_details = match db_pool {
        DbPool::Sqlite(pool) => {
            sqlite_repo::borrow_records::get_borrow_record_details_by_id(&pool, &record_uuid)
        }
    }
    .await?;

    Ok(record_details)
}

pub async fn return_borrowed_book(db_pool: &DbPool, record_uuid: &str) -> Result<()> {
    match db_pool {
        DbPool::Sqlite(pool) => {
            sqlite_repo::borrow_records::return_borrowed_book(&pool, &record_uuid)
        }
    }
    .await?;

    Ok(())
}
