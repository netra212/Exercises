use leptos::prelude::*;

use crate::components::demos::demo_badge::DemoBadge;
use crate::components::demos::demo_button::DemoButton;
use crate::components::demos::demo_button_reactive::DemoButtonReactive;
use crate::components::demos::demo_card::DemoCard;

#[component]
pub fn HomePage() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-8 p-4 mx-4">
            <h1 class="text-2xl font-bold">"Component Demos"</h1>

            <section class="flex flex-col gap-2">
                <h2 class="text-lg font-semibold">"Badge"</h2>
                <DemoBadge />
            </section>

            <section class="flex flex-col gap-2">
                <h2 class="text-lg font-semibold">"Button"</h2>
                <DemoButton />
            </section>

            <section class="flex flex-col gap-2">
                <h2 class="text-lg font-semibold">"Button Reactive"</h2>
                <DemoButtonReactive />
            </section>

            <section class="flex flex-col gap-2">
                <h2 class="text-lg font-semibold">"Card"</h2>
                <DemoCard />
            </section>
        </div>
    }
}
