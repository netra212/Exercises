use leptos::prelude::*;
use leptos_meta::provide_meta_context;
use leptos_router::StaticSegment;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::hooks::use_location;

use crate::common::error_template::ErrorTemplate;
use crate::common::errors::app_error::AppError;
use crate::components::navigation::header::Header;
use crate::components::toast_custom::toaster::{Toaster, provide_toaster};
use crate::domain::auth::routing::login_page::LoginPage;
use crate::domain::auth::routing::only_root_page::OnlyRootPage;
use crate::domain::auth::routing::protected_page::ProtectedPage;
use crate::domain::todos::page_todos::PageTodos;
use crate::shared::routing::page_test::PageTest;

#[component]
pub fn App() -> impl IntoView {
    // let is_authorized_action: ServerAction<IsAuthorized> = ServerAction::new();
    // let authorized = Resource::new(move || is_auth.version().get(), move |_| is_authorized());

    provide_meta_context();

    provide_toaster();

    view! {
        <Router>
            <Toaster />

            <Header />

            // <Suspense>
            // <Show when=move || matches!(auth.get(), Some(Ok(true))) fallback=|| view! { "" }>
            // <Header />
            // </Show>
            // </Suspense>

            <main class="p-2">
                <Routes fallback=|| {
                    let mut outside_errors = Errors::default();
                    outside_errors.insert_with_default_key(AppError::not_found(use_location().pathname.get()));
                    view! { <ErrorTemplate outside_errors /> }
                }>
                    <Route path=StaticSegment("/") view=PageHome />
                    <Route path=StaticSegment("/test") view=PageTest />
                    <Route path=StaticSegment("/login") view=LoginPage />
                    <Route path=StaticSegment("/protected") view=ProtectedPage />
                    <Route path=StaticSegment("/only-root") view=OnlyRootPage />
                    <Route path=StaticSegment("/todos") view=PageTodos />
                </Routes>
            </main>
        </Router>
    }
}

/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                         */
/* ========================================================== */

#[component]
pub fn PageHome() -> impl IntoView {
    view! { <h1>"Home"</h1> }
}
