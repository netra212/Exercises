use leptos::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

#[component]
pub fn SimpleCounter() -> impl IntoView {
    let value = RwSignal::new(0);

    let increment = move |_| value.update(|value| *value += 1);
    let decrement = move |_| value.update(|value| *value -= 1);
    let clear = move |_| value.set(0);

    view! {
        <div class="flex gap-2 p-4">
            <Button variant=ButtonVariant::Secondary on:click=clear>
                "Clear"
            </Button>

            <Button on:click=decrement>"-1"</Button>
            <span class="text-2xl font-bold">"Value: " {value} "!"</span>
            <Button on:click=increment>"+1"</Button>
        </div>
    }
}
