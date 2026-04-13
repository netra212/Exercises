use leptos::prelude::*;
use leptos_meta::{provide_meta_context, Stylesheet, Title};
use leptos_router::components::{Route, Router, Routes};
use leptos_router::hooks::use_location;
use leptos_router::StaticSegment;

use crate::common::error_template::{AppError, ErrorTemplate};
use crate::components::navigation::header::Header;
use crate::components::toast_custom::toaster::{provide_toaster, Toaster};
use crate::domain::todos::page_todos::PageTodos;

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    provide_toaster();

    view! {
        <Stylesheet id="leptos" href="/pkg/fullstack_todos.css" />
        <Title text="Fullstack Todos" />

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
                    <Route path=StaticSegment("/todos") view=PageTodos />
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
    view! { <h1>"Home"</h1> }
}

#[component]
pub fn NotFound() -> impl IntoView {
    view! { "Not found" }
}
