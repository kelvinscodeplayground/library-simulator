use color_eyre::Result;
use sqlx::{Executor, query, sqlite::SqlitePool};
use uuid::Uuid;

use crate::dto::add_book_dto::AddBookDto;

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
    db_pool.execute(query).await?;
    Ok(())
}
