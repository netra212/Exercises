use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_location;

#[component]
pub fn Header() -> impl IntoView {
    view! {
        <header class="flex sticky top-0 flex-col gap-4 pt-4 pb-6 border-b z-100 bg-accent">
            <nav class="flex items-center lg:justify-between xl:px-20">
                <div class="flex gap-4 items-center">
                    <MenuLink href="/">"Home"</MenuLink>
                    <MenuLink href="/books">"Books"</MenuLink>
                    <MenuLink href="/habit-tracker">"Habit Tracker"</MenuLink>
                    <MenuLink href="/journals">"Journal"</MenuLink>
                </div>
            </nav>
        </header>
    }
}

/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */

#[component]
pub fn MenuLink(#[prop(into)] href: &'static str, children: Children) -> impl IntoView {
    let location = use_location();
    let is_active = Memo::new(move |_| location.pathname.get() == href);

    view! {
        <A class:font-bold=move || is_active.get() href=href>
            {children()}
        </A>
    }
}
