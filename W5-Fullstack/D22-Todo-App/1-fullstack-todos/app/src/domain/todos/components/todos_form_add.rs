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
    // TODO: Create on_submit handler that:
    // - Calls ev.prevent_default()
    // - Gets the form from ev.target() using .dyn_into::<web_sys::HtmlFormElement>()
    // - Creates FormData from the form
    // - Gets the "name" field value using form_data.get("name").as_string()
    // - Shows success toast with the todo name

    // TODO: Create view with:
    // - <MultiActionForm action=add_todo on:submit=on_submit>
    // - <Input> with attr:type="text" and attr:name="name"
    // - <Button> with attr:type="submit"
    view! {
        <div>
            <p>"TODO: Implement TodosFormAdd with MultiActionForm"</p>
        </div>
    }
}
