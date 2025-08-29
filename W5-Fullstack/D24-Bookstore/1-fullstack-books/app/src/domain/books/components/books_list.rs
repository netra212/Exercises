use leptos::either::Either;
use leptos::prelude::*;

use crate::common::error_template_version_two::ErrorTemplateVersionTwo;
use crate::domain::books::books_services::{AddBook, DeleteBook, get_books};
use crate::domain::books::components::books_form_add::BooksFormAdd;
use crate::domain::books::components::books_list_card::BooksListCard;

#[component]
pub fn BooksList() -> impl IntoView {
    // TODO: Create ServerMultiAction for AddBook
    // TODO: Use: let add_book = ServerMultiAction::<AddBook>::new();

    // TODO: Create ServerAction for DeleteBook
    // TODO: Use: let delete_book = ServerAction::<DeleteBook>::new();

    // TODO: Create Resource that refetches when add_book or delete_book versions change
    // TODO: Use: Resource::new(move || (add_book.version().get(), delete_book.version().get()), move |_| get_books())

    // TODO: Create view with:
    // - <BooksFormAdd add_book=add_book />
    // - <Transition fallback=... > with "Loading..." message
    // - <ErrorBoundary> for error handling
    // - Use books.and_then(|books| { ... }) to handle the result
    // - Check if books.is_empty() to show "No books were found."
    // - Use Either::Left for empty, Either::Right for grid layout
    // - Map over books with .iter().map(|book| <BooksListCard ... />)
    view! {
        <div>
            <p>"TODO: Implement BooksList with Resource and Actions"</p>
        </div>
    }
}
