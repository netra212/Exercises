use leptos::prelude::*;

use crate::components::ui::button::Button;
use crate::components::ui::input::Input;

#[server]
pub async fn greet(name: String) -> Result<String, ServerFnError> {
    // This code only runs on the server!
    Ok(format!("Hello, {name}! Greetings from the server!"))
}

/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */

#[component]
pub fn TestPage() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-14 p-2 mx-4 max-w-[400px]">
            <h1 class="text-xl font-bold">"Test Page"</h1>

            <GreetingDisplay />
            <GreetingInput />
        </div>
    }
}

/* ========================================================== */
/*                     ✨ COMPONENTS ✨                       */
/* ========================================================== */

#[component]
fn GreetingDisplay() -> impl IntoView {
    let greeting_resource = LocalResource::new(|| async { greet("Max".to_string()).await });

    view! {
        <div>
            <p class="text-sm text-gray-600">"Using LocalResource with Suspense:"</p>

            <Suspense fallback=|| {
                view! { <p>"Loading..."</p> }
            }>
                {move || {
                    greeting_resource
                        .get()
                        .map(|result| {
                            match result {
                                Ok(greeting) => view! { <p>{greeting}</p> },
                                Err(err) => view! { <p>"Error: " {err.to_string()}</p> },
                            }
                        })
                }}
            </Suspense>
        </div>
    }
}

#[component]
fn GreetingInput() -> impl IntoView {
    let name_signal = RwSignal::new(String::new());
    let greeting_action = Action::new(|name: &String| {
        let name = name.clone();
        async move { greet(name).await }
    });

    let on_greet = move |_| {
        greeting_action.dispatch(name_signal.get());
    };

    view! {
        <div class="flex flex-col gap-4">
            <p class="text-sm text-gray-600">"Using Action with Input:"</p>

            <div class="flex gap-2">
                <Input
                    attr:placeholder="Enter your name"
                    on:input=move |ev| {
                        name_signal.set(event_target_value(&ev));
                    }
                    prop:value=move || name_signal.get()
                />
                <Button on:click=on_greet>"Greet"</Button>
            </div>

            <div>
                {move || {
                    if greeting_action.pending().get() {
                        view! { <p>"Loading..."</p> }.into_view()
                    } else {
                        match greeting_action.value().get() {
                            Some(Ok(greeting)) => view! { <p>{greeting}</p> }.into_view(),
                            Some(Err(err)) => view! { <p>"Error: " {err.to_string()}</p> }.into_view(),
                            None => view! { <p>"Enter a name and click Greet"</p> }.into_view(),
                        }
                    }
                }}
            </div>
        </div>
    }
}
