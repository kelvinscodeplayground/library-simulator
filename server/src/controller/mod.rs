// __LICENSE__

pub mod books;

use poem_openapi::Tags;

#[derive(Tags)]
enum ApiTag {
    #[oai(rename = "Books Controller")]
    BooksController,
}
