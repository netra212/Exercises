use leptos::prelude::*;

use crate::components::ui::button::Button;
use crate::components::ui::input::Input;

#[server]
pub async fn greet(_name: String) -> Result<String, ServerFnError> {
    // TODO: Implement server function that returns a greeting message
    // TODO: Use format!() to create greeting: "Hello, {name}! Greetings from the server!"
    todo!();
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
    // TODO: Create LocalResource that calls greet() with "Max"
    // TODO: Use LocalResource::new(|| async { greet("Max".to_string()).await })

    // TODO: Create view with:
    // - <Suspense fallback=|| view! { <p>"Loading..."</p> }>
    // - Use greeting_resource.get().map(|result| match result { ... })
    // - Handle Ok(greeting) and Err(err) cases
    view! {
        <div>
            <p>"TODO: Implement LocalResource with Suspense"</p>
        </div>
    }
}

#[component]
fn GreetingInput() -> impl IntoView {
    // TODO: Create RwSignal for the name input
    // TODO: Use: let name_signal = RwSignal::new(String::new());

    // TODO: Create Action that calls greet() with the name
    // TODO: Use: let greeting_action = Action::new(|name: &String| { ... });

    // TODO: Create on_greet handler that dispatches the action
    // TODO: Use: let on_greet = move |_| { greeting_action.dispatch(name_signal.get()); };

    // TODO: Create view with:
    // - <Input> with attr:placeholder, on:input to set name_signal, prop:value to get name_signal
    // - <Button on:click=on_greet>
    // - Display greeting_action.pending() state
    // - Match on greeting_action.value() for Some(Ok), Some(Err), None cases
    view! {
        <div>
            <p>"TODO: Implement Action with Input"</p>
        </div>
    }
}
