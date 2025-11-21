use leptos::prelude::*;

use crate::{
    components::ui::input::Input,
    domain::cat::{fetch_cats::fetch_cats, my_cat::CatCount},
};

#[component]
pub fn PageFetch_ErrorBoundary() -> impl IntoView {
    let cat_count = RwSignal::new(1);

    let cats = LocalResource::new(move || fetch_cats(cat_count.get()));

    let fallback = move |errors: ArcRwSignal<Errors>| {
        let error_list = move || {
            errors.with(|errors| {
                errors
                    .iter()
                    .map(|(_, e)| view! { <li>{e.to_string()}</li> })
                    .collect::<Vec<_>>()
            })
        };

        view! {
            <div class="error">
                <h2>"Error"</h2>
                <ul>{error_list}</ul>
            </div>
        }
    };

    view! {
        <div>
            <label>"How many cats would you like?"</label>
            <Input
                attr:r#type="number"
                prop:value=move || cat_count.get().to_string()
                on:input=move |ev| {
                    let input_element = event_target::<web_sys::HtmlInputElement>(&ev);
                    let val = input_element.value().parse::<CatCount>().unwrap_or(0);
                    cat_count.set(val);
                }
            />

            <Transition fallback=|| view! { <div>"Loading..."</div> }>
                <ErrorBoundary fallback>
                    <ul>
                        {move || Suspend::new(async move {
                            cats.await
                                .map(|cats| {
                                    cats.iter()
                                        .map(|s| {
                                            view! {
                                                <li>
                                                    <img src=s.clone() />
                                                </li>
                                            }
                                        })
                                        .collect::<Vec<_>>()
                                })
                        })}

                    </ul>
                </ErrorBoundary>
            </Transition>
        </div>
    }
}
