use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use uuid::Uuid;

use crate::components::toast_custom::toast_wrapper::show_toast;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::domain::journals::journals_services::DeleteJournal;

#[component]
pub fn JournalsDeleteButton(
    #[prop(into)] unid: String,
    delete_journal: ServerAction<DeleteJournal>,
) -> impl IntoView {
    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        match unid.parse::<Uuid>() {
            Ok(unid_uuid) => {
                delete_journal.dispatch(DeleteJournal {
                    unid: unid_uuid.into(),
                });
                show_toast().success("Journal entry deleted");
            }
            Err(_) => show_toast().error("Invalid unid format"),
        }
    };

    view! {
        <form on:submit=on_submit>
            <Button attr:r#type="submit" variant=ButtonVariant::Destructive>
                <span>"Delete"</span>
            </Button>
        </form>
    }
}
