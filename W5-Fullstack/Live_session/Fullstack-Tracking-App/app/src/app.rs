use leptos::prelude::*;
use leptos_meta::{Stylesheet, Title, provide_meta_context};
use leptos_router::StaticSegment;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::hooks::use_location;

use crate::common::error_template::{AppError, ErrorTemplate};
use crate::components::navigation::header::Header;
use crate::components::toast_custom::toaster::{Toaster, provide_toaster};
use crate::domain::books::page_books::PageBooks;
use crate::domain::habit_tracker::page_habit_tracker::PageHabitTracker;
use crate::domain::journals::page_journals::PageJournals;

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    provide_toaster();

    view! {
        <Stylesheet id="leptos" href="/pkg/w5_d24_fullstack_books.css" />
        <Title text="Deploy Fullstack Todos" />

        <Router>
            <Toaster />

            <Header />

            <main class="p-2">
                <Routes fallback=|| {
                    let mut outside_errors = Errors::default();
                    outside_errors.insert_with_default_key(AppError::NotFound(use_location().pathname.get()));
                    view! { <ErrorTemplate outside_errors /> }
                }>
                    <Route path=StaticSegment("/") view=PageHome />
                    <Route path=StaticSegment("/books") view=PageBooks />
                    <Route path=StaticSegment("/habit-tracker") view=PageHabitTracker />
                    <Route path=StaticSegment("/journals") view=PageJournals />
                </Routes>
            </main>
        </Router>
    }
}

/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */

#[component]
pub fn PageHome() -> impl IntoView {
    view! {
        <div>
            <h1>"Home"</h1>
        </div>
    }
}

#[component]
pub fn NotFound() -> impl IntoView {
    view! { "Not found" }
}
