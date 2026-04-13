use leptos::either::Either;
use leptos::prelude::*;

use crate::common::error_template_version_two::ErrorTemplateVersionTwo;
use crate::domain::books::books_services::{AddBook, DeleteBook, get_books};
use crate::domain::books::components::books_form_add::BooksFormAdd;
use crate::domain::books::components::books_list_card::BooksListCard;

#[component]
pub fn BooksList() -> impl IntoView {
    let add_book = ServerMultiAction::<AddBook>::new();
    let delete_book = ServerAction::<DeleteBook>::new();

    let books = Resource::new(
        move || (add_book.version().get(), delete_book.version().get()),
        move |_| get_books(),
    );

    view! {
        <BooksFormAdd add_book=add_book />

        <Transition fallback=move || view! { <p>"Loading..."</p> }>
            <ErrorBoundary fallback=|errors| {
                view! { <ErrorTemplateVersionTwo errors /> }
            }>
                {move || {
                    books
                        .and_then(|books| {
                            if books.is_empty() {
                                Either::Left(view! { <p>"No books were found."</p> })
                            } else {
                                Either::Right(
                                    view! {
                                        <div class="grid grid-cols-1 gap-6 p-4 sm:grid-cols-2 md:grid-cols-3 lg:grid-cols-4">
                                            {books
                                                .iter()
                                                .map(|book| {
                                                    view! {
                                                        <BooksListCard book=book.clone() delete_book=delete_book />
                                                    }
                                                })
                                                .collect::<Vec<_>>()}
                                        </div>
                                    },
                                )
                            }
                        })
                }}
            </ErrorBoundary>
        </Transition>
    }
}
