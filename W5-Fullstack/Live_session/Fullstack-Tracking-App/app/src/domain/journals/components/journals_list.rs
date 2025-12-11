use leptos::either::Either;
use leptos::prelude::*;

use crate::common::error_template_version_two::ErrorTemplateVersionTwo;
use crate::domain::journals::journals_services::{AddJournal, DeleteJournal, get_journals};
use crate::domain::journals::components::journals_form_add::JournalsFormAdd;
use crate::domain::journals::components::journals_list_card::JournalsListCard;

#[component]
pub fn JournalsList() -> impl IntoView {
    let add_journal = ServerMultiAction::<AddJournal>::new();
    let delete_journal = ServerAction::<DeleteJournal>::new();

    let journals = Resource::new(
        move || (add_journal.version().get(), delete_journal.version().get()),
        move |_| get_journals(),
    );

    view! {
        <JournalsFormAdd add_journal=add_journal />

        <Transition fallback=move || view! { <p>"Loading..."</p> }>
            <ErrorBoundary fallback=|errors| {
                view! { <ErrorTemplateVersionTwo errors /> }
            }>
                {move || {
                    journals
                        .and_then(|journals| {
                            if journals.is_empty() {
                                Either::Left(view! { <p>"No journal entries found. Start writing today!"</p> })
                            } else {
                                Either::Right(
                                    view! {
                                        <div class="flex flex-col gap-4 p-4">
                                            {journals
                                                .iter()
                                                .map(|journal| {
                                                    view! {
                                                        <JournalsListCard
                                                            journal=journal.clone()
                                                            delete_journal=delete_journal
                                                        />
                                                    }
                                                })
                                                .collect::<Vec<_>>()}
                                        </div>
                                    },
                                )
                            }
                        })
                }}
            </ErrorBoundary>
        </Transition>
    }
}
