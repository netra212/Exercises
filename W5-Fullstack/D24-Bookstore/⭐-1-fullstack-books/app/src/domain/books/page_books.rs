use leptos::prelude::*;

use crate::domain::books::components::books_list::BooksList;

#[component]
pub fn PageBooks() -> impl IntoView {
    view! {
        <h1>"Books"</h1>

        <BooksList />
    }
}
