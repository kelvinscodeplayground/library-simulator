use color_eyre::eyre::Result;

use crate::{
    dto::add_book_dto::AddBookDto,
    entity::book::Book,
    repo::sqlite_repo,
    types::db_pool::DbPool::{self, Sqlite},
};

pub async fn put_book(db_pool: &DbPool, book: &AddBookDto) -> Result<()> {
    match db_pool {
        Sqlite(pool) => sqlite_repo::books::put_book(&pool, &book).await?,
    }

    Ok(())
}

pub async fn get_books(db_pool: &DbPool) -> Result<Vec<Book>> {
    let books = match db_pool {
        Sqlite(pool) => sqlite_repo::books::get_books(&pool).await?,
    };

    Ok(books)
}

pub async fn get_book_by_isbn(db_pool: &DbPool, isbn: &str) -> Result<Book> {
    let book = match db_pool {
        Sqlite(pool) => sqlite_repo::books::get_book_by_isbn(&pool, isbn).await?,
    };

    Ok(book)
}

pub async fn delete_book_by_isbn(db_pool: &DbPool, isbn: &str) -> Result<()> {
    match db_pool {
        Sqlite(pool) => sqlite_repo::books::delete_book_by_isbn(&pool, isbn).await?,
    };

    Ok(())
}
