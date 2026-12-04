use color_eyre::Result;
use sqlx::{Executor, query, query_as, sqlite::SqlitePool};
use uuid::Uuid;

use crate::{dto::add_book_dto::AddBookDto, entity::book::Book};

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

pub async fn get_books(db_pool: &SqlitePool) -> Result<Vec<Book>> {
    let query = query_as::<_, Book>("SELECT uuid, isbn, title, author, published_year FROM books")
        .fetch_all(db_pool)
        .await?;

    Ok(query)
}
