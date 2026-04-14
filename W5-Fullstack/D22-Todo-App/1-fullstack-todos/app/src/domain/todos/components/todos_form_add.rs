use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use web_sys::FormData;

use crate::components::toast_custom::toast_wrapper::show_toast;
use crate::components::ui::button::Button;
use crate::components::ui::input::Input;
use crate::domain::todos::todos_services::AddTodo;

#[component]
pub fn TodosFormAdd(_add_todo: ServerMultiAction<AddTodo>) -> impl IntoView {
    // TODO: Create an on_submit handler that shows a success toast, then render a MultiActionForm with Input + Button
    view! {
        <div>
            <p>"TODO: Implement TodosFormAdd with MultiActionForm"</p>
        </div>
    }

    // ============================================================
    // 💡 HINTS (read only if stuck)
    // ============================================================
    //
    // - In the submit handler: prevent default, extract the form element, read FormData fields
    // - Use dyn_into to cast the event target to HtmlFormElement
    // - Look up: MultiActionForm, FormData, dyn_into, SubmitEvent, show_toast
}
