use leptos::either::Either;
use leptos::prelude::*;

use crate::common::error_template_version_two::ErrorTemplateVersionTwo;
use crate::domain::todos::components::todos_form_add::TodosFormAdd;
use crate::domain::todos::components::todos_list_card::TodosListCard;
use crate::domain::todos::todos_services::{AddTodo, DeleteTodo, get_todos};

#[component]
pub fn TodosList() -> impl IntoView {
    // TODO: Create ServerMultiAction for AddTodo and ServerAction for DeleteTodo
    // TODO: Create a Resource that refetches when either action version changes
    // TODO: Render TodosFormAdd + a Transition/ErrorBoundary showing the list or "No tasks found"
    view! {
        <div>
            <p>"TODO: Implement TodosList with Resource and Actions"</p>
        </div>
    }

    // ============================================================
    // 💡 HINTS (read only if stuck)
    // ============================================================
    //
    // - ServerMultiAction is for actions that can run multiple times in parallel (add)
    // - ServerAction is for single in-flight actions (delete)
    // - Use .version().get() on each action as the Resource key so it refetches on change
    // - Inside Transition: use .and_then() on the resource, Either::Left/Right for empty/non-empty
    // - Look up: ServerMultiAction, Resource::new, Transition, ErrorBoundary, Either
}
