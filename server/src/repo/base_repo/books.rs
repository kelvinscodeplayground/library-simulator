use color_eyre::eyre::Result;

use crate::{
    dto::add_book_dto::AddBookDto,
    repo::sqlite_repo,
    types::db_pool::DbPool::{self, Sqlite},
};

pub async fn put_book(db_pool: &DbPool, book: &AddBookDto) -> Result<()> {
    match db_pool {
        Sqlite(pool) => sqlite_repo::books::put_book(&pool, &book).await?,
    }

    Ok(())
}
