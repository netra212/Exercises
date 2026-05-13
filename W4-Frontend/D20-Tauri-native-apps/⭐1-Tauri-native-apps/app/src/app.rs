use leptos::prelude::*;
use leptos_meta::{provide_meta_context, Html, Stylesheet, Title};
use leptos_router::{
    components::{Route, Router, Routes},
    StaticSegment,
};

use crate::components::hooks::use_theme_mode::ThemeMode;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::card::{
    Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle,
};
use crate::domain::post::page_resource::PagePostsResource;
use crate::{
    components::navbar::Navbar, domain::post::page_local_resource::PagePostsLocalResource,
};

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    let theme_mode = ThemeMode::init();

    view! {
        <Stylesheet id="leptos" href="/pkg/leptos_basics.css" />
        <Title text="Leptos Resources" />

        <Html {..} class=move || if theme_mode.is_dark() { "dark" } else { "" } />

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
            <Card class="max-w-lg lg:max-w-2xl">
                <CardHeader>
                    <CardTitle>"Card Title"</CardTitle>
                </CardHeader>

                <CardContent>
                    <CardDescription>
                        "Hello, this is a more detailed description of the card content. You can add more text here to provide additional information about the card's purpose, features, or any other relevant details that might interest the viewer."
                    </CardDescription>
                </CardContent>

                <CardFooter class="justify-end">
                    <Button variant=ButtonVariant::Outline>"Cancel"</Button>
                    <Button>"Confirm"</Button>
                </CardFooter>
            </Card>
        </div>
    }
}
