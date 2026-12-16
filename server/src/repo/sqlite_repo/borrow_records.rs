use color_eyre::Result;
use sqlx::SqlitePool;

use crate::{
    dto::{
        add_borrow_record::AddBorrowRecordDto, get_borrow_record_details::GetBorrowRecordDetails,
    },
    entity::borrow_record::BorrowRecord,
    error::repo::RepoError,
};

pub async fn add_borrow_record(db_pool: &SqlitePool, body: &AddBorrowRecordDto) -> Result<()> {
    let mut record = BorrowRecord::new(None);
    record.student_uuid = body.student_uuid.clone();
    record.book_uuid = body.book_uuid.clone();
    record.borrow_date = body.borrow_date.clone();

    sqlx::query(
        r#"
        INSERT INTO borrow_records (uuid, student_uuid, book_uuid, borrow_date, return_date, duration)
        VALUES (?, ?, ?, ?, ?, ?)
        "#,
    ).bind(&record.uuid)
    .bind(&record.student_uuid)
    .bind(&record.book_uuid)
    .bind(record.borrow_date)
    .bind(record.return_date)
    .bind(record.duration)
    .execute(db_pool)
    .await
    .map_err(|e| {
        match e {
            sqlx::Error::Database(db_err) => {
                if db_err.is_foreign_key_violation() {
                    return RepoError::ParameterError(
                        "Student or Book does not exist".into(),
                    ) ;
                } else if db_err.is_unique_violation() {
                    return crate::error::repo::RepoError::Conflict(
                        "Borrow record already exists".into(),
                    );
                } else {
                    log::error!("Database error: {db_err:?}");
                    return crate::error::repo::RepoError::DatabaseError(db_err.to_string());
                }
            }
            _ => {
                log::error!("Database error: {e:?}");
                return RepoError::DatabaseError(e.to_string())
            }
        }
    })?;

    Ok(())
}

pub async fn list_borrow_records(db_pool: &SqlitePool) -> Result<Vec<BorrowRecord>> {
    let records = sqlx::query_as::<_, BorrowRecord>(
        r#"
        SELECT * FROM borrow_records
        "#,
    )
    .fetch_all(db_pool)
    .await?;

    Ok(records)
}

pub async fn get_borrow_record_details_by_id(
    db_pool: &SqlitePool,
    record_uuid: &str,
) -> Result<GetBorrowRecordDetails> {
    let result = sqlx::query_as::<_, GetBorrowRecordDetails>(
        r#"
        SELECT br.uuid, br.student_uuid, br.book_uuid, br.borrow_date, br.return_date, br.duration,
               s.name AS student_name, b.title AS book_title, b.isbn AS book_isbn
        FROM borrow_records br
        JOIN students s ON br.student_uuid = s.uuid
        JOIN books b ON br.book_uuid = b.uuid
        WHERE br.uuid = ?
        "#,
    )
    .bind(record_uuid)
    .fetch_one(db_pool)
    .await
    .map_err(|e| match e {
        sqlx::Error::RowNotFound => {
            RepoError::NotFound(format!("Borrow record with ID '{}' not found", record_uuid))
        }
        _ => RepoError::DatabaseError(e.to_string()),
    })?;

    Ok(result)
}

pub async fn return_borrowed_book(db_pool: &SqlitePool, record_uuid: &str) -> Result<()> {
    let return_date = chrono::Utc::now().timestamp();
    sqlx::query(
        r#"
        UPDATE borrow_records
        SET return_date = ?
        WHERE uuid = ?
        "#,
    )
    .bind(return_date)
    .bind(record_uuid)
    .execute(db_pool)
    .await
    .map_err(|e| match e {
        sqlx::Error::RowNotFound => {
            RepoError::NotFound(format!("Borrow record with ID '{}' not found", record_uuid))
        }
        _ => RepoError::DatabaseError(e.to_string()),
    })?;

    Ok(())
}
