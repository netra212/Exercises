use leptos::prelude::*;

use crate::domain::journals::components::journals_list::JournalsList;

#[component]
pub fn PageJournals() -> impl IntoView {
    view! {
        <h1>"Daily Journal"</h1>

        <JournalsList />
    }
}
