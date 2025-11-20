use leptos::prelude::*;

#[component]
pub fn SimpleCounter() -> impl IntoView {
    // TODO: Create a reactive signal to store the counter value starting at 0
    // Hint: Use RwSignal to create a signal that can be both read and written

    // TODO: Create an increment closure that adds 1 to the current value
    // Hint: Use the update method to modify the signal's value

    // TODO: Create a decrement closure that subtracts 1 from the current value
    // Hint: Similar to increment but with subtraction

    // TODO: Create a clear closure that resets the counter back to 0
    // Hint: Use the set method to directly assign a new value

    // TODO: Replace this placeholder view with the actual implementation
    // Your view should include:
    // - A <div> container
    // - A <button> with on:click=clear that displays "Clear"
    // - A <button> with on:click=decrement that displays "-1"
    // - A <span> that displays "Value: " {value} "!"
    // - A <button> with on:click=increment that displays "+1"

    view! {
        <div>"TODO: Implement the counter component here"</div>
    }
}
