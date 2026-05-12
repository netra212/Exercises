use leptos::prelude::*;
use leptos_router::{
    components::{Route, Router, Routes},
    StaticSegment,
};

use crate::{
    components::header::Header,
    domain::cat::{page_fetch::PageFetch, page_fetch_error_boundary::PageFetch_ErrorBoundary},
    routing::page_home::PageHome,
};

#[component]
pub fn App() -> impl IntoView {
    view! {
        <Router>
            <Header />

            <div class="min-h-screen">
                <Routes fallback=|| "Page not found.".into_view()>
                    <Route path=StaticSegment("/") view=PageHome />

                    <Route path=StaticSegment("/fetch") view=PageFetch />
                    <Route path=StaticSegment("/fetch-error-boundary") view=PageFetch_ErrorBoundary />
                </Routes>
            </div>
        </Router>
    }
}
