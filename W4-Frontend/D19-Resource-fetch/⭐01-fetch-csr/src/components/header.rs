use leptos::prelude::*;
use leptos_router::{components::A, hooks::use_location};
use leptos_ui::clx;

#[component]
pub fn Header() -> impl IntoView {
    clx! {Navbar, nav, "flex gap-2 p-4 "}

    view! {
        <header>
            <Navbar>
                <MenuLink href="/">"Home"</MenuLink>
                <MenuLink href="/fetch">"Fetch"</MenuLink>
                <MenuLink href="/fetch-error-boundary">"Fetch Error Boundary"</MenuLink>
            </Navbar>
        </header>
    }
}


/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                         */
/* ========================================================== */

#[component]
pub fn MenuLink(#[prop(into)] href: &'static str, children: Children) -> impl IntoView {
    let location = use_location();
    let is_active = Memo::new(move |_| location.pathname.get() == href);

    view! {
        <A class:font-bold=move || is_active.get() href=href>
            <span class="py-2 px-4 rounded-md bg-accent">{children()}</span>
        </A>
    }
}
