use leptos::prelude::*;

use super::{reactive_indicator::ReactiveIndicator, theme_toggle::ThemeToggle};

#[component]
pub fn Navbar() -> impl IntoView {
    view! {
        <div class="flex sticky top-0 z-50 justify-between p-4 bg-background">
            <div class="flex gap-2">
                <a href="/">"Home"</a>
                <a href="/posts">"Posts Resource"</a>
                <a href="/posts-local">"Posts Local Resource"</a>
            </div>

            <div class="flex gap-4 items-center">
                <ReactiveIndicator />
                <ThemeToggle />
            </div>
        </div>
    }
}
