use color_eyre::Result;
use sqlx::{Executor, query, query_as, sqlite::SqlitePool};
use uuid::Uuid;

use crate::{dto::add_book_dto::AddBookDto, entity::book::Book, error::repo::RepoError};

pub async fn put_book(db_pool: &SqlitePool, book: &AddBookDto) -> Result<()> {
    let uid = Uuid::now_v7().to_string();
    let query = query(
        "INSERT INTO books (uuid, isbn, title, author, published_year) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&uid)
    .bind(&book.isbn)
    .bind(&book.title)
    .bind(&book.author)
    .bind(book.published_year);

    if let Err(sqlx::Error::Database(db_error)) = db_pool.execute(query).await {
        if db_error.is_unique_violation() {
            return Err(RepoError::Conflict("Book with this ISBN already exists".into()).into());
        } else {
            return Err(RepoError::DatabaseError(db_error.to_string()).into());
        }
    }

    Ok(())
}

pub async fn get_books(db_pool: &SqlitePool) -> Result<Vec<Book>> {
    let query = query_as::<_, Book>("SELECT uuid, isbn, title, author, published_year FROM books")
        .fetch_all(db_pool)
        .await?;

    Ok(query)
}

pub async fn get_book_by_isbn(db_poos: &SqlitePool, isbn: &str) -> Result<Book> {
    let query = query_as::<_, Book>(
        "SELECT uuid, isbn, title, author, published_year FROM books WHERE isbn = ?",
    )
    .bind(isbn)
    .fetch_one(db_poos)
    .await;

    match query {
        Ok(book) => Ok(book),
        Err(sqlx::Error::RowNotFound) => Err(RepoError::NotFound("".into()).into()),
        err => Err(RepoError::DatabaseError(err.unwrap_err().to_string()).into()),
    }
}

pub async fn delete_book_by_isbn(db_pool: &SqlitePool, isbn: &str) -> Result<()> {
    let query = query("DELETE FROM books WHERE isbn = ?")
        .bind(isbn)
        .execute(db_pool)
        .await?;

    if query.rows_affected() == 0 {
        return Err(RepoError::NotFound("".into()).into());
    }

    Ok(())
}
