use leptos::prelude::*;
use leptos_meta::{provide_meta_context, Stylesheet, Title};
use leptos_router::{
    components::{Route, Router, Routes},
    StaticSegment,
};

use crate::domain::post::page_resource::PagePostsResource;
use crate::{
    components::navbar::Navbar, domain::post::page_local_resource::PagePostsLocalResource,
};

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    view! {
        <Stylesheet id="leptos" href="/pkg/leptos_basics.css" />
        <Title text="Leptos Resources" />

        <Router>
            <Navbar />
            <div class="min-h-screen">
                <Routes fallback=|| "Page not found.".into_view()>
                    <Route path=StaticSegment("/") view=HomePage />
                    <Route path=StaticSegment("/posts") view=PagePostsResource />
                    <Route path=StaticSegment("/posts-local") view=PagePostsLocalResource />
                </Routes>
            </div>
        </Router>
    }
}


/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                         */
/* ========================================================== */

#[component]
pub fn HomePage() -> impl IntoView {
    view! {
        <div>
            <h1>"Home Page"</h1>
        </div>
    }
}
