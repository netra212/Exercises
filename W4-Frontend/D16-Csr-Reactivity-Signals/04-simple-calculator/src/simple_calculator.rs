use leptos::prelude::*;

#[component]
pub fn SimpleCalculator() -> impl IntoView {
    // TODO: Create three RwSignals starting at 0
    // Hint: first_number, second_number, and result
    let first_number = RwSignal::new(0);
    let second_number = RwSignal::new(0);
    let result = RwSignal::new(0);

    // TODO: Implement calculate_sum closure
    // Hint: Get values from first_number and second_number, add them, set result
    let calculate_sum = move |_: ()| {
        // TODO: Calculate the sum and set the result
    };

    // TODO: Implement on_first_input handler
    // Hint: Parse the input value, set first_number, and call calculate_sum
    let on_first_input = move |ev| {
        let _value = event_target_value(&ev);
        // TODO: Parse value as i32, set first_number, call calculate_sum
    };

    // TODO: Implement on_second_input handler
    // Hint: Parse the input value, set second_number, and call calculate_sum
    let on_second_input = move |ev| {
        let _value = event_target_value(&ev);
        // TODO: Parse value as i32, set second_number, call calculate_sum
    };

    view! {
        <div style="margin-top: 2rem; padding: 1rem; border: 1px solid #ccc; border-radius: 8px; max-width: 300px;">
            <h2>"Simple Calculator"</h2>
            <div style="display: flex; flex-direction: column; gap: 0.5rem;">
                <div>
                    <label>"First number: "</label>
                    <input type="number" on:input=on_first_input prop:value=move || first_number.get().to_string() />
                </div>
                <div>
                    <label>"Second number: "</label>
                    <input type="number" on:input=on_second_input prop:value=move || second_number.get().to_string() />
                </div>
                <div style="margin-top: 1rem; font-weight: bold;">
                    <span>"Result: "</span>
                    <span>{move || result.get()}</span>
                </div>
            </div>
        </div>
    }
}
