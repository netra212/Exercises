use leptos::ev::SubmitEvent;
use leptos::prelude::*;

use crate::components::hooks::use_form;
use crate::components::toast_custom::toast_wrapper::show_toast;
use crate::components::ui::button::Button;
use crate::components::ui::form::{
    Form, FormError, FormField, FormGroup, FormInput, FormLabel, FormProvider, FormSet,
};
use crate::domain::journals::journals_services::{AddJournal, JournalForm};

#[component]
pub fn JournalsFormAdd(
    add_journal: ServerMultiAction<AddJournal>,
    #[prop(default = true)] reset_on_success: bool,
) -> impl IntoView {
    let form = use_form::<JournalForm>();

    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();

        let input = match form.validate_and_get() {
            Ok(input) => input,
            Err(error_message) => {
                show_toast().error(error_message);
                return;
            }
        };

        add_journal.dispatch(AddJournal {
            input: input.clone(),
        });

        show_toast().success("Journal entry added!");

        if reset_on_success {
            form.reset();
        }
    };

    view! {
        <FormProvider form=form>
            <Form class="flex flex-col gap-4 p-4 m-4 max-w-2xl rounded-md border" on:submit=on_submit>
                <h2 class="text-lg font-semibold">"New Journal Entry"</h2>

                <FormSet>
                    <FormGroup>
                        <FormField field="prompt">
                            <FormLabel>"Prompt (optional)"</FormLabel>
                            <FormInput attr:placeholder="What went well today?" />
                            <FormError />
                        </FormField>
                    </FormGroup>

                    <FormGroup>
                        <FormField field="content">
                            <FormLabel>"Your thoughts"</FormLabel>
                            <FormInput attr:placeholder="Write about your day..." />
                            <FormError />
                        </FormField>
                    </FormGroup>

                    <FormGroup>
                        <FormField field="mood">
                            <FormLabel>"Mood (0-10)"</FormLabel>
                            <FormInput
                                attr:r#type="number"
                                attr:min="0"
                                attr:max="10"
                                attr:placeholder="How are you feeling? (0-10)"
                            />
                            <FormError />
                        </FormField>
                    </FormGroup>

                    <FormGroup>
                        <FormField field="tags">
                            <FormLabel>"Tags"</FormLabel>
                            <FormInput attr:placeholder="gratitude, workout, stress (comma-separated)" />
                            <FormError />
                        </FormField>
                    </FormGroup>

                    <FormGroup>
                        <FormField field="attachment_url">
                            <FormLabel>"Attachment URL (optional)"</FormLabel>
                            <FormInput attr:r#type="url" attr:placeholder="URL to photo or attachment" />
                            <FormError />
                        </FormField>
                    </FormGroup>

                    <Button attr:r#type="submit" attr:disabled=move || !form.can_submit()>
                        "Add Entry"
                    </Button>
                </FormSet>
            </Form>
        </FormProvider>
    }
}
