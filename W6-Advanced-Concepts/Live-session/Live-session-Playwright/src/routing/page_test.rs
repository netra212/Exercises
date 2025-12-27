use leptos::prelude::*;

use crate::components::demos::demo_button_reactive::DemoButtonReactive;
use crate::components::demos::demo_checkbox::DemoCheckbox;
use crate::components::demos::demo_dialog::DemoDialog;

#[component]
pub fn TestPage() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-8 p-4 mx-4">
            <h1 class="text-2xl font-bold">"Interactive Demos"</h1>

            <section class="flex flex-col gap-2">
                <h2 class="text-lg font-semibold">"Button Reactive"</h2>
                <DemoButtonReactive />
            </section>

            <section class="flex flex-col gap-2">
                <h2 class="text-lg font-semibold">"Checkbox"</h2>
                <DemoCheckbox />
            </section>

            <section class="flex flex-col gap-2">
                <h2 class="text-lg font-semibold">"Dialog"</h2>
                <DemoDialog />
            </section>
        </div>
    }
}
