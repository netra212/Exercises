use serde::{Deserialize, Serialize};

use crate::domain::xxx_books::book::Book;

#[derive(Serialize, Deserialize)]
pub struct BooksData {
    pub is_authenticated: bool,
    pub books: Vec<Book>,
}
