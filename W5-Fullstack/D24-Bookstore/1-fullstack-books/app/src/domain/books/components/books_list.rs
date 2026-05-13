use leptos::either::Either;
use leptos::prelude::*;

use crate::common::error_template_version_two::ErrorTemplateVersionTwo;
use crate::domain::books::books_services::{AddBook, DeleteBook, get_books};
use crate::domain::books::components::books_form_add::BooksFormAdd;
use crate::domain::books::components::books_list_card::BooksListCard;

#[component]
pub fn BooksList() -> impl IntoView {
    // TODO: Create ServerMultiAction for AddBook and ServerAction for DeleteBook
    // TODO: Create a Resource that refetches when either action version changes
    // TODO: Render BooksFormAdd + a Transition/ErrorBoundary showing the list or "No books found"
    view! {
        <div>
            <p>"TODO: Implement BooksList with Resource and Actions"</p>
        </div>
    }

    // ============================================================
    // 💡 HINTS (read only if stuck)
    // ============================================================
    //
    // - Same pattern as TodosList — refer to that exercise for structure
    // - ServerMultiAction for add (parallel), ServerAction for delete (single)
    // - Resource key should track both action versions so it refetches on any change
    // - Look up: ServerMultiAction, Resource::new, Transition, Either
}
