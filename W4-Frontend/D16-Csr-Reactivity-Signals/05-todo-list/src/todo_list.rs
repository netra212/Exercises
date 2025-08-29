use leptos::prelude::*;
use web_sys::{KeyboardEvent, MouseEvent};

#[component]
pub fn TodoList() -> impl IntoView {
    let todos = RwSignal::new(vec!["Learn Leptos".to_string()]);
    let new_todo = RwSignal::new(String::new());

    let add_todo = move |_: MouseEvent| {
        if !new_todo.get().trim().is_empty() {
            todos.update(|todos| todos.push(new_todo.get()));
            new_todo.set(String::new());
        }
    };

    let remove_todo = move |index: usize| {
        todos.update(|todos| {
            todos.remove(index);
        });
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
                            if !new_todo.get().trim().is_empty() {
                                todos.update(|todos| todos.push(new_todo.get()));
                                new_todo.set(String::new());
                            }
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
