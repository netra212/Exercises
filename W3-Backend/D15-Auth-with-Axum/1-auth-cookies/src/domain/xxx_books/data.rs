use serde::Serialize;

use crate::domain::xxx_books::book::Book;

#[derive(Serialize)]
pub struct BooksData {
    pub is_authenticated: bool,
    pub books: Vec<Book>,
}
