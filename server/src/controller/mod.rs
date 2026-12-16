// __LICENSE__

pub mod book_borrowing;
pub mod books;
pub mod students;

use poem_openapi::Tags;

#[derive(Tags)]
enum ApiTag {
    #[oai(rename = "Books Controller")]
    BooksController,
    #[oai(rename = "Students Controller")]
    StudentsController,
    #[oai(rename = "Book Borrowing Controller")]
    BookBorrowingController,
}
