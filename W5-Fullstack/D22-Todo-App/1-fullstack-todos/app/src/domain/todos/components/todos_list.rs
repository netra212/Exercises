use leptos::either::Either;
use leptos::prelude::*;

use crate::common::error_template_version_two::ErrorTemplateVersionTwo; // TODO. Remove that later
use crate::domain::todos::components::todos_form_add::TodosFormAdd;
use crate::domain::todos::components::todos_list_card::TodosListCard;
use crate::domain::todos::todos_services::{AddTodo, DeleteTodo, get_todos};

#[component]
pub fn TodosList() -> impl IntoView {
    // TODO: Create ServerMultiAction for AddTodo
    // TODO: Use: let add_todo = ServerMultiAction::<AddTodo>::new();

    // TODO: Create ServerAction for DeleteTodo
    // TODO: Use: let delete_todo = ServerAction::<DeleteTodo>::new();

    // TODO: Create Resource that refetches when add_todo or delete_todo versions change
    // TODO: Use: Resource::new(move || (add_todo.version().get(), delete_todo.version().get()), move |_| get_todos())

    // TODO: Create view with:
    // - <TodosFormAdd add_todo=add_todo />
    // - <Transition fallback=... > with "Loading..." message
    // - <ErrorBoundary> for error handling
    // - Use todos.and_then(|todos| { ... }) to handle the result
    // - Check if todos.is_empty() to show "No tasks were found."
    // - Use Either::Left for empty, Either::Right for list
    // - Map over todos with .iter().map(|todo| <TodosListCard ... />)
    view! {
        <div>
            <p>"TODO: Implement TodosList with Resource and Actions"</p>
        </div>
    }
}
