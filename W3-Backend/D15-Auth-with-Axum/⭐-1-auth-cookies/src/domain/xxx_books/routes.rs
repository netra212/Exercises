use axum::Router;
use axum::routing::get;

use crate::app_state::AppState;
use crate::domain::xxx_books::book::Book;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */


pub fn books_routes() -> Router<AppState> {
    Router::new().route("/books", get(Book::get_all))
}
