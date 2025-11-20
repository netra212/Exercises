use leptos::prelude::*;
use web_sys::{KeyboardEvent, MouseEvent};

#[component]
pub fn TodoList() -> impl IntoView {
    // TODO: Create a signal to store the list of todos
    // Hint: Use RwSignal with a Vec<String>, initialize with "Learn Leptos"
    let todos = RwSignal::new(vec!["Learn Leptos".to_string()]);

    // TODO: Create a signal to store the new todo input text
    // Hint: Use RwSignal with String::new()
    let new_todo = RwSignal::new(String::new());

    // TODO: Implement add_todo function
    // Hint: Check if new_todo is not empty after trimming, then push to todos and clear new_todo
    let add_todo = move |_: MouseEvent| {
        // TODO: Implement add logic
    };

    // TODO: Implement remove_todo function
    // Hint: Update todos by removing the item at the given index
    let remove_todo = move |_index: usize| {
        // TODO: Implement remove logic
    };

    view! {
        <div>
            <h3>"Todo List"</h3>

            <div>
                <input
                    type="text"
                    placeholder="Add a new todo"
                    prop:value=new_todo
                    on:input=move |ev| {
                        new_todo.set(event_target_value(&ev));
                    }
                    on:keypress=move |ev: KeyboardEvent| {
                        if ev.key() == "Enter" {
                            // TODO: Add todo on Enter key press
                        }
                    }
                />
                <button on:click=add_todo>"Add"</button>
            </div>
            <ul>
                {move || {
                    todos
                        .get()
                        .into_iter()
                        .enumerate()
                        .map(|(index, todo)| {
                            let index = index;
                            view! {
                                <li>
                                    {todo} <button on:click=move |_| remove_todo(index) style="margin-left: 10px;">
                                        "Remove"
                                    </button>
                                </li>
                            }
                        })
                        .collect::<Vec<_>>()
                }}
            </ul>
        </div>
    }
}
