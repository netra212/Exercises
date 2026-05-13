use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use uuid::Uuid;

use crate::components::toast_custom::toast_wrapper::show_toast;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::domain::books::books_services::DeleteBook;

#[component]
pub fn BooksDeleteButton(
    #[prop(into)] unid: String,
    delete_book: ServerAction<DeleteBook>,
) -> impl IntoView {
    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        match unid.parse::<Uuid>() {
            Ok(unid_uuid) => {
                delete_book.dispatch(DeleteBook {
                    unid: unid_uuid.into(),
                });
                show_toast().success(format!("🗑️ Deleted book with unid: {unid_uuid}"));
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
